use std::fmt::Write as _;

use roxmltree::{Document, Node};
use sha2::{Digest, Sha384};

use crate::header::{CODE_PLACEHOLDER, DocumentError};

#[cfg(test)]
mod tests;

use crate::ubl::{AGGREGATE_COMPONENTS as CAC, BASIC_COMPONENTS as CBC};
const APPLICATION_RESPONSE: &str =
    "urn:oasis:names:specification:ubl:schema:xsd:ApplicationResponse-2";
const ZERO_TAX: &str = "0.00";
const BLANK_ENDORSEMENT: &str = "2";
const ENDORSEMENTS: [&str; 3] = ["037", "038", "039"];
const EVERY_INVOICE_MANDATE: &str = "3";
const EVERY_INVOICE_REFERENCE: &str = "1";
const EVERY_INVOICE_TYPE: &str = "01";
const INVOICE_ALGORITHM: &str = "CUFE-SHA384";
const SUPPORT_ALGORITHM: &str = "CUDS-SHA384";

#[derive(Debug, Clone, Copy)]
pub struct Stamp<'a> {
    pub software_id: &'a str,
    pub software_pin: &'a str,
    pub technical_key: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stamped {
    pub xml: String,
    pub code: String,
    pub qr: String,
}

#[must_use]
pub fn sha384_hex(text: &str) -> String {
    Sha384::digest(text.as_bytes())
        .iter()
        .fold(String::with_capacity(96), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

fn child<'a, 'input>(
    node: Node<'a, 'input>,
    namespace: &str,
    name: &str,
) -> Option<Node<'a, 'input>> {
    node.children()
        .find(|candidate| candidate.has_tag_name((namespace, name)))
}

fn path<'a, 'input>(node: Node<'a, 'input>, steps: &[(&str, &str)]) -> Option<Node<'a, 'input>> {
    steps.iter().try_fold(node, |current, (namespace, name)| {
        child(current, namespace, name)
    })
}

fn text_at(
    node: Node,
    steps: &[(&str, &str)],
    label: &'static str,
) -> Result<String, DocumentError> {
    path(node, steps)
        .map(|found| found.text().unwrap_or_default().to_owned())
        .ok_or(DocumentError::Missing(label))
}

fn tax_amount(root: Node, code: &str) -> String {
    root.children()
        .filter(|node| node.has_tag_name((CAC, "TaxTotal")))
        .find(|total| {
            total
                .children()
                .filter(|node| node.has_tag_name((CAC, "TaxSubtotal")))
                .any(|subtotal| {
                    path(
                        subtotal,
                        &[(CAC, "TaxCategory"), (CAC, "TaxScheme"), (CBC, "ID")],
                    )
                    .and_then(|id| id.text())
                    .is_some_and(|id| id.trim() == code)
                })
        })
        .and_then(|total| child(total, CBC, "TaxAmount"))
        .and_then(|amount| amount.text())
        .unwrap_or(ZERO_TAX)
        .to_owned()
}

struct Composition {
    composed: String,
    number: String,
    qr_key: Option<String>,
    qr_template: String,
}

struct Issue {
    number: String,
    date: String,
    time: String,
}

fn composition(xml: &str, stamp: &Stamp) -> Result<Composition, DocumentError> {
    let document =
        Document::parse(xml).map_err(|error| DocumentError::Malformed(error.to_string()))?;
    let root = document.root_element();
    let issue = Issue {
        number: text_at(root, &[(CBC, "ID")], "cbc:ID")?,
        date: text_at(root, &[(CBC, "IssueDate")], "cbc:IssueDate")?,
        time: text_at(root, &[(CBC, "IssueTime")], "cbc:IssueTime")?,
    };
    let qr_template = document
        .descendants()
        .find(|node| node.tag_name().name() == "QRCode")
        .and_then(|node| node.text())
        .unwrap_or_default()
        .to_owned();
    let (composed, qr_key) = if root.has_tag_name((APPLICATION_RESPONSE, "ApplicationResponse")) {
        event_composition(root, &issue, stamp)?
    } else {
        (document_composition(root, &issue, stamp)?, None)
    };
    Ok(Composition {
        composed,
        number: issue.number,
        qr_key,
        qr_template,
    })
}

fn event_composition(
    root: Node,
    issue: &Issue,
    stamp: &Stamp,
) -> Result<(String, Option<String>), DocumentError> {
    let response = (CAC, "DocumentResponse");
    let reference = (CAC, "DocumentReference");
    let response_code = path(root, &[response, (CAC, "Response"), (CBC, "ResponseCode")])
        .ok_or(DocumentError::Missing("cbc:ResponseCode"))?;
    let code = response_code.text().unwrap_or_default();
    let list_id = response_code.attribute("listID").unwrap_or_default();
    let receiver = company_id(root, &[(CAC, "ReceiverParty")], "ReceiverParty CompanyID")?;
    let referenced = |name, label| text_at(root, &[response, reference, (CBC, name)], label);
    let head = [issue.number.as_str(), &issue.date, &issue.time];
    if list_id == BLANK_ENDORSEMENT && ENDORSEMENTS.contains(&code) {
        let tail = [
            receiver.as_str(),
            code,
            list_id,
            &referenced("ID", "DocumentReference cbc:ID")?,
            &referenced("DocumentTypeCode", "cbc:DocumentTypeCode")?,
            stamp.software_pin,
        ];
        let qr_key = referenced("UUID", "DocumentReference cbc:UUID")?;
        return Ok(([&head[..], &tail].concat().concat(), Some(qr_key)));
    }
    let sender = company_id(root, &[(CAC, "SenderParty")], "SenderParty CompanyID")?;
    if list_id == EVERY_INVOICE_MANDATE {
        let tail = [
            sender.as_str(),
            &receiver,
            code,
            EVERY_INVOICE_REFERENCE,
            EVERY_INVOICE_TYPE,
            stamp.software_pin,
        ];
        return Ok(([&head[..], &tail].concat().concat(), None));
    }
    let tail = [
        sender.as_str(),
        &receiver,
        code,
        &referenced("ID", "DocumentReference cbc:ID")?,
        &referenced("DocumentTypeCode", "cbc:DocumentTypeCode")?,
        stamp.software_pin,
    ];
    let qr_key = referenced("UUID", "DocumentReference cbc:UUID")?;
    Ok(([&head[..], &tail].concat().concat(), Some(qr_key)))
}

fn document_composition(root: Node, issue: &Issue, stamp: &Stamp) -> Result<String, DocumentError> {
    let algorithm = path(root, &[(CBC, "UUID")])
        .and_then(|uuid| uuid.attribute("schemeName"))
        .unwrap_or_default();
    let totals = if root.tag_name().name() == "DebitNote" {
        "RequestedMonetaryTotal"
    } else {
        "LegalMonetaryTotal"
    };
    let line_extension = text_at(
        root,
        &[(CAC, totals), (CBC, "LineExtensionAmount")],
        "LineExtensionAmount",
    )?;
    let payable = text_at(
        root,
        &[(CAC, totals), (CBC, "PayableAmount")],
        "PayableAmount",
    )?;
    let value_added_tax = tax_amount(root, "01");
    let parties = [
        company_id(
            root,
            &[(CAC, "AccountingSupplierParty"), (CAC, "Party")],
            "supplier CompanyID",
        )?,
        company_id(
            root,
            &[(CAC, "AccountingCustomerParty"), (CAC, "Party")],
            "customer CompanyID",
        )?,
    ]
    .concat();
    let environment = text_at(
        root,
        &[(CBC, "ProfileExecutionID")],
        "cbc:ProfileExecutionID",
    )?;
    let header = [
        issue.number.as_str(),
        &issue.date,
        &issue.time,
        &line_extension,
        "01",
        &value_added_tax,
    ];
    if algorithm == SUPPORT_ALGORITHM {
        let tail = [payable.as_str(), &parties, stamp.software_pin, &environment];
        return Ok([&header[..], &tail].concat().concat());
    }
    let secret = if algorithm == INVOICE_ALGORITHM {
        stamp
            .technical_key
            .ok_or(DocumentError::Missing("technical key"))?
    } else {
        stamp.software_pin
    };
    let other_taxes = ["04", &tax_amount(root, "04"), "03", &tax_amount(root, "03")].concat();
    let tail = [
        other_taxes.as_str(),
        &payable,
        &parties,
        secret,
        &environment,
    ];
    Ok([&header[..], &tail].concat().concat())
}

fn company_id(
    root: Node,
    party: &[(&str, &str)],
    label: &'static str,
) -> Result<String, DocumentError> {
    let steps = [party, &[(CAC, "PartyTaxScheme"), (CBC, "CompanyID")]].concat();
    text_at(root, &steps, label)
}

fn fill_empty(xml: &str, tag: &str, value: &str) -> Result<String, DocumentError> {
    let opening = format!("<{tag}");
    let start = xml
        .find(&opening)
        .ok_or(DocumentError::Missing("an empty element to stamp"))?;
    let end = xml[start..]
        .find('>')
        .filter(|&offset| xml[start..start + offset].ends_with('/'))
        .map(|offset| start + offset)
        .ok_or(DocumentError::Missing("an empty element to stamp"))?;
    Ok([&xml[..end - 1], ">", value, "</", tag, ">", &xml[end + 1..]].concat())
}

pub fn stamp(xml: &str, stamp: &Stamp) -> Result<Stamped, DocumentError> {
    let composition = composition(xml, stamp)?;
    let code = sha384_hex(&composition.composed);
    let security_code =
        sha384_hex(&[stamp.software_id, stamp.software_pin, &composition.number].concat());
    let with_code = fill_empty(xml, "cbc:UUID", &code)?;
    let with_security = fill_empty(&with_code, "sts:SoftwareSecurityCode", &security_code)?;
    let qr_key = composition.qr_key.as_deref().unwrap_or(&code);
    Ok(Stamped {
        xml: with_security.replace(CODE_PLACEHOLDER, qr_key),
        qr: composition.qr_template.replace(CODE_PLACEHOLDER, qr_key),
        code,
    })
}
