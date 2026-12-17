//! Browser tests.
//!
//! IndexedDB only exists in a real browser, so these run with
//! `wasm-pack test --headless --chrome`. See `backend/tests/web.rs`.

#![cfg(target_arch = "wasm32")]

extern crate wasm_bindgen_test;
use wasm_bindgen_test::*;

use indexed_db_futures::database::Database;

wasm_bindgen_test_configure!(run_in_browser);

fn sorted_store_names(db: &Database) -> Vec<String> {
    let mut names: Vec<String> = db.object_store_names().collect();
    names.sort();
    names
}

fn sorted_names<I: IntoIterator<Item = String>>(items: I) -> Vec<String> {
    let mut names: Vec<String> = items.into_iter().collect();
    names.sort();
    names
}

fn expected_store_names() -> Vec<String> {
    let mut names: Vec<String> = backend::entity::ALL
        .iter()
        .map(|def| def.name.to_string())
        .collect();
    names.sort();
    names
}

#[wasm_bindgen_test]
async fn connection_creates_every_store() {
    let db = backend::db::connection().await.expect("connection");
    assert_eq!(sorted_store_names(&db), expected_store_names());
}

/// A store added to `entity::ALL` after a database already exists must appear
/// on the next version bump, and the upgrade must not recreate the stores that
/// are already there.
#[wasm_bindgen_test]
async fn upgrade_creates_stores_missing_from_an_existing_database() {
    const TEST_DB: &str = "carbon-upgrade-test";

    let db = Database::open(TEST_DB)
        .with_version(1u8)
        .with_on_upgrade_needed(|_event, db| backend::db::upgrade(0.0, db))
        .await
        .expect("create database");
    assert_eq!(sorted_store_names(&db), expected_store_names());
    db.close();

    // Drop a store to stand in for an entity that was added later.
    let db = Database::open(TEST_DB)
        .with_version(2u8)
        .with_on_upgrade_needed(|event, db| {
            backend::db::upgrade(event.old_version(), db.clone())?;
            db.delete_object_store("transaction")
        })
        .await
        .expect("drop store");
    assert!(!sorted_store_names(&db)
        .iter()
        .any(|name| name == "transaction"));
    db.close();

    let db = Database::open(TEST_DB)
        .with_version(3u8)
        .with_on_upgrade_needed(|event, db| backend::db::upgrade(event.old_version(), db))
        .await
        .expect("upgrade");
    assert_eq!(sorted_store_names(&db), expected_store_names());
}

use std::collections::{HashMap, HashSet};

use indexed_db_futures::prelude::*;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::de::DeserializeOwned;

use backend::entity::{
    account, carbon_category, data, data_history, dataset, dataset_file, group, group_role,
    issuance, issuance_project_component, project, project_component, report, tenant,
    tenant_carbon_category_account, transaction, user, user_group,
};

async fn all_rows<T: DeserializeOwned>(db: &Database, store_name: &str) -> Vec<T> {
    let tx = db.transaction(store_name).build().expect("transaction");
    let store = tx.object_store(store_name).expect("object store");
    let rows = store
        .get_all::<T>()
        .serde()
        .expect("get_all")
        .await
        .expect("get_all await");
    rows.collect::<Result<Vec<_>, _>>().expect("rows")
}

fn credits(volume: Decimal) -> f64 {
    (volume * Decimal::new(5, 1) * Decimal::new(367, 2))
        .to_f64()
        .expect("f64")
}

fn assert_close(left: f64, right: f64) {
    assert!(
        (left - right).abs() < 1e-4,
        "expected {left} to be close to {right}"
    );
}

#[wasm_bindgen_test]
async fn seed_populates_demo_data_and_adjustments() {
    backend::api::seed::seed().await.expect("seed");
    backend::api::seed::seed()
        .await
        .expect("seed is idempotent");

    let db = backend::db::connection().await.expect("connection");

    let tenants: Vec<tenant::Model> = all_rows(&db, tenant::STORE.name).await;
    let categories: Vec<carbon_category::Model> = all_rows(&db, carbon_category::STORE.name).await;
    let accounts: Vec<account::Model> = all_rows(&db, account::STORE.name).await;
    let tenant_accounts: Vec<tenant_carbon_category_account::Model> =
        all_rows(&db, tenant_carbon_category_account::STORE.name).await;
    let users: Vec<user::Model> = all_rows(&db, user::STORE.name).await;
    let groups: Vec<group::Model> = all_rows(&db, group::STORE.name).await;
    let group_roles: Vec<group_role::Model> = all_rows(&db, group_role::STORE.name).await;
    let user_groups: Vec<user_group::Model> = all_rows(&db, user_group::STORE.name).await;
    let projects: Vec<project::Model> = all_rows(&db, project::STORE.name).await;
    let components: Vec<project_component::Model> =
        all_rows(&db, project_component::STORE.name).await;
    let datasets: Vec<dataset::Model> = all_rows(&db, dataset::STORE.name).await;
    let dataset_files: Vec<dataset_file::Model> = all_rows(&db, dataset_file::STORE.name).await;
    let data_rows: Vec<data::Model> = all_rows(&db, data::STORE.name).await;
    let histories: Vec<data_history::Model> = all_rows(&db, data_history::STORE.name).await;
    let reports: Vec<report::Model> = all_rows(&db, report::STORE.name).await;
    let issuances: Vec<issuance::Model> = all_rows(&db, issuance::STORE.name).await;
    let issuance_rows: Vec<issuance_project_component::Model> =
        all_rows(&db, issuance_project_component::STORE.name).await;
    let transactions: Vec<transaction::Model> = all_rows(&db, transaction::STORE.name).await;

    assert_eq!(
        sorted_names(tenants.iter().map(|row| row.title.clone())),
        vec!["Main Company", "Polluting Company"]
    );
    assert_eq!(
        sorted_names(categories.iter().map(|row| row.name.clone())),
        vec!["avoidance", "removal"]
    );
    assert_eq!(accounts.len(), 10);
    assert_eq!(tenant_accounts.len(), 4);
    assert_eq!(users.len(), 2);
    assert_eq!(groups.len(), 2);
    assert_eq!(group_roles.len(), 8);
    assert_eq!(user_groups.len(), 2);
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].name, "Dummy Forestation");
    assert_eq!(components.len(), 2);
    assert!(components
        .iter()
        .all(|component| component.carbon_category_id == "category-removal"));
    assert_eq!(datasets.len(), 2);
    assert_eq!(dataset_files.len(), 2);
    assert!(dataset_files
        .iter()
        .all(|file| file.format_version == "2026-12-17" && !file.file.is_empty()));
    assert_eq!(data_rows.len(), 40);
    assert_eq!(histories.len(), 43);
    assert_eq!(reports.len(), 2);
    assert_eq!(issuances.len(), 2);
    assert_eq!(issuance_rows.len(), 3);
    assert_eq!(transactions.len(), 4);

    // Groups and role sets.
    let group_by_title: HashMap<_, _> = groups
        .iter()
        .map(|group| (group.title.as_str(), group.id.as_str()))
        .collect();
    assert_eq!(group_by_title.get("Superuser"), Some(&"group-superuser"));
    assert_eq!(group_by_title.get("Admin"), Some(&"group-admin"));

    let superuser_roles: HashSet<_> = group_roles
        .iter()
        .filter(|row| row.group_id == "group-superuser")
        .map(|row| row.role)
        .collect();
    assert_eq!(superuser_roles.len(), 5);
    assert!(superuser_roles.contains(&group_role::Role::IssuanceCreate));
    let admin_roles: HashSet<_> = group_roles
        .iter()
        .filter(|row| row.group_id == "group-admin")
        .map(|row| row.role)
        .collect();
    assert_eq!(admin_roles.len(), 3);
    assert!(admin_roles.contains(&group_role::Role::Analytic));
    assert!(admin_roles.contains(&group_role::Role::CreditMoveToOtherTenant));
    assert!(admin_roles.contains(&group_role::Role::CreditRetire));
    assert!(!admin_roles.contains(&group_role::Role::ReportCreate));
    assert!(!admin_roles.contains(&group_role::Role::IssuanceCreate));

    // Account titles and project component categories.
    assert!(accounts
        .iter()
        .any(|account| account.title == "Holding - removal - Main Company"));
    assert!(accounts
        .iter()
        .any(|account| account.title == "Retirement - avoidance - Polluting Company"));
    assert_eq!(
        accounts
            .iter()
            .filter(|account| account.title.starts_with("Source -"))
            .count(),
        2
    );

    // The three revised A readings are lower than their originals.
    let mut initial_a: HashMap<String, Decimal> = HashMap::new();
    let mut initial_a_sum = Decimal::ZERO;
    for history in histories
        .iter()
        .filter(|h| h.dataset_file_id == "dataset-file-1")
    {
        let data_history::Data::TreeVolume { volume, .. } = history.data;
        initial_a.insert(history.data_id.clone(), volume);
        initial_a_sum += volume;
    }
    assert_eq!(initial_a.len(), 10);
    let mut revisions = 0;
    for history in histories.iter().filter(|h| h.id.ends_with("-revision")) {
        let data_history::Data::TreeVolume { volume, .. } = history.data;
        let original = initial_a.get(&history.data_id).expect("original volume");
        assert!(volume < *original);
        revisions += 1;
    }
    assert_eq!(revisions, 3);

    let mut current_a_sum = Decimal::ZERO;
    let mut current_b_sum = Decimal::ZERO;
    let mut previous_b_sum = Decimal::ZERO;
    for history in histories
        .iter()
        .filter(|h| h.dataset_file_id == "dataset-file-2")
    {
        let data_history::Data::TreeVolume { volume, .. } = history.data;
        if history.data_id.starts_with("data-a-current-") {
            current_a_sum += volume;
        } else if history.data_id.starts_with("data-b-current-") {
            current_b_sum += volume;
        } else if history.data_id.starts_with("data-b-prev-") {
            previous_b_sum += volume;
        }
    }
    assert!(previous_b_sum > Decimal::ZERO);

    // Report/issuance amounts: report 2 nets out the overcredit from report 1
    // and adds the current-month difference.
    let report1_issuance = issuances
        .iter()
        .find(|issuance| issuance.report_id == "report-2026-11")
        .expect("report 1 issuance");
    let report2_issuance = issuances
        .iter()
        .find(|issuance| issuance.report_id == "report-2026-12")
        .expect("report 2 issuance");

    let report1_amount: f64 = issuance_rows
        .iter()
        .filter(|row| row.issuance_id == report1_issuance.id)
        .map(|row| row.amount)
        .sum();
    let report2_amount: f64 = issuance_rows
        .iter()
        .filter(|row| row.issuance_id == report2_issuance.id)
        .map(|row| row.amount)
        .sum();
    let report2_component1: f64 = issuance_rows
        .iter()
        .filter(|row| {
            row.issuance_id == report2_issuance.id
                && row.project_component_id == "component-forest-1"
        })
        .map(|row| row.amount)
        .sum();
    let report2_component2: f64 = issuance_rows
        .iter()
        .filter(|row| {
            row.issuance_id == report2_issuance.id
                && row.project_component_id == "component-forest-2"
        })
        .map(|row| row.amount)
        .sum();

    assert_close(report1_amount, credits(initial_a_sum));
    assert_close(report2_component1, credits(current_a_sum - initial_a_sum));
    assert_close(report2_component2, credits(current_b_sum));
    assert_close(report2_amount, report2_component1 + report2_component2);

    // Every issuance component is issued and linked to a transaction.
    assert!(issuance_rows.iter().all(|row| row.is_issued));
    assert!(issuance_rows
        .iter()
        .all(|row| row.transaction_id.as_deref().is_some()));
    for row in &issuance_rows {
        let tx = transactions
            .iter()
            .find(|tx| Some(&tx.id) == row.transaction_id.as_ref())
            .expect("issuance transaction");
        let component = components
            .iter()
            .find(|component| component.id == row.project_component_id)
            .expect("component");
        assert_eq!(tx.credit_from, component.source_account_id);
        assert_eq!(tx.debit_to, "account-holding-main-removal");
        assert_close(tx.amount, row.amount);
    }

    // Main Company keeps 40% and Polluting Company receives 60%.
    let main_holding_id = tenant_accounts
        .iter()
        .find(|row| row.tenant_id == "tenant-main" && row.carbon_category_id == "category-removal")
        .expect("main removal account")
        .holding_account_id
        .clone();
    let polluting_holding_id = tenant_accounts
        .iter()
        .find(|row| {
            row.tenant_id == "tenant-polluting" && row.carbon_category_id == "category-removal"
        })
        .expect("polluting removal account")
        .holding_account_id
        .clone();
    let total_issued: f64 = transactions
        .iter()
        .filter(|tx| tx.debit_to == main_holding_id)
        .map(|tx| tx.amount)
        .sum();
    let transfer = transactions
        .iter()
        .find(|tx| tx.credit_from == main_holding_id && tx.debit_to == polluting_holding_id)
        .expect("transfer transaction");
    assert_close(transfer.amount, total_issued * 0.6);
    assert_close(
        total_issued,
        credits(current_a_sum) + credits(current_b_sum),
    );
}
