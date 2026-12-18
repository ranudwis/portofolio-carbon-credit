//! Seed data and the report/issuance calculation it demonstrates.

use std::collections::HashMap;

use indexed_db_futures::prelude::*;
use indexed_db_futures::transaction::{Transaction, TransactionMode};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::Serialize;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

use crate::algorithm;
use crate::db::connection;
use crate::entity::{
    self, account, account_project_component, carbon_category, data, data_history, dataset,
    dataset_file, group, group_role, issuance, issuance_project_component, project,
    project_component, report, tenant, transaction, transaction_project_component, user,
    user_group, GeoPoint,
};
use crate::error::to_js;

const FORMAT_VERSION: &str = "2026-12-17";

/// Hardcoded local time used as "now" for all seeded timestamps.
const NOW: &str = "2026-12-17T17:50:00+07:00";
const NOW_MINUS_ONE_MONTH: &str = "2026-11-17T17:50:00+07:00";
const REPORT_1_CREATED: &str = "2026-11-17T18:00:00+07:00";
const REPORT_2_CREATED: &str = "2026-12-17T18:00:00+07:00";
const TRANSFER_CREATED: &str = "2026-12-17T18:05:00+07:00";
const RETIRE_CREATED: &str = "2026-12-17T18:10:00+07:00";

const MAIN_TENANT_ID: &str = "tenant-main";
const POLLUTING_TENANT_ID: &str = "tenant-polluting";

const CATEGORY_AVOIDANCE_ID: &str = "category-avoidance";
const CATEGORY_REMOVAL_ID: &str = "category-removal";

const MAIN_HOLDING_ACCOUNT_ID: &str = "account-holding-main";
const MAIN_RETIRED_ACCOUNT_ID: &str = "account-retired-main";
const POLLUTING_HOLDING_ACCOUNT_ID: &str = "account-holding-polluting";
const POLLUTING_RETIRED_ACCOUNT_ID: &str = "account-retired-polluting";
const TRANSFER_TRANSACTION_ID: &str = "transaction-transfer";
const RETIRE_TRANSACTION_ID: &str = "transaction-retire";

const REPORT_1_ID: &str = "report-2026-11";
const REPORT_2_ID: &str = "report-2026-12";
const ISSUANCE_1_ID: &str = "issuance-report-2026-11";
const ISSUANCE_2_ID: &str = "issuance-report-2026-12";

const PREVIOUS_EFFECTIVE_AT: &str = NOW_MINUS_ONE_MONTH;
const CURRENT_EFFECTIVE_AT: &str = NOW;

struct SeedRows {
    tenants: Vec<tenant::Model>,
    categories: Vec<carbon_category::Model>,
    accounts: Vec<account::Model>,
    account_project_components: Vec<account_project_component::Model>,
    users: Vec<user::Model>,
    groups: Vec<group::Model>,
    group_roles: Vec<group_role::Model>,
    user_groups: Vec<user_group::Model>,
    projects: Vec<project::Model>,
    project_components: Vec<project_component::Model>,
    datasets: Vec<dataset::Model>,
    dataset_files: Vec<dataset_file::Model>,
    data_rows: Vec<data::Model>,
    data_histories: Vec<data_history::Model>,
    reports: Vec<report::Model>,
    issuances: Vec<issuance::Model>,
    issuance_components: Vec<issuance_project_component::Model>,
    transactions: Vec<transaction::Model>,
    transaction_components: Vec<transaction_project_component::Model>,
}

struct LedgerSeed {
    accounts: Vec<account::Model>,
    account_project_components: Vec<account_project_component::Model>,
    apc_by_key: HashMap<(String, String), String>,
    issuances: Vec<issuance::Model>,
    issuance_components: Vec<issuance_project_component::Model>,
    transactions: Vec<transaction::Model>,
    transaction_components: Vec<transaction_project_component::Model>,
    balances: HashMap<String, u32>,
}

impl LedgerSeed {
    fn new(accounts: Vec<account::Model>) -> Self {
        Self {
            accounts,
            account_project_components: Vec::new(),
            apc_by_key: HashMap::new(),
            issuances: Vec::new(),
            issuance_components: Vec::new(),
            transactions: Vec::new(),
            transaction_components: Vec::new(),
            balances: HashMap::new(),
        }
    }

    fn ensure_account_component(&mut self, account_id: &str, component_id: &str) -> String {
        let key = (account_id.to_string(), component_id.to_string());
        if let Some(existing) = self.apc_by_key.get(&key) {
            return existing.clone();
        }

        let id = format!("apc-{}-{}", account_id, component_id);
        self.apc_by_key.insert(key, id.clone());
        self.account_project_components
            .push(account_project_component::Model {
                id: id.clone(),
                account_id: account_id.to_string(),
                project_component_id: component_id.to_string(),
            });
        id
    }

    fn add_transaction_component(
        &mut self,
        transaction_id: &str,
        id: &str,
        credit_from: &str,
        debit_to: &str,
        amount: u32,
    ) {
        *self.balances.entry(debit_to.to_string()).or_default() += amount;
        let credit = self.balances.entry(credit_from.to_string()).or_default();
        *credit = credit.saturating_sub(amount);
        self.transaction_components
            .push(transaction_project_component::Model {
                id: id.to_string(),
                transaction_id: transaction_id.to_string(),
                debit_to: debit_to.to_string(),
                credit_from: credit_from.to_string(),
                amount,
            });
    }
}

struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.state
    }

    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64)
    }

    fn range_i64(&mut self, min: i64, max: i64) -> i64 {
        let span = (max - min + 1) as u64;
        min + (self.next_u64() % span) as i64
    }

    fn range_f64(&mut self, min: f64, max: f64) -> f64 {
        min + self.next_f64() * (max - min)
    }

    fn shuffle<T>(&mut self, values: &mut [T]) {
        for i in (1..values.len()).rev() {
            let j = (self.next_u64() % (i as u64 + 1)) as usize;
            values.swap(i, j);
        }
    }
}

fn rectangle(min_lat: f64, max_lat: f64, min_lng: f64, max_lng: f64) -> Vec<GeoPoint> {
    vec![
        GeoPoint {
            lat: min_lat,
            lng: min_lng,
        },
        GeoPoint {
            lat: min_lat,
            lng: max_lng,
        },
        GeoPoint {
            lat: max_lat,
            lng: max_lng,
        },
        GeoPoint {
            lat: max_lat,
            lng: min_lng,
        },
    ]
}

/// Split the component's rectangular area into a 5×2 grid and place one ~1 km²
/// square at a random offset in each cell.
fn generate_subareas(component_area: &[GeoPoint], rng: &mut Rng) -> Vec<Vec<GeoPoint>> {
    let min_lat = component_area
        .iter()
        .map(|point| point.lat)
        .fold(f64::INFINITY, f64::min);
    let max_lat = component_area
        .iter()
        .map(|point| point.lat)
        .fold(f64::NEG_INFINITY, f64::max);
    let min_lng = component_area
        .iter()
        .map(|point| point.lng)
        .fold(f64::INFINITY, f64::min);
    let max_lng = component_area
        .iter()
        .map(|point| point.lng)
        .fold(f64::NEG_INFINITY, f64::max);

    let side_km = 1.0_f64;
    let mid_lat = (min_lat + max_lat) / 2.0;
    let dlat = side_km / 110.574;
    let dlng = side_km / (111.320 * mid_lat.to_radians().cos());

    let columns = 5_usize;
    let rows = 2_usize;
    let cell_lat = (max_lat - min_lat) / rows as f64;
    let cell_lng = (max_lng - min_lng) / columns as f64;

    let mut result = Vec::with_capacity(columns * rows);
    for row in 0..rows {
        for column in 0..columns {
            let offset_lat = rng.range_f64(0.0, (cell_lat - dlat).max(0.0));
            let offset_lng = rng.range_f64(0.0, (cell_lng - dlng).max(0.0));
            let base_lat = min_lat + row as f64 * cell_lat + offset_lat;
            let base_lng = min_lng + column as f64 * cell_lng + offset_lng;
            result.push(rectangle(
                base_lat,
                base_lat + dlat,
                base_lng,
                base_lng + dlng,
            ));
        }
    }
    result
}

fn file_json(records: &[Value]) -> Result<Vec<u8>, JsValue> {
    let value = json!({
        "format_version": FORMAT_VERSION,
        "records": records,
    });
    serde_json::to_vec_pretty(&value).map_err(to_js)
}

fn floored_credits(version: report::AlgorithmVersion, volume: Decimal) -> i64 {
    algorithm::credits(version, volume)
        .floor()
        .to_i64()
        .unwrap_or_default()
}

fn push_issuance_component(
    issuance_id: &str,
    report_id: &str,
    tenant_id: &str,
    holding_account_id: &str,
    component: &project_component::Model,
    amount: u32,
    created: &str,
    ledger: &mut LedgerSeed,
    issuance_created: &mut bool,
) {
    if amount == 0 {
        return;
    }

    if !*issuance_created {
        ledger.issuances.push(issuance::Model {
            id: issuance_id.to_string(),
            report_id: report_id.to_string(),
        });
        *issuance_created = true;
    }

    let transaction_id = format!("transaction-{}-{}", issuance_id, component.id);
    let issuance_component_id = format!("ipc-{}-{}", issuance_id, component.id);
    let source_account_id = format!("account-source-{}-{}", issuance_id, component.id);

    ledger.accounts.push(account::Model {
        id: source_account_id.clone(),
        tenant_id: tenant_id.to_string(),
        title: format!("Source - {} - {}", component.name, issuance_id),
    });

    let source_apc_id = ledger.ensure_account_component(&source_account_id, &component.id);
    let holding_apc_id = ledger.ensure_account_component(holding_account_id, &component.id);
    *ledger.balances.entry(source_apc_id.clone()).or_default() += amount;

    ledger.transactions.push(transaction::Model {
        id: transaction_id.clone(),
        created: created.to_string(),
    });
    ledger.add_transaction_component(
        &transaction_id,
        &format!("tpc-{}-{}", transaction_id, component.id),
        &source_apc_id,
        &holding_apc_id,
        amount,
    );
    ledger
        .issuance_components
        .push(issuance_project_component::Model {
            id: issuance_component_id,
            issuance_id: issuance_id.to_string(),
            project_component_id: component.id.clone(),
            amount,
            account_id: source_account_id,
            is_issued: true,
            transaction_id: Some(transaction_id),
        });
}

fn build_rows() -> Result<SeedRows, JsValue> {
    let mut accounts = Vec::new();
    let mut tenants = vec![
        tenant::Model {
            id: MAIN_TENANT_ID.to_string(),
            title: "Main Company".to_string(),
            holding_account_id: MAIN_HOLDING_ACCOUNT_ID.to_string(),
            retired_account_id: MAIN_RETIRED_ACCOUNT_ID.to_string(),
        },
        tenant::Model {
            id: POLLUTING_TENANT_ID.to_string(),
            title: "Polluting Company".to_string(),
            holding_account_id: POLLUTING_HOLDING_ACCOUNT_ID.to_string(),
            retired_account_id: POLLUTING_RETIRED_ACCOUNT_ID.to_string(),
        },
    ];
    // Keep deterministic ordering while avoiding unused-mut warnings.
    tenants.sort_by(|a, b| a.id.cmp(&b.id));

    let categories = vec![
        carbon_category::Model {
            id: CATEGORY_AVOIDANCE_ID.to_string(),
            name: "avoidance".to_string(),
        },
        carbon_category::Model {
            id: CATEGORY_REMOVAL_ID.to_string(),
            name: "removal".to_string(),
        },
    ];

    let tenant_specs = [
        (
            MAIN_TENANT_ID,
            "Main Company",
            MAIN_HOLDING_ACCOUNT_ID,
            MAIN_RETIRED_ACCOUNT_ID,
        ),
        (
            POLLUTING_TENANT_ID,
            "Polluting Company",
            POLLUTING_HOLDING_ACCOUNT_ID,
            POLLUTING_RETIRED_ACCOUNT_ID,
        ),
    ];

    for (tenant_id, tenant_title, holding_id, retirement_id) in tenant_specs {
        accounts.push(account::Model {
            id: holding_id.to_string(),
            tenant_id: tenant_id.to_string(),
            title: format!("Holding - {}", tenant_title),
        });
        accounts.push(account::Model {
            id: retirement_id.to_string(),
            tenant_id: tenant_id.to_string(),
            title: format!("Retirement - {}", tenant_title),
        });
    }

    let comp1_area = rectangle(-2.78, -2.73, 111.92, 111.98);
    let comp2_area = rectangle(1.45, 1.50, 116.70, 116.76);

    let comp1_id = "component-forest-1";
    let comp2_id = "component-forest-2";

    let users = vec![
        user::Model {
            id: "user-admin-main".to_string(),
            tenant_id: MAIN_TENANT_ID.to_string(),
            name: "Admin of Main Company".to_string(),
            username: "admin-main-company".to_string(),
        },
        user::Model {
            id: "user-admin-polluting".to_string(),
            tenant_id: POLLUTING_TENANT_ID.to_string(),
            name: "Admin of Polluting Company".to_string(),
            username: "admin-polluting-company".to_string(),
        },
    ];

    let groups = vec![
        group::Model {
            id: "group-superuser".to_string(),
            tenant_id: MAIN_TENANT_ID.to_string(),
            title: "Superuser".to_string(),
        },
        group::Model {
            id: "group-admin".to_string(),
            tenant_id: POLLUTING_TENANT_ID.to_string(),
            title: "Admin".to_string(),
        },
    ];

    let mut group_roles = Vec::new();
    for role in group_role::Role::ALL {
        group_roles.push(group_role::Model {
            id: format!("role-superuser-{}", role.as_str()),
            group_id: "group-superuser".to_string(),
            role,
        });
    }
    for role in [
        group_role::Role::Analytic,
        group_role::Role::CreditMoveToOtherTenant,
        group_role::Role::CreditRetire,
    ] {
        group_roles.push(group_role::Model {
            id: format!("role-admin-{}", role.as_str()),
            group_id: "group-admin".to_string(),
            role,
        });
    }

    let user_groups = vec![
        user_group::Model {
            id: "user-group-admin-main".to_string(),
            group_id: "group-superuser".to_string(),
            user_id: "user-admin-main".to_string(),
        },
        user_group::Model {
            id: "user-group-admin-polluting".to_string(),
            group_id: "group-admin".to_string(),
            user_id: "user-admin-polluting".to_string(),
        },
    ];

    let projects = vec![project::Model {
        id: "project-dummy-forestation".to_string(),
        tenant_id: MAIN_TENANT_ID.to_string(),
        name: "Dummy Forestation".to_string(),
    }];

    let project_components = vec![
        project_component::Model {
            id: comp1_id.to_string(),
            project_id: "project-dummy-forestation".to_string(),
            carbon_category_id: CATEGORY_REMOVAL_ID.to_string(),
            name: "Dummy Forestation Component 1".to_string(),
            area: comp1_area.clone(),
        },
        project_component::Model {
            id: comp2_id.to_string(),
            project_id: "project-dummy-forestation".to_string(),
            carbon_category_id: CATEGORY_REMOVAL_ID.to_string(),
            name: "Dummy Forestation Component 2".to_string(),
            area: comp2_area.clone(),
        },
    ];

    let mut rng = Rng::new(0xC0FFEE_1234_5678);
    let a_areas = generate_subareas(&comp1_area, &mut rng);
    let b_areas = generate_subareas(&comp2_area, &mut rng);

    let a_initial: Vec<i64> = (0..10).map(|_| rng.range_i64(10_000, 40_000)).collect();
    let mut order: Vec<usize> = (0..10).collect();
    rng.shuffle(&mut order);
    let mut revised_indices = order[..3].to_vec();
    revised_indices.sort_unstable();

    let mut a_revised: Vec<Option<i64>> = vec![None; 10];
    for &index in &revised_indices {
        let original = a_initial[index];
        let factor = rng.range_f64(0.60, 0.85);
        let mut revised = (original as f64 * factor) as i64;
        if revised >= original {
            revised = original - 1;
        }
        if revised < 1 {
            revised = 1;
        }
        a_revised[index] = Some(revised);
    }

    let b_previous: Vec<i64> = (0..10).map(|_| rng.range_i64(10_000, 40_000)).collect();

    let a_current: Vec<i64> = a_initial
        .iter()
        .map(|&previous| {
            let increase = rng.range_i64(previous / 10, previous * 3 / 10);
            previous + increase.max(1)
        })
        .collect();
    let b_current: Vec<i64> = b_previous
        .iter()
        .map(|&previous| {
            let increase = rng.range_i64(previous / 10, previous * 3 / 10);
            previous + increase.max(1)
        })
        .collect();

    let mut datasets = vec![
        dataset::Model {
            id: "dataset-1".to_string(),
            tenant_id: MAIN_TENANT_ID.to_string(),
            name: "Dummy Forestation - November 2026".to_string(),
            created: NOW_MINUS_ONE_MONTH.to_string(),
        },
        dataset::Model {
            id: "dataset-2".to_string(),
            tenant_id: MAIN_TENANT_ID.to_string(),
            name: "Dummy Forestation - December 2026".to_string(),
            created: NOW.to_string(),
        },
    ];
    datasets.sort_by(|a, b| a.id.cmp(&b.id));

    let mut data_rows = Vec::new();
    let mut data_histories = Vec::new();
    let mut file1_records = Vec::new();
    let mut file2_records = Vec::new();

    // Dataset 1: initial A readings for the previous month.
    for index in 0..10 {
        let data_id = format!("data-a-prev-{}", index);
        data_rows.push(data::Model {
            id: data_id.clone(),
            tenant_id: MAIN_TENANT_ID.to_string(),
            effective_at: PREVIOUS_EFFECTIVE_AT.to_string(),
        });
        let volume = a_initial[index];
        data_histories.push(data_history::Model {
            id: format!("history-a-prev-{}-initial", index),
            data_id: data_id.clone(),
            dataset_file_id: "dataset-file-1".to_string(),
            data: data_history::Data::TreeVolume {
                volume: Decimal::from(volume),
                area: a_areas[index].clone(),
            },
            created: NOW_MINUS_ONE_MONTH.to_string(),
        });
        file1_records.push(json!({
            "effective_at": PREVIOUS_EFFECTIVE_AT,
            "volume": volume,
            "area": a_areas[index],
        }));

        if let Some(revised) = a_revised[index] {
            data_histories.push(data_history::Model {
                id: format!("history-a-prev-{}-revision", index),
                data_id: data_id.clone(),
                dataset_file_id: "dataset-file-2".to_string(),
                data: data_history::Data::TreeVolume {
                    volume: Decimal::from(revised),
                    area: a_areas[index].clone(),
                },
                created: NOW.to_string(),
            });
            file2_records.push(json!({
                "effective_at": PREVIOUS_EFFECTIVE_AT,
                "volume": revised,
                "area": a_areas[index],
            }));
        }
    }

    // Dataset 2, previous-month effective: B readings (late arriving data).
    for index in 0..10 {
        let data_id = format!("data-b-prev-{}", index);
        data_rows.push(data::Model {
            id: data_id.clone(),
            tenant_id: MAIN_TENANT_ID.to_string(),
            effective_at: PREVIOUS_EFFECTIVE_AT.to_string(),
        });
        let volume = b_previous[index];
        data_histories.push(data_history::Model {
            id: format!("history-b-prev-{}-initial", index),
            data_id,
            dataset_file_id: "dataset-file-2".to_string(),
            data: data_history::Data::TreeVolume {
                volume: Decimal::from(volume),
                area: b_areas[index].clone(),
            },
            created: NOW.to_string(),
        });
        file2_records.push(json!({
            "effective_at": PREVIOUS_EFFECTIVE_AT,
            "volume": volume,
            "area": b_areas[index],
        }));
    }

    // Dataset 2, current-month effective: A and B readings higher than before.
    for index in 0..10 {
        let data_id = format!("data-a-current-{}", index);
        data_rows.push(data::Model {
            id: data_id.clone(),
            tenant_id: MAIN_TENANT_ID.to_string(),
            effective_at: CURRENT_EFFECTIVE_AT.to_string(),
        });
        let volume = a_current[index];
        data_histories.push(data_history::Model {
            id: format!("history-a-current-{}-initial", index),
            data_id,
            dataset_file_id: "dataset-file-2".to_string(),
            data: data_history::Data::TreeVolume {
                volume: Decimal::from(volume),
                area: a_areas[index].clone(),
            },
            created: NOW.to_string(),
        });
        file2_records.push(json!({
            "effective_at": CURRENT_EFFECTIVE_AT,
            "volume": volume,
            "area": a_areas[index],
        }));

        let b_data_id = format!("data-b-current-{}", index);
        data_rows.push(data::Model {
            id: b_data_id.clone(),
            tenant_id: MAIN_TENANT_ID.to_string(),
            effective_at: CURRENT_EFFECTIVE_AT.to_string(),
        });
        let b_volume = b_current[index];
        data_histories.push(data_history::Model {
            id: format!("history-b-current-{}-initial", index),
            data_id: b_data_id,
            dataset_file_id: "dataset-file-2".to_string(),
            data: data_history::Data::TreeVolume {
                volume: Decimal::from(b_volume),
                area: b_areas[index].clone(),
            },
            created: NOW.to_string(),
        });
        file2_records.push(json!({
            "effective_at": CURRENT_EFFECTIVE_AT,
            "volume": b_volume,
            "area": b_areas[index],
        }));
    }

    let dataset_files = vec![
        dataset_file::Model {
            id: "dataset-file-1".to_string(),
            dataset_id: "dataset-1".to_string(),
            file: file_json(&file1_records)?,
            format_version: FORMAT_VERSION.to_string(),
        },
        dataset_file::Model {
            id: "dataset-file-2".to_string(),
            dataset_id: "dataset-2".to_string(),
            file: file_json(&file2_records)?,
            format_version: FORMAT_VERSION.to_string(),
        },
    ];

    let reports = vec![
        report::Model {
            id: REPORT_1_ID.to_string(),
            tenant_id: MAIN_TENANT_ID.to_string(),
            period_start: "2026-11-01".to_string(),
            period_end: "2026-11-30".to_string(),
            algorithm_version: report::AlgorithmVersion::DummySum,
            created: REPORT_1_CREATED.to_string(),
        },
        report::Model {
            id: REPORT_2_ID.to_string(),
            tenant_id: MAIN_TENANT_ID.to_string(),
            period_start: "2026-12-01".to_string(),
            period_end: "2026-12-31".to_string(),
            algorithm_version: report::AlgorithmVersion::DummySum,
            created: REPORT_2_CREATED.to_string(),
        },
    ];

    let mut ledger = LedgerSeed::new(accounts);

    let volume_report1 = algorithm::volume_by_component_for_period(
        &data_rows,
        &data_histories,
        &project_components,
        REPORT_1_CREATED,
        "2026-11-01",
        "2026-11-30",
    );
    let mut report1_issued: HashMap<String, u32> = HashMap::new();
    let mut report1_has_rows = false;
    for component in &project_components {
        let volume = volume_report1
            .get(&component.id)
            .copied()
            .unwrap_or_default();
        let amount = u32::try_from(floored_credits(report::AlgorithmVersion::DummySum, volume))
            .unwrap_or_default();
        push_issuance_component(
            ISSUANCE_1_ID,
            REPORT_1_ID,
            MAIN_TENANT_ID,
            MAIN_HOLDING_ACCOUNT_ID,
            component,
            amount,
            REPORT_1_CREATED,
            &mut ledger,
            &mut report1_has_rows,
        );
        report1_issued.insert(component.id.clone(), amount);
    }

    let previous_volume_report2 = algorithm::volume_by_component_for_period(
        &data_rows,
        &data_histories,
        &project_components,
        REPORT_2_CREATED,
        "2026-11-01",
        "2026-11-30",
    );
    let current_volume_report2 = algorithm::volume_by_component_for_period(
        &data_rows,
        &data_histories,
        &project_components,
        REPORT_2_CREATED,
        "2026-12-01",
        "2026-12-31",
    );

    let mut report2_has_rows = false;
    for component in &project_components {
        let previous_volume = previous_volume_report2
            .get(&component.id)
            .copied()
            .unwrap_or_default();
        let current_volume = current_volume_report2
            .get(&component.id)
            .copied()
            .unwrap_or_default();
        let previously_issued = report1_issued
            .get(&component.id)
            .copied()
            .unwrap_or_default();

        // Normal monthly issuance is the current volume minus the latest
        // (corrected) previous-month volume. If later data changed an older
        // effective date, the difference between what was already issued and
        // the corrected amount is added/subtracted too. Every credit
        // calculation is rounded down to a whole credit.
        let normal = floored_credits(
            report::AlgorithmVersion::DummySum,
            current_volume - previous_volume,
        );
        let correction = floored_credits(report::AlgorithmVersion::DummySum, previous_volume)
            - i64::from(previously_issued);
        let amount = normal + correction;

        if amount > 0 {
            push_issuance_component(
                ISSUANCE_2_ID,
                REPORT_2_ID,
                MAIN_TENANT_ID,
                MAIN_HOLDING_ACCOUNT_ID,
                component,
                u32::try_from(amount).unwrap_or_default(),
                REPORT_2_CREATED,
                &mut ledger,
                &mut report2_has_rows,
            );
        }
    }

    // Transfer 60% of Main Company's holding balance per project component to
    // Polluting Company's holding account, in one transaction with one line per
    // component.
    let mut transfer_lines = Vec::new();
    for component in &project_components {
        let key = (MAIN_HOLDING_ACCOUNT_ID.to_string(), component.id.clone());
        let Some(main_apc_id) = ledger.apc_by_key.get(&key).cloned() else {
            continue;
        };
        let balance = ledger
            .balances
            .get(&main_apc_id)
            .copied()
            .unwrap_or_default();
        if balance == 0 {
            continue;
        }

        let polluting_apc_id =
            ledger.ensure_account_component(POLLUTING_HOLDING_ACCOUNT_ID, &component.id);
        let transfer_amount = (u64::from(balance) * 60 / 100) as u32;
        if transfer_amount == 0 {
            continue;
        }
        transfer_lines.push((
            component.id.clone(),
            main_apc_id,
            polluting_apc_id,
            transfer_amount,
        ));
    }

    if !transfer_lines.is_empty() {
        ledger.transactions.push(transaction::Model {
            id: TRANSFER_TRANSACTION_ID.to_string(),
            created: TRANSFER_CREATED.to_string(),
        });
        for (component_id, credit_from, debit_to, amount) in transfer_lines {
            ledger.add_transaction_component(
                TRANSFER_TRANSACTION_ID,
                &format!("tpc-{}-{}", TRANSFER_TRANSACTION_ID, component_id),
                &credit_from,
                &debit_to,
                amount,
            );
        }
    }

    // Retire 25% of Main Company's remaining holding balance per project
    // component, moving it into the tenant's retired account.
    let mut retire_lines = Vec::new();
    for component in &project_components {
        let key = (MAIN_HOLDING_ACCOUNT_ID.to_string(), component.id.clone());
        let Some(main_apc_id) = ledger.apc_by_key.get(&key).cloned() else {
            continue;
        };
        let balance = ledger
            .balances
            .get(&main_apc_id)
            .copied()
            .unwrap_or_default();
        if balance == 0 {
            continue;
        }

        let retired_apc_id =
            ledger.ensure_account_component(MAIN_RETIRED_ACCOUNT_ID, &component.id);
        let retire_amount = (u64::from(balance) * 25 / 100) as u32;
        if retire_amount == 0 {
            continue;
        }
        retire_lines.push((
            component.id.clone(),
            main_apc_id,
            retired_apc_id,
            retire_amount,
        ));
    }

    if !retire_lines.is_empty() {
        ledger.transactions.push(transaction::Model {
            id: RETIRE_TRANSACTION_ID.to_string(),
            created: RETIRE_CREATED.to_string(),
        });
        for (component_id, credit_from, debit_to, amount) in retire_lines {
            ledger.add_transaction_component(
                RETIRE_TRANSACTION_ID,
                &format!("tpc-{}-{}", RETIRE_TRANSACTION_ID, component_id),
                &credit_from,
                &debit_to,
                amount,
            );
        }
    }

    Ok(SeedRows {
        tenants,
        categories,
        accounts: ledger.accounts,
        account_project_components: ledger.account_project_components,
        users,
        groups,
        group_roles,
        user_groups,
        projects,
        project_components,
        datasets,
        dataset_files,
        data_rows,
        data_histories,
        reports,
        issuances: ledger.issuances,
        issuance_components: ledger.issuance_components,
        transactions: ledger.transactions,
        transaction_components: ledger.transaction_components,
    })
}

async fn add_rows<T: Serialize>(
    tx: &Transaction<'_>,
    store_name: &str,
    rows: &[T],
) -> Result<(), JsValue> {
    let store = tx.object_store(store_name).map_err(to_js)?;
    for row in rows {
        store
            .add(row)
            .serde()
            .map_err(to_js)?
            .await
            .map_err(to_js)?;
    }
    Ok(())
}

/// `POST /seed` — populate the demo data once. Calling it again is a no-op.
#[wasm_bindgen(js_name = seed)]
pub async fn seed() -> Result<(), JsValue> {
    let db = connection().await?;

    {
        let tx = db.transaction(tenant::STORE.name).build().map_err(to_js)?;
        let store = tx.object_store(tenant::STORE.name).map_err(to_js)?;
        let existing: Option<tenant::Model> = store
            .get(MAIN_TENANT_ID.to_string())
            .serde()
            .map_err(to_js)?
            .await
            .map_err(to_js)?;
        if existing.is_some() {
            return Ok(());
        }
    }

    let rows = build_rows()?;
    let store_names: Vec<&str> = entity::ALL.iter().map(|def| def.name).collect();
    let tx = db
        .transaction(store_names)
        .with_mode(TransactionMode::Readwrite)
        .build()
        .map_err(to_js)?;

    add_rows(&tx, tenant::STORE.name, &rows.tenants).await?;
    add_rows(&tx, project::STORE.name, &rows.projects).await?;
    add_rows(&tx, carbon_category::STORE.name, &rows.categories).await?;
    add_rows(&tx, project_component::STORE.name, &rows.project_components).await?;
    add_rows(&tx, user::STORE.name, &rows.users).await?;
    add_rows(&tx, group::STORE.name, &rows.groups).await?;
    add_rows(&tx, group_role::STORE.name, &rows.group_roles).await?;
    add_rows(&tx, user_group::STORE.name, &rows.user_groups).await?;
    add_rows(&tx, dataset::STORE.name, &rows.datasets).await?;
    add_rows(&tx, dataset_file::STORE.name, &rows.dataset_files).await?;
    add_rows(&tx, data::STORE.name, &rows.data_rows).await?;
    add_rows(&tx, data_history::STORE.name, &rows.data_histories).await?;
    add_rows(&tx, report::STORE.name, &rows.reports).await?;
    add_rows(&tx, account::STORE.name, &rows.accounts).await?;
    add_rows(
        &tx,
        account_project_component::STORE.name,
        &rows.account_project_components,
    )
    .await?;
    add_rows(&tx, issuance::STORE.name, &rows.issuances).await?;
    add_rows(
        &tx,
        issuance_project_component::STORE.name,
        &rows.issuance_components,
    )
    .await?;
    add_rows(&tx, transaction::STORE.name, &rows.transactions).await?;
    add_rows(
        &tx,
        transaction_project_component::STORE.name,
        &rows.transaction_components,
    )
    .await?;

    tx.commit().await.map_err(to_js)?;

    Ok(())
}
