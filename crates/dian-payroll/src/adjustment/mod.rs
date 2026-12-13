use dian::fields::{Identifier, Text};
use dian::ubl::Amount;
use dian::unique_code::Stamped;
use serde::Deserialize;

use crate::deductions::Deductions;
use crate::document::{ADJUSTMENT, text, write_document, write_fields};
use crate::earnings::Earnings;
use crate::employer::Issuer;
use crate::payment::{Payment, PaymentDate};
use crate::payroll::{Header, Issuance, Settled, Settlement};
use crate::period::write_period;
use crate::totals::TotalsError;
use crate::worker::Worker;

const REPLACE: u32 = 1;
const DELETE: u32 = 2;

#[derive(Debug, Clone, Deserialize)]
pub struct Predecessor {
    pub predecessor_number: Text,
    pub predecessor_cune: Text,
    pub predecessor_issue_date: Text,
}

#[derive(Debug, Clone)]
pub enum Note {
    Replace(Box<Settlement>),
    Delete,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "AdjustmentFields")]
pub struct AdjustmentRequest {
    pub predecessor: Predecessor,
    pub issuance: Issuance,
    pub note: Note,
}

#[derive(Deserialize)]
struct AdjustmentFields {
    type_note: Identifier,
    predecessor: Predecessor,
    #[serde(flatten)]
    issuance: Issuance,
    worker: Option<Worker>,
    payment: Option<Payment>,
    payment_dates: Option<Vec<PaymentDate>>,
    accrued: Option<Earnings>,
    deductions: Option<Deductions>,
    rounding: Option<Amount>,
}

impl TryFrom<AdjustmentFields> for AdjustmentRequest {
    type Error = String;

    fn try_from(fields: AdjustmentFields) -> Result<Self, String> {
        let note = match fields.type_note.0 {
            REPLACE => Note::Replace(Box::new(Settlement {
                worker: required(fields.worker, "worker")?,
                payment: required(fields.payment, "payment")?,
                payment_dates: required(fields.payment_dates, "payment_dates")?,
                earnings: required(fields.accrued, "accrued")?,
                deductions: required(fields.deductions, "deductions")?,
                rounding: fields.rounding,
            })),
            DELETE => Note::Delete,
            other => {
                return Err(format!(
                    "'{other}' is not a type of payroll adjustment note"
                ));
            }
        };
        Ok(Self {
            predecessor: fields.predecessor,
            issuance: fields.issuance,
            note,
        })
    }
}

fn required<T>(group: Option<T>, name: &str) -> Result<T, String> {
    group.ok_or_else(|| format!("a Reemplazar adjustment note requires {name}"))
}

impl Note {
    const fn layout(&self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Replace(_) => ("1", "Reemplazar", "ReemplazandoPredecesor"),
            Self::Delete => ("2", "Eliminar", "EliminandoPredecesor"),
        }
    }
}

pub fn render_adjustment(
    request: &AdjustmentRequest,
    issuer: &Issuer,
    time: &str,
) -> Result<Stamped, TotalsError> {
    let settled = match &request.note {
        Note::Replace(settlement) => Some(Settled::new(settlement)?),
        Note::Delete => None,
    };
    let header = Header::new(
        ADJUSTMENT,
        &request.issuance,
        issuer,
        time,
        settled.as_ref(),
    );
    let (note_type, group, predecessor) = request.note.layout();
    let xml = write_document(ADJUSTMENT, |root| {
        root.leaf("TipoNota", &[], note_type);
        root.element(group, &[], |element| {
            write_fields(
                element,
                predecessor,
                &[
                    (
                        "NumeroPred",
                        Some(text(&request.predecessor.predecessor_number)),
                    ),
                    (
                        "CUNEPred",
                        Some(text(&request.predecessor.predecessor_cune)),
                    ),
                    (
                        "FechaGenPred",
                        Some(text(&request.predecessor.predecessor_issue_date)),
                    ),
                ],
            );
            if settled.is_some() {
                write_period(element, &request.issuance.period);
            }
            header.write(element);
        });
    });
    Ok(header.stamped(xml))
}
