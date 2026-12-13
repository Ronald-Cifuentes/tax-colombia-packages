use serde::Deserialize;

use crate::catalog::{self, Code};
use crate::charges::AllowanceCharge;
use crate::fields::{Identifier, Text};
use crate::parties::{Company, Customer, Establishment};
use crate::payments::{ExchangeRate, PaymentForms};
use crate::references::{AdditionalDocumentReference, OrderReference};
use crate::taxes::TaxTotal;
use crate::ubl::{XmlWriter, single_line};

#[cfg(test)]
mod tests;

pub const CODE_PLACEHOLDER: &str = "-----CUFECUDE-----";
const UBL_VERSION: &str = "UBL 2.1";

#[derive(Debug, Clone, Copy)]
pub struct Issuer<'a> {
    pub company: &'a Company,
    pub software_id: &'a str,
    pub environment: &'a Code,
    pub currency: &'a Code,
    pub catalog_url: &'a str,
}

impl Issuer<'_> {
    #[must_use]
    pub fn qr_code(&self) -> String {
        format!(
            "{}/document/searchqr?documentkey={CODE_PLACEHOLDER}",
            self.catalog_url
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Moment<'a> {
    pub date: &'a str,
    pub time: &'a str,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DocumentHeader {
    pub number: Text,
    pub type_document_id: Identifier,
    pub date: Option<Text>,
    pub time: Option<Text>,
    pub notes: Option<Text>,
    pub type_operation_id: Option<Identifier>,
    pub idcurrency: Option<Identifier>,
    pub calculationrate: Option<Text>,
    pub calculationratedate: Option<Text>,
    pub actividadeconomica: Option<Text>,
    pub establishment_name: Option<Text>,
    pub establishment_address: Option<Text>,
    pub establishment_phone: Option<Text>,
    pub establishment_email: Option<Text>,
    pub establishment_municipality: Option<Identifier>,
    pub order_reference: Option<OrderReference>,
    pub additional_document_reference: Option<AdditionalDocumentReference>,
    #[serde(rename = "customer", alias = "seller")]
    pub counterparty: Customer,
    #[serde(default)]
    pub payment_form: PaymentForms,
    #[serde(default)]
    pub allowance_charges: Vec<AllowanceCharge>,
    #[serde(default)]
    pub tax_totals: Vec<TaxTotal>,
    #[serde(default)]
    pub with_holding_tax_total: Vec<TaxTotal>,
}

impl DocumentHeader {
    #[must_use]
    pub fn moment<'a>(&'a self, today: Moment<'a>) -> Moment<'a> {
        Moment {
            date: self.date.as_ref().map_or(today.date, Text::as_str),
            time: self.time.as_ref().map_or(today.time, Text::as_str),
        }
    }

    #[must_use]
    pub fn operation_code(&self, default_code: &'static str) -> &'static str {
        self.type_operation_id
            .map_or(default_code, |identifier| operation(identifier.0))
    }

    #[must_use]
    pub fn foreign_currency(&self) -> Option<&'static Code> {
        self.idcurrency
            .and_then(|identifier| catalog::type_currencies().get(identifier.0))
    }

    #[must_use]
    pub fn exchange_rate<'a>(&'a self, target_currency: &'a str) -> Option<ExchangeRate<'a>> {
        let (Some(source), Some(rate), Some(date)) = (
            self.foreign_currency(),
            &self.calculationrate,
            &self.calculationratedate,
        ) else {
            return None;
        };
        Some(ExchangeRate {
            source_currency: source.code,
            target_currency,
            rate: rate.as_str(),
            date: date.as_str(),
        })
    }

    #[must_use]
    pub fn establishment(&self) -> Establishment {
        let owned = |value: Option<&Text>| value.map(|text| text.0.clone());
        Establishment {
            name: owned(self.establishment_name.as_ref()),
            address: owned(self.establishment_address.as_ref()),
            phone: owned(self.establishment_phone.as_ref()),
            email: owned(self.establishment_email.as_ref()),
            municipality_id: self
                .establishment_municipality
                .map(|identifier| identifier.0),
            postal_zone_code: None,
        }
    }
}

#[must_use]
pub fn operation(id: u32) -> &'static str {
    catalog::type_operations()
        .get(id)
        .map_or("", |operation| operation.code)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentError {
    UnknownDocumentType(u32),
    UnknownDiscrepancyResponse(u32),
    UnknownEvent(u32),
    UnknownRejection(u32),
    UnknownEntry(&'static str, u32),
    Inconsistent(&'static str),
    Malformed(String),
    Missing(&'static str),
}

impl std::fmt::Display for DocumentError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownDocumentType(id) => write!(
                formatter,
                "The API does not support the type of document '{id}'"
            ),
            Self::UnknownDiscrepancyResponse(code) => write!(
                formatter,
                "No query results for the discrepancy response '{code}'"
            ),
            Self::UnknownEvent(id) => write!(formatter, "No query results for the event '{id}'"),
            Self::UnknownRejection(id) => {
                write!(formatter, "No query results for the rejection type '{id}'")
            }
            Self::UnknownEntry(catalog, id) => {
                write!(formatter, "No query results for the {catalog} '{id}'")
            }
            Self::Inconsistent(part) => write!(formatter, "the {part} of the document disagree"),
            Self::Malformed(reason) => {
                write!(formatter, "the document is not well-formed XML: {reason}")
            }
            Self::Missing(part) => write!(formatter, "the document has no {part}"),
        }
    }
}

impl std::error::Error for DocumentError {}

#[derive(Debug, Clone, Copy)]
pub struct Heading<'a> {
    pub customization: &'a str,
    pub profile: &'a str,
    pub environment: &'a str,
    pub id: &'a str,
    pub algorithm: &'a str,
    pub date: &'a str,
    pub time: &'a str,
}

pub fn write_heading(writer: &mut XmlWriter, heading: &Heading) {
    write_heading_with_operation_scheme(writer, heading, None);
}

pub fn write_heading_with_operation_scheme(
    writer: &mut XmlWriter,
    heading: &Heading,
    operation_scheme: Option<&str>,
) {
    let scheme = operation_scheme.map(|scheme| ("schemeID", scheme));
    writer.leaf("cbc:UBLVersionID", &[], UBL_VERSION);
    writer.leaf(
        "cbc:CustomizationID",
        scheme.as_slice(),
        &single_line(heading.customization),
    );
    writer.leaf("cbc:ProfileID", &[], heading.profile);
    writer.leaf(
        "cbc:ProfileExecutionID",
        &[],
        &single_line(heading.environment),
    );
    writer.leaf("cbc:ID", &[], &single_line(heading.id));
    writer.empty(
        "cbc:UUID",
        &[
            ("schemeID", heading.environment),
            ("schemeName", heading.algorithm),
        ],
    );
    writer.leaf("cbc:IssueDate", &[], &single_line(heading.date));
    writer.leaf("cbc:IssueTime", &[], &colombian_time(heading.time));
}

pub(crate) fn colombian_time(time: &str) -> String {
    format!("{}-05:00", single_line(time))
}
