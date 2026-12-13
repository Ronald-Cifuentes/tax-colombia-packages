use dian_wasm::Failure;
use dian_wasm::catalog::catalog;
use serde_json::{Value, json};

const CATALOGS: [&str; 38] = [
    "countries",
    "credit_note_discrepancy_responses",
    "credit_note_discrepancy_responses_sd",
    "debit_note_discrepancy_responses",
    "departments",
    "discounts",
    "events",
    "health_type_document_identifications",
    "incoterms",
    "languages",
    "municipalities",
    "payment_forms",
    "payment_methods",
    "prepaid_payment_types",
    "reference_prices",
    "taxes",
    "type_currencies",
    "type_discounts",
    "type_document_identifications",
    "type_documents",
    "type_environments",
    "type_generation_transmitions",
    "type_item_identifications",
    "type_liabilities",
    "type_operations",
    "type_organizations",
    "type_regimes",
    "type_rejections",
    "type_spds",
    "unit_measures",
    "payroll_periods",
    "payroll_type_document_identifications",
    "sub_type_workers",
    "type_contracts",
    "type_disabilities",
    "type_law_deductions",
    "type_overtime_surcharges",
    "type_workers",
];

fn rows(name: &str) -> Vec<Value> {
    serde_json::from_str(&catalog(name).expect("known catalog")).expect("catalog rows")
}

#[test]
fn every_catalog_lists_its_rows() {
    for name in CATALOGS {
        assert!(!rows(name).is_empty(), "{name}");
    }
}

#[test]
fn rows_keep_every_column_of_their_table() {
    let first = |name: &str| rows(name).swap_remove(0);
    assert_eq!(
        first("type_environments"),
        json!({ "id": 1, "name": "Producción", "code": "1" })
    );
    assert_eq!(first("departments")["country_id"], 46);
    assert!(first("municipalities").get("facturador_code").is_some());
    assert!(first("taxes").get("description").is_some());
    assert!(
        first("type_document_identifications")
            .get("rips_code")
            .is_some()
    );
    assert!(first("type_documents").get("algorithm").is_some());
    assert!(
        first("type_item_identifications")
            .get("agency_code")
            .is_some()
    );
}

#[test]
fn unknown_catalogs_are_reported() {
    assert_eq!(
        catalog("users"),
        Err(Failure("unknown catalog users".to_owned()))
    );
}
