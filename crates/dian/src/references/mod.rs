use serde::Deserialize;

use crate::catalog::{self, Catalog, Code};
use crate::fields::{Identifier, Text};
use crate::header::DocumentError;
use crate::ubl::{XmlWriter, single_line};

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct OrderReference {
    pub id_order: Option<Text>,
    pub issue_date_order: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct AdditionalDocumentReference {
    pub id: Option<Text>,
    pub date: Option<Text>,
    pub type_document_id: Option<Identifier>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ContingencyReference {
    #[serde(rename = "AdditionalDocumentReferenceID")]
    pub id: Option<Text>,
    #[serde(rename = "AdditionalDocumentReferenceDate")]
    pub date: Option<Text>,
    #[serde(rename = "AdditionalDocumentReferenceTypeDocument")]
    pub document_type: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct BillingReference {
    pub number: Text,
    pub uuid: Text,
    pub issue_date: Text,
    pub type_document_id: Option<Identifier>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct InvoicePeriod {
    pub start_date: Option<Text>,
    pub end_date: Option<Text>,
}

#[derive(Debug, Clone, Copy)]
pub struct Discrepancy<'a> {
    code: u32,
    description: &'static str,
    reference: Option<&'a BillingReference>,
}

impl<'a> Discrepancy<'a> {
    pub fn resolve(
        code: Identifier,
        reasons: &'static Catalog<Code>,
        reference: Option<&'a BillingReference>,
    ) -> Result<Self, DocumentError> {
        let reason = reasons
            .get(code.0)
            .ok_or(DocumentError::UnknownDiscrepancyResponse(code.0))?;
        Ok(Self {
            code: code.0,
            description: reason.name,
            reference,
        })
    }
}

fn text(value: Option<&Text>) -> &str {
    value.map_or("", Text::as_str)
}

pub fn write_order_reference(writer: &mut XmlWriter, reference: &OrderReference) {
    writer.element("cac:OrderReference", &[], |element| {
        element.leaf(
            "cbc:ID",
            &[],
            &single_line(text(reference.id_order.as_ref())),
        );
        element.leaf(
            "cbc:IssueDate",
            &[],
            &single_line(text(reference.issue_date_order.as_ref())),
        );
    });
}

pub fn write_additional_document_reference(
    writer: &mut XmlWriter,
    reference: &AdditionalDocumentReference,
) {
    writer.element("cac:AdditionalDocumentReference", &[], |element| {
        if let Some(id) = &reference.id {
            element.leaf("cbc:ID", &[], &single_line(id.as_str()));
        }
        if let Some(date) = &reference.date {
            element.leaf("cbc:IssueDate", &[], &single_line(date.as_str()));
        }
        let kind = reference
            .type_document_id
            .and_then(|identifier| catalog::type_documents().get(identifier.0));
        if let Some(kind) = kind {
            element.leaf("cbc:DocumentTypeCode", &[], &single_line(kind.code));
        }
    });
}

pub fn write_contingency_reference(writer: &mut XmlWriter, reference: &ContingencyReference) {
    writer.element("cac:AdditionalDocumentReference", &[], |element| {
        element.leaf("cbc:ID", &[], &single_line(text(reference.id.as_ref())));
        element.leaf(
            "cbc:IssueDate",
            &[],
            &single_line(text(reference.date.as_ref())),
        );
        element.leaf(
            "cbc:DocumentTypeCode",
            &[],
            &single_line(text(reference.document_type.as_ref())),
        );
    });
}

pub fn write_billing_reference(
    writer: &mut XmlWriter,
    reference: &BillingReference,
    algorithm: &str,
    document_type_code: Option<&str>,
) {
    writer.element("cac:BillingReference", &[], |billing| {
        billing.element("cac:InvoiceDocumentReference", &[], |document| {
            document.leaf("cbc:ID", &[], &single_line(reference.number.as_str()));
            document.leaf(
                "cbc:UUID",
                &[("schemeName", algorithm)],
                &single_line(reference.uuid.as_str()),
            );
            document.leaf(
                "cbc:IssueDate",
                &[],
                &single_line(reference.issue_date.as_str()),
            );
            if let Some(code) = document_type_code {
                document.leaf("cbc:DocumentTypeCode", &[], &single_line(code));
            }
        });
    });
}

pub fn write_discrepancy_response(writer: &mut XmlWriter, discrepancy: &Discrepancy) {
    writer.element("cac:DiscrepancyResponse", &[], |response| {
        if let Some(reference) = discrepancy.reference {
            response.leaf(
                "cbc:ReferenceID",
                &[],
                &single_line(reference.number.as_str()),
            );
        }
        response.leaf("cbc:ResponseCode", &[], &discrepancy.code.to_string());
        response.leaf("cbc:Description", &[], discrepancy.description);
    });
}

pub fn write_invoice_period(writer: &mut XmlWriter, period: &InvoicePeriod) {
    writer.element("cac:InvoicePeriod", &[], |element| {
        element.leaf(
            "cbc:StartDate",
            &[],
            &single_line(text(period.start_date.as_ref())),
        );
        element.leaf(
            "cbc:EndDate",
            &[],
            &single_line(text(period.end_date.as_ref())),
        );
    });
}
