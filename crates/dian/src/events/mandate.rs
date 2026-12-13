use std::iter;

use serde::Deserialize;

use super::participants::{EventParty, EventPerson, Participant, write_power_of_attorney};
use super::radian::{ReferencedDocument, Validity};
use super::{
    DocumentKey, REFERENCED_ALGORITHM, ReceivedInvoice, invoice_key, write_document_reference,
    write_response,
};
use crate::catalog::{self, Code, EventOperation};
use crate::fields::{Identifier, Text};
use crate::header::DocumentError;
use crate::parties::Party;
use crate::ubl::XmlWriter;

const EVERY_INVOICE_MANDATE: &str = "3";
const EVERY_INVOICE_REFERENCE: &str = "1";
const SALES_INVOICE: u32 = 1;
const ACCEPTANCE_LINE: &str = "1";
const ACCEPTANCE: &str = "ACEPTA";
const ACCEPTANCE_DESCRIPTION: &str = "Aceptación del Mandato por parte del Mandatario";
const GENERAL_SCOPE: &str = "Mandato por documento General";
const LIMITED_SCOPE: &str = "Mandato por documento Limitado";
const LIMITED_TIME: Period = Period {
    code: "1",
    description: "Lapso de vigencia del Mandato-Limitado",
};
const UNLIMITED_TIME: Period = Period {
    code: "2",
    description: "Lapso de vigencia del Mandato-Ilimitado",
};

#[derive(Debug, Clone, Deserialize)]
pub struct Mandate {
    pub mandator_type_id: Identifier,
    pub mandatary: EventParty,
    pub mandatary_type_id: Identifier,
    #[serde(default)]
    pub mandatary_people: Vec<EventPerson>,
    pub start_date: Option<Text>,
    pub end_date: Option<Text>,
    #[serde(default)]
    pub documents: Vec<ReferencedDocument>,
    #[serde(default)]
    pub powers: Vec<MandatePower>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MandatePower {
    pub code: Text,
    #[serde(default)]
    pub documents: Vec<ReferencedDocument>,
}

#[derive(Debug)]
struct Period {
    code: &'static str,
    description: &'static str,
}

#[derive(Debug)]
struct Term {
    operation: &'static str,
    period: Period,
    scope: &'static str,
}

static TERMS: [Term; 4] = [
    Term {
        operation: "431",
        period: LIMITED_TIME,
        scope: GENERAL_SCOPE,
    },
    Term {
        operation: "432",
        period: UNLIMITED_TIME,
        scope: GENERAL_SCOPE,
    },
    Term {
        operation: "433",
        period: LIMITED_TIME,
        scope: LIMITED_SCOPE,
    },
    Term {
        operation: "434",
        period: UNLIMITED_TIME,
        scope: LIMITED_SCOPE,
    },
];

pub(super) struct MandateTerms<'a> {
    mandate: &'a Mandate,
    mandator_kind: &'static Code,
    mandatary: Party,
    mandatary_kind: &'static Code,
    term: &'static Term,
    every_invoice: bool,
}

pub(super) fn terms<'a>(
    mandate: Option<&'a Mandate>,
    operation: &EventOperation,
    list_id: Option<&str>,
) -> Result<MandateTerms<'a>, DocumentError> {
    let mandate = mandate.ok_or(DocumentError::Missing("mandate"))?;
    let mandator_type = mandate.mandator_type_id.0;
    let mandator_kind = catalog::mandator_types()
        .get(mandator_type)
        .ok_or(DocumentError::UnknownEntry("mandator type", mandator_type))?;
    let mandatary_type = mandate.mandatary_type_id.0;
    let mandatary_kind =
        catalog::mandatary_types()
            .get(mandatary_type)
            .ok_or(DocumentError::UnknownEntry(
                "mandatary type",
                mandatary_type,
            ))?;
    let term = TERMS
        .iter()
        .find(|term| term.operation == operation.code)
        .expect("every mandate operation of the catalog has its terms");
    Ok(MandateTerms {
        mandate,
        mandator_kind,
        mandatary: mandate.mandatary.identity.party(),
        mandatary_kind,
        term,
        every_invoice: list_id == Some(EVERY_INVOICE_MANDATE),
    })
}

fn invoice_document<'a>(
    document: &'a ReferencedDocument,
    type_code: Option<&'static str>,
) -> DocumentKey<'a> {
    DocumentKey {
        number: document.number.as_str(),
        uuid: Some((REFERENCED_ALGORITHM, document.uuid.as_str())),
        type_code,
    }
}

impl<'a> MandateTerms<'a> {
    pub(super) fn references(&self, invoice: &'a ReceivedInvoice) -> Vec<DocumentKey<'a>> {
        let sales_invoice = catalog::type_documents()
            .get(SALES_INVOICE)
            .map(|kind| kind.code);
        if self.every_invoice {
            return vec![DocumentKey {
                number: EVERY_INVOICE_REFERENCE,
                uuid: None,
                type_code: sales_invoice,
            }];
        }
        iter::once(invoice_key(invoice))
            .chain(
                self.mandate
                    .documents
                    .iter()
                    .map(|document| invoice_document(document, sales_invoice)),
            )
            .collect()
    }

    pub(super) fn validity(&self) -> Validity<'a> {
        Validity {
            start: self.mandate.start_date.as_ref().map(Text::as_str),
            end: self.mandate.end_date.as_ref().map(Text::as_str),
            code: Some(self.term.period.code),
            description: Some(self.term.period.description),
        }
    }

    pub(super) fn write_mandator(&self, writer: &mut XmlWriter, mandator: &Participant) {
        write_power_of_attorney(writer, mandator, self.mandator_kind, &[]);
    }

    pub(super) fn write_mandatary(&self, writer: &mut XmlWriter) {
        write_power_of_attorney(
            writer,
            &Participant::from(&self.mandatary),
            self.mandatary_kind,
            &self.mandate.mandatary_people,
        );
    }

    pub(super) fn write_powers(&self, writer: &mut XmlWriter, references: &[DocumentKey]) {
        for power in &self.mandate.powers {
            let keys: Vec<DocumentKey> = if power.documents.is_empty() {
                references
                    .iter()
                    .map(|key| DocumentKey {
                        type_code: None,
                        ..*key
                    })
                    .collect()
            } else {
                power
                    .documents
                    .iter()
                    .map(|document| invoice_document(document, None))
                    .collect()
            };
            writer.element("cac:DocumentResponse", &[], |document| {
                write_response(document, power.code.as_str(), &[], self.term.scope, None);
                for key in &keys {
                    write_document_reference(document, key, |_| {});
                }
                document.element("cac:LineResponse", &[], |line| {
                    line.element("cac:LineReference", &[], |reference| {
                        reference.leaf("cbc:LineID", &[], ACCEPTANCE_LINE);
                    });
                    write_response(line, ACCEPTANCE, &[], ACCEPTANCE_DESCRIPTION, None);
                });
            });
        }
    }
}
