use dian::catalog;
use dian::extensions::Resolution;
use dian::header::{Issuer, Moment};
use dian::invoice::{InvoiceOperation, InvoiceRequest, render_invoice};
use dian::parties::Company;
use dian::unique_code::{Stamp, stamp};
use serde_json::{Value, json};

pub const SOFTWARE_ID: &str = "a3b1c2d4-0000-4000-8000-000000000001";
pub const SOFTWARE_PIN: &str = "12345";
pub const SUPPORT_SOFTWARE_ID: &str = "b4c2d3e5-0000-4000-8000-000000000011";
pub const SUPPORT_SOFTWARE_PIN: &str = "54321";
pub const TECHNICAL_KEY: &str = "fc8eac422eba16e22ffd8c6f94b3f40a6e38162c";
pub const TESTING_CATALOG: &str = "https://catalogo-vpfe-hab.dian.gov.co";
pub const PRODUCTION_CATALOG: &str = "https://catalogo-vpfe.dian.gov.co";

pub fn oracle_company() -> Company {
    Company {
        name: "ORACLE TEST SAS".into(),
        email: "oracle@example.com".into(),
        identification_number: "900123456".into(),
        dv: Some("8".into()),
        type_document_identification_id: 6,
        type_organization_id: 1,
        type_regime_id: 1,
        type_liability_id: 14,
        type_liability_ids: Vec::new(),
        municipality_id: 820,
        country_id: 46,
        language_id: 79,
        tax_id: 1,
        merchant_registration: "0000000-00".into(),
        address: "CALLE 1 # 2-3".into(),
        phone: "3001234567".into(),
    }
}

pub fn issuer<'a>(company: &'a Company, software_id: &'a str, catalog_url: &'a str) -> Issuer<'a> {
    Issuer {
        company,
        software_id,
        environment: catalog::type_environments()
            .get(2)
            .expect("testing environment"),
        currency: catalog::type_currencies().get(35).expect("peso"),
        catalog_url,
    }
}

pub fn resolution(
    type_document_id: u32,
    prefix: &str,
    number: Option<&str>,
    range: (u64, u64),
) -> Resolution {
    Resolution {
        type_document_id,
        prefix: Some(prefix.into()),
        resolution: number.map(Into::into),
        technical_key: Some(TECHNICAL_KEY.into()),
        from: range.0,
        to: range.1,
        date_from: Some("2019-01-19".into()),
        date_to: Some("2030-01-19".into()),
    }
}

pub fn testing_resolution() -> Resolution {
    resolution(1, "SETP", Some("18760000001"), (990_000_000, 995_000_000))
}

pub fn moment(time: &'static str) -> Moment<'static> {
    Moment {
        date: "2026-12-11",
        time,
    }
}

pub fn equivalent_document(type_document_id: u32) -> Value {
    json!({
        "number": 1, "type_document_id": type_document_id, "date": "2025-10-01", "time": "20:00:00",
        "software_manufacturer": {"name": "Ana Gómez", "business_name": "SOFTWARE SAS", "software_name": "Taquilla Fácil"},
        "customer": {"identification_number": "222222222222", "name": "Consumidor Final", "email": "cliente@example.com"},
        "payment_form": {"payment_form_id": 1, "payment_method_id": 10},
        "tax_totals": [{"tax_id": 1, "tax_amount": "3800.00", "percent": "19.00", "taxable_amount": "20000.00"}],
        "legal_monetary_totals": {"line_extension_amount": "20000.00", "tax_exclusive_amount": "20000.00", "tax_inclusive_amount": "23800.00", "payable_amount": "23800.00"},
        "invoice_lines": [{"unit_measure_id": 70, "invoiced_quantity": "2", "line_extension_amount": "20000.00", "description": "Boleta", "code": "BOL",
            "type_item_identification_id": 4, "price_amount": "10000.00", "base_quantity": "1",
            "tax_totals": [{"tax_id": 1, "tax_amount": "3800.00", "taxable_amount": "20000.00", "percent": "19.00"}]}]
    })
}

pub fn render_equivalent(document: Value, prefix: &str) -> String {
    let request: InvoiceRequest =
        serde_json::from_value(document).expect("equivalent document request");
    let company = oracle_company();
    let numbering = resolution(
        request.header.type_document_id.0,
        prefix,
        Some("18760000099"),
        (1, 5000),
    );
    render_invoice(
        &request,
        InvoiceOperation::Standard,
        &issuer(&company, SOFTWARE_ID, TESTING_CATALOG),
        &numbering,
        moment("20:00:00"),
    )
    .expect("equivalent document")
}

pub fn equivalent_code(xml: &str) -> String {
    stamp(
        xml,
        &Stamp {
            software_id: SOFTWARE_ID,
            software_pin: SOFTWARE_PIN,
            technical_key: None,
        },
    )
    .expect("stamped equivalent document")
    .code
}

#[derive(Debug, PartialEq, Eq)]
pub struct Node {
    pub name: String,
    pub attributes: Vec<(String, String)>,
    pub text: String,
    pub children: Vec<Node>,
}

pub fn normalized(xml: &str) -> Node {
    let document = roxmltree::Document::parse(xml).expect("well-formed XML");
    convert(document.root_element())
}

fn convert(node: roxmltree::Node) -> Node {
    let mut attributes: Vec<(String, String)> = node
        .attributes()
        .map(|attribute| {
            (
                format!(
                    "{}{}",
                    attribute.namespace().unwrap_or_default(),
                    attribute.name()
                ),
                attribute.value().to_owned(),
            )
        })
        .collect();
    attributes.sort();
    Node {
        name: format!(
            "{}{}",
            node.tag_name().namespace().unwrap_or_default(),
            node.tag_name().name()
        ),
        attributes,
        text: node
            .children()
            .filter(roxmltree::Node::is_text)
            .map(|text| text.text().unwrap_or_default())
            .collect::<String>()
            .trim()
            .to_owned(),
        children: node
            .children()
            .filter(roxmltree::Node::is_element)
            .map(convert)
            .collect(),
    }
}
