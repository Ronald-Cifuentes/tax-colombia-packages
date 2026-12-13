use dian::catalog::{
    self as invoicing, Catalog, Code, Department, DocumentType, IdentificationType,
    ItemIdentificationType, Municipality, Row, Tax,
};
use dian_payroll::catalog::{self as payroll, Rate};
use serde_json::Value;

use crate::Failure;
use crate::json::{Json, objects};

objects! {
    Code { id, name, code }
    Department { id, country_id, name, code }
    Municipality { id, department_id, name, code, facturador_code }
    Tax { id, name, description, code }
    IdentificationType { id, name, code, rips_code }
    DocumentType { id, name, code, algorithm, prefix }
    ItemIdentificationType { id, name, code, agency_code }
    Rate { id, name, code, percentage }
}

fn rows<T: Row + Json>(catalog: &Catalog<T>) -> String {
    catalog
        .iter()
        .map(Json::json)
        .collect::<Value>()
        .to_string()
}

macro_rules! catalogs {
    ($name:expr => $($module:ident [$($catalog:ident)+])+) => {
        match $name {
            $($(stringify!($catalog) => Ok(rows($module::$catalog())),)+)+
            unknown => Err(Failure(format!("unknown catalog {unknown}"))),
        }
    };
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn catalog(name: &str) -> Result<String, Failure> {
    catalogs!(name =>
        invoicing [
            countries credit_note_discrepancy_responses credit_note_discrepancy_responses_sd debit_note_discrepancy_responses
            departments discounts events health_type_document_identifications incoterms languages municipalities
            payment_forms payment_methods prepaid_payment_types reference_prices taxes type_currencies type_discounts
            type_document_identifications type_documents type_environments type_generation_transmitions
            type_item_identifications type_liabilities type_operations type_organizations type_regimes type_rejections
            type_spds unit_measures
        ]
        payroll [
            payroll_periods payroll_type_document_identifications sub_type_workers type_contracts type_disabilities
            type_law_deductions type_overtime_surcharges type_workers
        ]
    )
}
