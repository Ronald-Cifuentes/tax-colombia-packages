use serde::Deserialize;

use crate::catalog::{self, Catalog, Code, DocumentType};
use crate::charges::{ChargeContext, write_allowance_charges};
use crate::extensions::{DianExtensions, Resolution, Supplement, write_extensions};
use crate::fields::{Flag, Identifier, Text};
use crate::header::{
    DocumentError, DocumentHeader, Heading, Issuer, Moment, operation, write_heading,
};
use crate::health::{HealthCollection, HealthFields};
use crate::lines::{InvoiceLine, NoteLineContext, write_note_lines};
use crate::parties::{
    Counterparty, DocumentParties, Party, check_digit, document_types, write_document_parties,
};
use crate::payments::{write_payment_exchange_rate, write_payment_means};
use crate::references::{
    BillingReference, Discrepancy, InvoicePeriod, write_additional_document_reference,
    write_billing_reference, write_discrepancy_response, write_invoice_period,
    write_order_reference,
};
use crate::taxes::{write_tax_totals, write_withholding_tax_totals};
use crate::totals::{LegalMonetaryTotals, write_monetary_total};
use crate::ubl::{Attribute, XmlWriter, single_line, ubl_root};

const CREDIT_PROFILE: &str = "DIAN 2.1: Nota Crédito de Factura Electrónica de Venta";
const DEBIT_PROFILE: &str = "DIAN 2.1: Nota Débito de Factura Electrónica de Venta";
const EQUIVALENT_CREDIT_PROFILE: &str = "DIAN 2.1: Nota de ajuste crédito al documento equivalente";
const EQUIVALENT_DEBIT_PROFILE: &str = "DIAN 2.1: Nota de ajuste débito al documento equivalente";
const GAMES_CODE: &str = "32";
const GAMES_DAILY_REPORT: &str = "321";
const SUPPORT_ADJUSTMENT_PROFILE: &str = "DIAN 2.1: Nota de ajuste al documento soporte en adquisiciones efectuadas a sujetos no obligados a expedir factura o documento equivalente";
const INVOICE_ALGORITHM: &str = "CUFE-SHA384";
const EQUIVALENT_ALGORITHM: &str = "CUDE-SHA384";
const SUPPORT_ALGORITHM: &str = "CUDS-SHA384";
const POINT_OF_SALE_CODE: &str = "20";
const CREDIT_OPERATION: u32 = 12;
const DEBIT_OPERATION: u32 = 6;
const STANDARD_OPERATION: u32 = 10;
const CREDIT_ROOT: [Attribute; 10] = ubl_root!("CreditNote", "     ");
const DEBIT_ROOT: [Attribute; 10] = ubl_root!("DebitNote", "    ");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteKind {
    Credit,
    Debit,
}

impl NoteKind {
    fn accepts(self, code: &str) -> bool {
        match self {
            Self::Credit => ["91", "94", "95"].contains(&code),
            Self::Debit => ["92", "93"].contains(&code),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Adjustment {
    pub billing_reference: Option<BillingReference>,
    pub discrepancyresponsecode: Option<Identifier>,
    pub invoice_period: Option<InvoicePeriod>,
    #[serde(default)]
    pub is_eqdoc: Flag,
    #[serde(default, rename = "is_RNDC")]
    pub is_rndc: Flag,
    pub health_fields: Option<HealthFields>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreditNoteRequest {
    #[serde(flatten)]
    pub header: DocumentHeader,
    #[serde(flatten)]
    pub adjustment: Adjustment,
    pub legal_monetary_totals: LegalMonetaryTotals,
    pub credit_note_lines: Vec<InvoiceLine>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DebitNoteRequest {
    #[serde(flatten)]
    pub header: DocumentHeader,
    #[serde(flatten)]
    pub adjustment: Adjustment,
    pub requested_monetary_totals: LegalMonetaryTotals,
    pub debit_note_lines: Vec<InvoiceLine>,
}

#[derive(Debug, Clone, Copy)]
struct Note<'a> {
    kind: NoteKind,
    header: &'a DocumentHeader,
    adjustment: &'a Adjustment,
    totals: &'a LegalMonetaryTotals,
    lines: &'a [InvoiceLine],
}

impl Note<'_> {
    fn reasons(&self, family: Family) -> &'static Catalog<Code> {
        match (self.kind, family) {
            (NoteKind::Credit, Family::Support) => catalog::credit_note_discrepancy_responses_sd(),
            (NoteKind::Credit, Family::Equivalent) => {
                catalog::equivalent_credit_note_discrepancy_responses()
            }
            (NoteKind::Credit, Family::Sale) => catalog::credit_note_discrepancy_responses(),
            (NoteKind::Debit, _) => catalog::debit_note_discrepancy_responses(),
        }
    }

    fn referenced_type(&self) -> Option<&'static DocumentType> {
        let reference = self.adjustment.billing_reference.as_ref()?;
        reference
            .type_document_id
            .and_then(|identifier| catalog::type_documents().get(identifier.0))
    }

    fn transport(&self) -> bool {
        self.adjustment.is_rndc.0 || self.lines.iter().any(|line| line.is_rndc.0)
    }
}

pub fn render_credit_note(
    request: &CreditNoteRequest,
    issuer: &Issuer,
    resolution: &Resolution,
    today: Moment,
) -> Result<String, DocumentError> {
    let note = Note {
        kind: NoteKind::Credit,
        header: &request.header,
        adjustment: &request.adjustment,
        totals: &request.legal_monetary_totals,
        lines: &request.credit_note_lines,
    };
    render_note(note, issuer, resolution, today)
}

pub fn render_debit_note(
    request: &DebitNoteRequest,
    issuer: &Issuer,
    resolution: &Resolution,
    today: Moment,
) -> Result<String, DocumentError> {
    let note = Note {
        kind: NoteKind::Debit,
        header: &request.header,
        adjustment: &request.adjustment,
        totals: &request.requested_monetary_totals,
        lines: &request.debit_note_lines,
    };
    render_note(note, issuer, resolution, today)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Family {
    Sale,
    Support,
    Equivalent,
}

fn render_note(
    note: Note,
    issuer: &Issuer,
    resolution: &Resolution,
    today: Moment,
) -> Result<String, DocumentError> {
    let header = note.header;
    let document_type = catalog::type_documents()
        .get(header.type_document_id.0)
        .filter(|kind| note.kind.accepts(kind.code))
        .ok_or(DocumentError::UnknownDocumentType(
            header.type_document_id.0,
        ))?;
    let family = match document_type.id {
        document_types::SUPPORT_DOCUMENT_ADJUSTMENT => Family::Support,
        document_types::EQUIVALENT_CREDIT_NOTE | document_types::EQUIVALENT_DEBIT_NOTE => {
            Family::Equivalent
        }
        _ => Family::Sale,
    };
    let discrepancy = note
        .adjustment
        .discrepancyresponsecode
        .map(|code| {
            Discrepancy::resolve(
                code,
                note.reasons(family),
                note.adjustment.billing_reference.as_ref(),
            )
        })
        .transpose()?;
    let mut counterparty = header.counterparty.party();
    if family != Family::Support {
        counterparty.dv =
            check_digit(&counterparty.identification_number).map(|digit| digit.to_string());
    }
    let health = note
        .adjustment
        .health_fields
        .as_ref()
        .map(HealthFields::collection)
        .transpose()?
        .flatten();
    let currency = issuer.currency.code;
    let draft = NoteDraft {
        note,
        health,
        issuer,
        resolution,
        moment: header.moment(today),
        document_type,
        family,
        discrepancy,
        company: issuer.company.party(),
        counterparty,
        document_currency: header.foreign_currency().map_or(currency, |code| code.code),
    };
    let (root, attributes) = match note.kind {
        NoteKind::Credit => ("CreditNote", CREDIT_ROOT),
        NoteKind::Debit => ("DebitNote", DEBIT_ROOT),
    };
    Ok(XmlWriter::document(root, &attributes, |document| {
        draft.write(document);
    }))
}

struct NoteDraft<'a> {
    note: Note<'a>,
    health: Option<HealthCollection<'a>>,
    issuer: &'a Issuer<'a>,
    resolution: &'a Resolution,
    moment: Moment<'a>,
    document_type: &'static DocumentType,
    family: Family,
    discrepancy: Option<Discrepancy<'a>>,
    company: Party,
    counterparty: Party,
    document_currency: &'a str,
}

impl NoteDraft<'_> {
    fn write(&self, document: &mut XmlWriter) {
        self.write_preamble(document);
        self.write_references(document);
        let header = self.note.header;
        write_document_parties(
            document,
            &DocumentParties {
                company: &self.company,
                establishment: &header.establishment(),
                counterparty: &self.counterparty,
                role: if self.family == Family::Support {
                    Counterparty::Seller
                } else {
                    Counterparty::Customer
                },
                document_type: self.document_type.id,
                prefix: self.resolution.prefix.as_deref().unwrap_or_default(),
                economic_activity: header.actividadeconomica.as_ref().map(Text::as_str),
                stratum: None,
                use_type: None,
                customer_account: None,
            },
        );
        self.write_settlement(document);
        let currency = self.issuer.currency.code;
        write_tax_totals(document, currency, &header.tax_totals);
        write_withholding_tax_totals(
            document,
            self.document_currency,
            &header.with_holding_tax_total,
        );
        let totals_node = match self.note.kind {
            NoteKind::Credit => "LegalMonetaryTotal",
            NoteKind::Debit => "RequestedMonetaryTotal",
        };
        write_monetary_total(document, totals_node, currency, self.note.totals);
        let lines = NoteLineContext {
            currency,
            document_currency: self.document_currency,
            transport: self.note.transport(),
            equivalent_document: self.note.adjustment.is_eqdoc.0,
        };
        write_note_lines(document, lines, self.note.kind, self.note.lines);
    }

    fn write_preamble(&self, document: &mut XmlWriter) {
        let header = self.note.header;
        write_extensions(
            document,
            &DianExtensions {
                resolution: Some(self.resolution),
                provider: &self.company,
                software_id: self.issuer.software_id,
                qr_code: &self.issuer.qr_code(),
                supplement: self.health.map(Supplement::Health),
            },
        );
        let referenced = self.note.referenced_type().map(|kind| {
            if kind.code == GAMES_CODE {
                GAMES_DAILY_REPORT
            } else {
                kind.code
            }
        });
        let (default_operation, profile) = match (self.note.kind, self.family) {
            (NoteKind::Credit, Family::Support) => {
                (operation(STANDARD_OPERATION), SUPPORT_ADJUSTMENT_PROFILE)
            }
            (NoteKind::Credit, Family::Equivalent) => (
                referenced.unwrap_or(operation(CREDIT_OPERATION)),
                EQUIVALENT_CREDIT_PROFILE,
            ),
            (NoteKind::Credit, Family::Sale) => (operation(CREDIT_OPERATION), CREDIT_PROFILE),
            (NoteKind::Debit, Family::Equivalent) => (
                referenced.unwrap_or(operation(DEBIT_OPERATION)),
                EQUIVALENT_DEBIT_PROFILE,
            ),
            (NoteKind::Debit, _) => (operation(DEBIT_OPERATION), DEBIT_PROFILE),
        };
        write_heading(
            document,
            &Heading {
                customization: header.operation_code(default_operation),
                profile,
                environment: self.issuer.environment.code,
                id: &self.resolution.consecutive(header.number.as_str()),
                algorithm: self.document_type.algorithm,
                date: self.moment.date,
                time: self.moment.time,
            },
        );
        if self.note.kind == NoteKind::Credit {
            document.leaf(
                "cbc:CreditNoteTypeCode",
                &[],
                &single_line(self.document_type.code),
            );
        }
        if let Some(notes) = &header.notes {
            document.leaf("cbc:Note", &[], &single_line(notes.as_str()));
        }
        document.leaf(
            "cbc:DocumentCurrencyCode",
            &[],
            &single_line(self.document_currency),
        );
        document.leaf(
            "cbc:LineCountNumeric",
            &[],
            &self.note.lines.len().to_string(),
        );
    }

    fn write_references(&self, document: &mut XmlWriter) {
        let header = self.note.header;
        let adjustment = self.note.adjustment;
        let support = self.family == Family::Support;
        let period = adjustment
            .health_fields
            .as_ref()
            .map(HealthFields::period)
            .or_else(|| adjustment.invoice_period.clone());
        if !support && let Some(period) = &period {
            write_invoice_period(document, period);
        }
        if self.note.kind == NoteKind::Credit {
            self.write_discrepancy(document);
        }
        if !support {
            if let Some(order) = &header.order_reference {
                write_order_reference(document, order);
            }
            if let Some(additional) = &header.additional_document_reference {
                write_additional_document_reference(document, additional);
            }
        }
        if self.note.kind == NoteKind::Debit {
            self.write_discrepancy(document);
        }
        let billing = if support {
            Some(adjustment.billing_reference.clone().unwrap_or_default())
        } else {
            adjustment.billing_reference.clone()
        };
        if let Some(reference) = &billing {
            let equivalent = self.family == Family::Equivalent;
            let algorithm = match self.family {
                Family::Support => SUPPORT_ALGORITHM,
                _ if equivalent || adjustment.is_eqdoc.0 => EQUIVALENT_ALGORITHM,
                _ => INVOICE_ALGORITHM,
            };
            let referenced_type = equivalent.then(|| {
                self.note
                    .referenced_type()
                    .map_or(POINT_OF_SALE_CODE, |kind| kind.code)
            });
            write_billing_reference(document, reference, algorithm, referenced_type);
        }
    }

    fn write_discrepancy(&self, document: &mut XmlWriter) {
        if let Some(discrepancy) = &self.discrepancy {
            write_discrepancy_response(document, discrepancy);
        }
    }

    fn write_settlement(&self, document: &mut XmlWriter) {
        let header = self.note.header;
        let currency = self.issuer.currency.code;
        let charges = ChargeContext {
            currency,
            equivalent_document: self.note.adjustment.is_eqdoc.0,
            numbered_scheme: false,
        };
        if self.note.kind == NoteKind::Debit {
            write_allowance_charges(document, charges, &header.allowance_charges);
        }
        write_payment_means(
            document,
            &header.payment_form.or_default(),
            self.moment.date,
        );
        if let Some(exchange) = header.exchange_rate(currency) {
            write_payment_exchange_rate(document, &exchange);
        }
        if self.note.kind == NoteKind::Credit {
            write_allowance_charges(document, charges, &header.allowance_charges);
        }
    }
}
