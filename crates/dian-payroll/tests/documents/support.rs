use std::collections::BTreeMap;

use dian::catalog;
use dian::parties::Company;
use dian::unique_code::sha384_hex;
use dian_payroll::employer::Issuer;
use roxmltree::{Document, Node};
use serde_json::Value;

pub const SOFTWARE_ID: &str = "a3b1c2d4-0000-4000-8000-000000000002";
pub const SOFTWARE_PIN: &str = "12345";
pub const CATALOG_URL: &str = "https://catalogo-vpfe-hab.dian.gov.co";
pub const TIME: &str = "10:15:30";
pub const PAYROLL: &str = include_str!("../fixtures/apidian/payroll.json");
pub const REPLACEMENT: &str = include_str!("../fixtures/apidian/payroll-adjust-note-replace.json");
pub const DELETION: &str = include_str!("../fixtures/apidian/payroll-adjust-note-delete.json");

pub fn company() -> Company {
    Company {
        name: "ORACLE TEST SAS".into(),
        email: "oracle@example.com".into(),
        identification_number: "900123456".into(),
        dv: Some("8".into()),
        type_document_identification_id: 6,
        type_organization_id: 1,
        type_regime_id: 1,
        type_liability_id: 14,
        municipality_id: 820,
        country_id: 46,
        language_id: 79,
        tax_id: 1,
        address: "CALLE 1 # 2-3".into(),
        ..Company::default()
    }
}

pub fn issuer(company: &Company) -> Issuer<'_> {
    Issuer {
        company,
        software_id: SOFTWARE_ID,
        software_pin: SOFTWARE_PIN,
        environment: catalog::type_environments()
            .get(2)
            .expect("testing environment"),
        currency: catalog::type_currencies().get(35).expect("colombian peso"),
        catalog_url: CATALOG_URL,
    }
}

pub fn json(source: &str) -> Value {
    serde_json::from_str(source).expect("apidian request")
}

pub fn balanced(source: &str, accrued_total: &str, deductions_total: &str) -> Value {
    let mut request = json(source);
    request["accrued"]["accrued_total"] = Value::from(accrued_total);
    request["deductions"]["deductions_total"] = Value::from(deductions_total);
    request
}

fn element<'a, 'input>(document: &'a Document<'input>, path: &[&str]) -> Node<'a, 'input> {
    path.iter().fold(document.root_element(), |node, name| {
        node.children()
            .find(|child| child.has_tag_name(*name))
            .unwrap_or_else(|| panic!("{name} is missing"))
    })
}

pub fn children(xml: &str, path: &[&str]) -> Vec<String> {
    let document = Document::parse(xml).expect("well-formed XML");
    element(&document, path)
        .children()
        .filter(Node::is_element)
        .map(|node| node.tag_name().name().to_owned())
        .collect()
}

pub fn attributes(xml: &str, path: &[&str]) -> BTreeMap<String, String> {
    let document = Document::parse(xml).expect("well-formed XML");
    element(&document, path)
        .attributes()
        .map(|attribute| (attribute.name().to_owned(), attribute.value().to_owned()))
        .collect()
}

pub fn text(xml: &str, path: &[&str]) -> String {
    let document = Document::parse(xml).expect("well-formed XML");
    element(&document, path)
        .text()
        .unwrap_or_default()
        .to_owned()
}

pub fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

pub fn cune(xml: &str, group: &[&str], figures: [&str; 4]) -> String {
    let at = |name: &'static str| [group, &[name]].concat();
    let sequence = attributes(xml, &at("NumeroSecuenciaXML"));
    let information = attributes(xml, &at("InformacionGeneral"));
    let employer = attributes(xml, &at("Empleador"));
    let [earned, deducted, paid, worker] = figures;
    sha384_hex(
        &[
            sequence["Numero"].as_str(),
            &information["FechaGen"],
            &information["HoraGen"],
            earned,
            deducted,
            paid,
            &employer["NIT"],
            worker,
            &information["TipoXML"],
            SOFTWARE_PIN,
            &information["Ambiente"],
        ]
        .concat(),
    )
}
