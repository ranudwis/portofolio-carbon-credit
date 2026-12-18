//! `overview` endpoint: the tenant's credit position, vintage lots and movement
//! history reconstructed from the double-entry credit ledger.

use std::collections::{HashMap, VecDeque};

use indexed_db_futures::prelude::*;
use indexed_db_futures::transaction::Transaction;
use serde::de::DeserializeOwned;
use wasm_bindgen::prelude::*;

use crate::db::connection;
use crate::entity::{
    account, account_project_component, carbon_category, issuance, issuance_project_component,
    project, project_component, report, tenant, transaction, transaction_project_component,
};
use crate::error::{api_error, to_js};

/// A group of currently held or retired credits from one project component and
/// one report vintage (`report.created`).
#[wasm_bindgen(getter_with_clone, js_name = CreditLot)]
#[derive(Debug, Clone)]
pub struct CreditLot {
    pub project_id: String,
    pub project_name: String,
    pub project_component_id: String,
    pub project_component_name: String,
    pub carbon_category_id: String,
    pub carbon_category_name: String,
    /// Report creation time, ISO-8601 — the credit vintage.
    pub vintage: String,
    pub report_id: String,
    pub period_start: String,
    pub period_end: String,
    pub amount: u32,
}

/// One project-component line of a credit movement affecting the tenant.
#[wasm_bindgen(getter_with_clone, js_name = CreditEventLine)]
#[derive(Debug, Clone)]
pub struct CreditEventLine {
    pub id: String,
    pub project_component_id: String,
    pub project_component_name: String,
    pub holding_delta: i32,
    pub retired_delta: i32,
}

/// A logical credit movement for the tenant: issuance, transfer or retirement,
/// with its signed effect and running balances after the movement.
#[wasm_bindgen(getter_with_clone, js_name = CreditEvent)]
#[derive(Debug, Clone)]
pub struct CreditEvent {
    pub id: String,
    pub created: String,
    /// `issuance`, `transfer` or `retirement`.
    pub kind: String,
    /// The other tenant involved in a transfer, if any.
    pub counterparty: String,
    pub report_id: Option<String>,
    pub period_start: Option<String>,
    pub period_end: Option<String>,
    pub holding_delta: i32,
    pub retired_delta: i32,
    pub holding_balance: u32,
    pub retired_balance: u32,
    pub lines: Vec<CreditEventLine>,
}

/// The tenant's credit overview.
#[wasm_bindgen(getter_with_clone, js_name = CreditOverview)]
#[derive(Debug, Clone)]
pub struct CreditOverview {
    pub holding_total: u32,
    pub retired_total: u32,
    pub holding_lots: Vec<CreditLot>,
    pub retired_lots: Vec<CreditLot>,
    pub events: Vec<CreditEvent>,
}

#[derive(Clone)]
struct LotState {
    vintage: String,
    report_id: String,
    amount: u32,
}

struct DraftLine {
    id: String,
    project_component_id: String,
    project_component_name: String,
    holding_delta: i64,
    retired_delta: i64,
}

struct DraftEvent {
    id: String,
    created: String,
    kind: String,
    counterparty: String,
    report_id: Option<String>,
    period_start: Option<String>,
    period_end: Option<String>,
    holding_delta: i64,
    retired_delta: i64,
    lines: Vec<DraftLine>,
}

fn to_delta(value: i64) -> i32 {
    value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

fn to_balance(value: i64) -> u32 {
    u32::try_from(value.max(0)).unwrap_or(u32::MAX)
}

async fn get_all<T: DeserializeOwned>(
    tx: &Transaction<'_>,
    store_name: &str,
) -> Result<Vec<T>, JsValue> {
    let store = tx.object_store(store_name).map_err(to_js)?;
    let rows = store
        .get_all::<T>()
        .serde()
        .map_err(to_js)?
        .await
        .map_err(to_js)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(to_js)
}

/// Move `amount` of credits between two account-project-component rows using
/// FIFO vintage lots: the oldest vintage is consumed first.
fn move_lots(lots: &mut HashMap<String, VecDeque<LotState>>, from: &str, to: &str, amount: u32) {
    if amount == 0 {
        return;
    }

    let mut remaining = amount;
    let mut moved: Vec<LotState> = Vec::new();
    if let Some(source) = lots.get_mut(from) {
        while remaining > 0 {
            let Some(front) = source.front_mut() else {
                break;
            };
            let take = front.amount.min(remaining);
            if take == 0 {
                source.pop_front();
                continue;
            }
            moved.push(LotState {
                vintage: front.vintage.clone(),
                report_id: front.report_id.clone(),
                amount: take,
            });
            front.amount -= take;
            remaining -= take;
            if front.amount == 0 {
                source.pop_front();
            }
        }
    }

    if remaining > 0 {
        moved.push(LotState {
            vintage: String::new(),
            report_id: String::new(),
            amount: remaining,
        });
    }

    let target = lots.entry(to.to_string()).or_default();
    for lot in moved {
        if lot.amount == 0 {
            continue;
        }
        if let Some(last) = target.back_mut() {
            if last.vintage == lot.vintage && last.report_id == lot.report_id {
                last.amount += lot.amount;
                continue;
            }
        }
        target.push_back(lot);
    }
}

fn build_lots(
    lots_by_apc: &HashMap<String, VecDeque<LotState>>,
    apcs: &HashMap<String, account_project_component::Model>,
    account_id: &str,
    projects: &HashMap<String, project::Model>,
    components: &HashMap<String, project_component::Model>,
    categories: &HashMap<String, carbon_category::Model>,
    reports: &HashMap<String, report::Model>,
) -> (u32, Vec<CreditLot>) {
    let mut grouped: HashMap<(String, String, String), u32> = HashMap::new();
    for apc in apcs.values().filter(|row| row.account_id == account_id) {
        if let Some(lots) = lots_by_apc.get(&apc.id) {
            for lot in lots {
                if lot.amount == 0 {
                    continue;
                }
                *grouped
                    .entry((
                        apc.project_component_id.clone(),
                        lot.report_id.clone(),
                        lot.vintage.clone(),
                    ))
                    .or_default() += lot.amount;
            }
        }
    }

    let mut result = Vec::new();
    for ((component_id, report_id, vintage), amount) in grouped {
        if amount == 0 {
            continue;
        }
        let component = components.get(&component_id);
        let project = component.and_then(|row| projects.get(&row.project_id));
        let category = component.and_then(|row| categories.get(&row.carbon_category_id));
        let source_report = reports.get(&report_id);
        result.push(CreditLot {
            project_id: project.map(|row| row.id.clone()).unwrap_or_default(),
            project_name: project
                .map(|row| row.name.clone())
                .unwrap_or_else(|| "Unknown project".to_string()),
            project_component_id: component_id,
            project_component_name: component
                .map(|row| row.name.clone())
                .unwrap_or_else(|| "Unknown component".to_string()),
            carbon_category_id: component
                .map(|row| row.carbon_category_id.clone())
                .unwrap_or_default(),
            carbon_category_name: category.map(|row| row.name.clone()).unwrap_or_default(),
            vintage: if vintage.is_empty() {
                source_report
                    .map(|row| row.created.clone())
                    .unwrap_or_default()
            } else {
                vintage
            },
            report_id,
            period_start: source_report
                .map(|row| row.period_start.clone())
                .unwrap_or_default(),
            period_end: source_report
                .map(|row| row.period_end.clone())
                .unwrap_or_default(),
            amount,
        });
    }

    result.sort_by(|a, b| {
        a.project_name
            .to_lowercase()
            .cmp(&b.project_name.to_lowercase())
            .then_with(|| {
                a.project_component_name
                    .to_lowercase()
                    .cmp(&b.project_component_name.to_lowercase())
            })
            .then_with(|| b.vintage.cmp(&a.vintage))
            .then_with(|| a.report_id.cmp(&b.report_id))
    });
    let total = result.iter().map(|lot| lot.amount).sum();
    (total, result)
}

fn other_tenant_titles(
    involved_accounts: &[&account::Model],
    tenant_id: &str,
    tenants: &HashMap<String, tenant::Model>,
) -> String {
    let mut titles: Vec<String> = involved_accounts
        .iter()
        .filter(|account| account.tenant_id != tenant_id)
        .filter_map(|account| {
            tenants
                .get(&account.tenant_id)
                .map(|tenant| tenant.title.clone())
        })
        .collect();
    titles.sort();
    titles.dedup();
    titles.join(", ")
}

/// `GET /tenant/{tenant_id}/overview`
#[wasm_bindgen(js_name = getOverview)]
pub async fn get_overview(tenant_id: String) -> Result<CreditOverview, JsValue> {
    let db = connection().await?;

    let tenant_tx = db.transaction(tenant::STORE.name).build().map_err(to_js)?;
    let tenant_store = tenant_tx.object_store(tenant::STORE.name).map_err(to_js)?;
    let tenant: Option<tenant::Model> = tenant_store
        .get(tenant_id.clone())
        .serde()
        .map_err(to_js)?
        .await
        .map_err(to_js)?;
    let tenant = tenant.ok_or_else(|| api_error(404, "tenant not found"))?;

    let tx = db
        .transaction([
            tenant::STORE.name,
            project::STORE.name,
            project_component::STORE.name,
            carbon_category::STORE.name,
            account::STORE.name,
            account_project_component::STORE.name,
            transaction::STORE.name,
            transaction_project_component::STORE.name,
            issuance::STORE.name,
            issuance_project_component::STORE.name,
            report::STORE.name,
        ])
        .build()
        .map_err(to_js)?;

    let tenants_vec: Vec<tenant::Model> = get_all(&tx, tenant::STORE.name).await?;
    let projects_vec: Vec<project::Model> = get_all(&tx, project::STORE.name).await?;
    let components_vec: Vec<project_component::Model> =
        get_all(&tx, project_component::STORE.name).await?;
    let categories_vec: Vec<carbon_category::Model> =
        get_all(&tx, carbon_category::STORE.name).await?;
    let accounts_vec: Vec<account::Model> = get_all(&tx, account::STORE.name).await?;
    let apcs_vec: Vec<account_project_component::Model> =
        get_all(&tx, account_project_component::STORE.name).await?;
    let transactions_vec: Vec<transaction::Model> = get_all(&tx, transaction::STORE.name).await?;
    let tx_components_vec: Vec<transaction_project_component::Model> =
        get_all(&tx, transaction_project_component::STORE.name).await?;
    let issuances_vec: Vec<issuance::Model> = get_all(&tx, issuance::STORE.name).await?;
    let issuance_components_vec: Vec<issuance_project_component::Model> =
        get_all(&tx, issuance_project_component::STORE.name).await?;
    let reports_vec: Vec<report::Model> = get_all(&tx, report::STORE.name).await?;

    let tenants: HashMap<String, tenant::Model> = tenants_vec
        .into_iter()
        .map(|row| (row.id.clone(), row))
        .collect();
    let projects: HashMap<String, project::Model> = projects_vec
        .into_iter()
        .map(|row| (row.id.clone(), row))
        .collect();
    let components: HashMap<String, project_component::Model> = components_vec
        .into_iter()
        .map(|row| (row.id.clone(), row))
        .collect();
    let categories: HashMap<String, carbon_category::Model> = categories_vec
        .into_iter()
        .map(|row| (row.id.clone(), row))
        .collect();
    let accounts: HashMap<String, account::Model> = accounts_vec
        .into_iter()
        .map(|row| (row.id.clone(), row))
        .collect();
    let apcs: HashMap<String, account_project_component::Model> = apcs_vec
        .into_iter()
        .map(|row| (row.id.clone(), row))
        .collect();
    let reports: HashMap<String, report::Model> = reports_vec
        .into_iter()
        .map(|row| (row.id.clone(), row))
        .collect();
    let issuances: HashMap<String, issuance::Model> = issuances_vec
        .into_iter()
        .map(|row| (row.id.clone(), row))
        .collect();

    let apc_id_by_key: HashMap<(String, String), String> = apcs
        .values()
        .map(|row| {
            (
                (row.account_id.clone(), row.project_component_id.clone()),
                row.id.clone(),
            )
        })
        .collect();

    let mut lines_by_tx: HashMap<String, Vec<&transaction_project_component::Model>> =
        HashMap::new();
    for line in &tx_components_vec {
        lines_by_tx
            .entry(line.transaction_id.clone())
            .or_default()
            .push(line);
    }
    for lines in lines_by_tx.values_mut() {
        lines.sort_by(|a, b| a.id.cmp(&b.id));
    }

    let mut issuance_by_tx: HashMap<String, Vec<&issuance_project_component::Model>> =
        HashMap::new();
    for row in &issuance_components_vec {
        if !row.is_issued {
            continue;
        }
        if let Some(tx_id) = &row.transaction_id {
            issuance_by_tx.entry(tx_id.clone()).or_default().push(row);
        }
    }
    for rows in issuance_by_tx.values_mut() {
        rows.sort_by(|a, b| a.id.cmp(&b.id));
    }

    let mut transactions: Vec<&transaction::Model> = transactions_vec.iter().collect();
    transactions.sort_by(|a, b| a.created.cmp(&b.created).then_with(|| a.id.cmp(&b.id)));

    // Replay the whole ledger so vintages survive transfers between tenants.
    let mut lots_by_apc: HashMap<String, VecDeque<LotState>> = HashMap::new();
    for tx_row in &transactions {
        if let Some(ipcs) = issuance_by_tx.get(&tx_row.id) {
            for ipc in ipcs {
                let report = issuances
                    .get(&ipc.issuance_id)
                    .and_then(|row| reports.get(&row.report_id));
                let (report_id, vintage) = match report {
                    Some(row) => (row.id.clone(), row.created.clone()),
                    None => (String::new(), String::new()),
                };
                if let Some(apc_id) =
                    apc_id_by_key.get(&(ipc.account_id.clone(), ipc.project_component_id.clone()))
                {
                    lots_by_apc
                        .entry(apc_id.clone())
                        .or_default()
                        .push_back(LotState {
                            vintage,
                            report_id,
                            amount: ipc.amount,
                        });
                }
            }
        }

        if let Some(lines) = lines_by_tx.get(&tx_row.id) {
            for line in lines {
                move_lots(
                    &mut lots_by_apc,
                    &line.credit_from,
                    &line.debit_to,
                    line.amount,
                );
            }
        }
    }

    let (holding_total, holding_lots) = build_lots(
        &lots_by_apc,
        &apcs,
        &tenant.holding_account_id,
        &projects,
        &components,
        &categories,
        &reports,
    );
    let (retired_total, retired_lots) = build_lots(
        &lots_by_apc,
        &apcs,
        &tenant.retired_account_id,
        &projects,
        &components,
        &categories,
        &reports,
    );

    // Build logical movements affecting the tenant's holding or retired account.
    let mut drafts: Vec<DraftEvent> = Vec::new();
    for tx_row in &transactions {
        let Some(lines) = lines_by_tx.get(&tx_row.id) else {
            continue;
        };

        let is_issuance = issuance_by_tx.contains_key(&tx_row.id);
        let mut holding_delta: i64 = 0;
        let mut retired_delta: i64 = 0;
        let mut involves_retired = false;
        let mut involved_accounts: Vec<&account::Model> = Vec::new();
        let mut draft_lines: Vec<DraftLine> = Vec::new();

        for line in lines {
            let Some(from_apc) = apcs.get(&line.credit_from) else {
                continue;
            };
            let Some(to_apc) = apcs.get(&line.debit_to) else {
                continue;
            };

            let amount = i64::from(line.amount);
            let mut line_holding: i64 = 0;
            let mut line_retired: i64 = 0;
            if from_apc.account_id == tenant.holding_account_id {
                line_holding -= amount;
            }
            if to_apc.account_id == tenant.holding_account_id {
                line_holding += amount;
            }
            if from_apc.account_id == tenant.retired_account_id {
                line_retired -= amount;
            }
            if to_apc.account_id == tenant.retired_account_id {
                line_retired += amount;
            }

            if from_apc.account_id == tenant.retired_account_id
                || to_apc.account_id == tenant.retired_account_id
            {
                involves_retired = true;
            }

            if line_holding == 0 && line_retired == 0 {
                continue;
            }

            holding_delta += line_holding;
            retired_delta += line_retired;

            if let Some(account) = accounts.get(&from_apc.account_id) {
                involved_accounts.push(account);
            }
            if let Some(account) = accounts.get(&to_apc.account_id) {
                involved_accounts.push(account);
            }

            let component = components.get(&to_apc.project_component_id);
            draft_lines.push(DraftLine {
                id: line.id.clone(),
                project_component_id: to_apc.project_component_id.clone(),
                project_component_name: component
                    .map(|row| row.name.clone())
                    .unwrap_or_else(|| "Unknown component".to_string()),
                holding_delta: line_holding,
                retired_delta: line_retired,
            });
        }

        if draft_lines.is_empty() {
            continue;
        }

        let kind = if is_issuance {
            "issuance"
        } else if involves_retired {
            "retirement"
        } else {
            "transfer"
        };

        let (report_id, period_start, period_end) = if is_issuance {
            issuance_by_tx
                .get(&tx_row.id)
                .and_then(|rows| rows.first())
                .and_then(|ipc| issuances.get(&ipc.issuance_id))
                .and_then(|issuance| reports.get(&issuance.report_id))
                .map(|row| {
                    (
                        Some(row.id.clone()),
                        Some(row.period_start.clone()),
                        Some(row.period_end.clone()),
                    )
                })
                .unwrap_or((None, None, None))
        } else {
            (None, None, None)
        };

        drafts.push(DraftEvent {
            id: tx_row.id.clone(),
            created: tx_row.created.clone(),
            kind: kind.to_string(),
            counterparty: if kind == "transfer" {
                other_tenant_titles(&involved_accounts, &tenant.id, &tenants)
            } else {
                String::new()
            },
            report_id,
            period_start,
            period_end,
            holding_delta,
            retired_delta,
            lines: draft_lines,
        });
    }

    // Merge movements with the same timestamp, kind and context (for example
    // one issuance that produced one transaction per project component).
    let mut events: Vec<CreditEvent> = Vec::new();
    let mut last_key: Option<(String, String, String, Option<String>)> = None;
    let mut holding_balance: i64 = 0;
    let mut retired_balance: i64 = 0;
    for draft in drafts {
        holding_balance += draft.holding_delta;
        retired_balance += draft.retired_delta;
        let key = (
            draft.created.clone(),
            draft.kind.clone(),
            draft.counterparty.clone(),
            draft.report_id.clone(),
        );

        if last_key.as_ref() == Some(&key) {
            let last = events.last_mut().expect("last event exists");
            last.holding_delta = to_delta(i64::from(last.holding_delta) + draft.holding_delta);
            last.retired_delta = to_delta(i64::from(last.retired_delta) + draft.retired_delta);
            last.holding_balance = to_balance(holding_balance);
            last.retired_balance = to_balance(retired_balance);
            last.lines
                .extend(draft.lines.into_iter().map(|line| CreditEventLine {
                    id: line.id,
                    project_component_id: line.project_component_id,
                    project_component_name: line.project_component_name,
                    holding_delta: to_delta(line.holding_delta),
                    retired_delta: to_delta(line.retired_delta),
                }));
        } else {
            last_key = Some(key);
            events.push(CreditEvent {
                id: draft.id,
                created: draft.created,
                kind: draft.kind,
                counterparty: draft.counterparty,
                report_id: draft.report_id,
                period_start: draft.period_start,
                period_end: draft.period_end,
                holding_delta: to_delta(draft.holding_delta),
                retired_delta: to_delta(draft.retired_delta),
                holding_balance: to_balance(holding_balance),
                retired_balance: to_balance(retired_balance),
                lines: draft
                    .lines
                    .into_iter()
                    .map(|line| CreditEventLine {
                        id: line.id,
                        project_component_id: line.project_component_id,
                        project_component_name: line.project_component_name,
                        holding_delta: to_delta(line.holding_delta),
                        retired_delta: to_delta(line.retired_delta),
                    })
                    .collect(),
            });
        }
    }

    for event in &mut events {
        let mut by_component: HashMap<String, CreditEventLine> = HashMap::new();
        for line in event.lines.drain(..) {
            by_component
                .entry(line.project_component_id.clone())
                .and_modify(|existing| {
                    existing.holding_delta =
                        to_delta(i64::from(existing.holding_delta) + i64::from(line.holding_delta));
                    existing.retired_delta =
                        to_delta(i64::from(existing.retired_delta) + i64::from(line.retired_delta));
                })
                .or_insert(line);
        }
        let mut merged_lines: Vec<CreditEventLine> = by_component.into_values().collect();
        merged_lines.sort_by(|a, b| {
            a.project_component_name
                .to_lowercase()
                .cmp(&b.project_component_name.to_lowercase())
                .then_with(|| a.project_component_id.cmp(&b.project_component_id))
        });
        event.lines = merged_lines;
    }

    Ok(CreditOverview {
        holding_total,
        retired_total,
        holding_lots,
        retired_lots,
        events,
    })
}
