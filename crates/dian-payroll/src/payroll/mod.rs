use std::borrow::Cow;

use dian::catalog::Code;
use dian::fields::{Flag, Text};
use dian::parties::Party;
use dian::ubl::{Amount, XmlWriter, single_line};
use dian::unique_code::Stamped;
use serde::Deserialize;

use crate::catalog;
use crate::deductions::{Deductions, write_deductions};
use crate::document::{INDIVIDUAL, Kind, text, write_document, write_fields};
use crate::earnings::{Earnings, write_earnings};
use crate::employer::{Issuer, write_employer, write_generation_place, write_provider};
use crate::payment::{Payment, PaymentDate, write_payment};
use crate::period::{Period, write_period};
use crate::totals::{Totals, TotalsError, settle, write_totals};
use crate::unique_code::{Composition, qr, software_security_code};
use crate::worker::{Worker, write_worker};

const CUNE_ALGORITHM: &str = "CUNE-SHA384";
const COLOMBIA_OFFSET: &str = "-05:00";
const EXCHANGE_RATE: &str = "1";
const DELETED: Figures<'static> = Figures {
    earned: "0.00",
    deducted: "0.00",
    paid: "0.00",
    employee: Cow::Borrowed("0"),
};

#[derive(Debug, Clone, Deserialize)]
pub struct Issuance {
    pub period: Period,
    pub worker_code: Option<Text>,
    pub prefix: Option<Text>,
    pub consecutive: Text,
    #[serde(
        rename = "payroll_period_id",
        deserialize_with = "catalog::payroll_period"
    )]
    pub payroll_period: &'static Code,
    pub notes: Option<Text>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Novelty {
    pub novelty: Flag,
    pub uuidnov: Option<Text>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Settlement {
    pub worker: Worker,
    pub payment: Payment,
    pub payment_dates: Vec<PaymentDate>,
    #[serde(rename = "accrued")]
    pub earnings: Earnings,
    pub deductions: Deductions,
    pub rounding: Option<Amount>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PayrollRequest {
    #[serde(flatten)]
    pub issuance: Issuance,
    pub novelty: Option<Novelty>,
    #[serde(flatten)]
    pub settlement: Settlement,
}

struct Figures<'a> {
    earned: &'a str,
    deducted: &'a str,
    paid: &'a str,
    employee: Cow<'a, str>,
}

pub(crate) struct Settled<'a> {
    settlement: &'a Settlement,
    totals: Totals,
}

impl<'a> Settled<'a> {
    pub(crate) fn new(settlement: &'a Settlement) -> Result<Self, TotalsError> {
        Ok(Self {
            settlement,
            totals: settle(&settlement.earnings, &settlement.deductions)?,
        })
    }

    fn figures(&self) -> Figures<'_> {
        Figures {
            earned: &self.totals.earned,
            deducted: &self.totals.deducted,
            paid: &self.totals.paid,
            employee: text(&self.settlement.worker.identification_number),
        }
    }

    fn write(&self, writer: &mut XmlWriter, worker_code: Option<&Text>) {
        let settlement = self.settlement;
        write_worker(writer, &settlement.worker, worker_code);
        write_payment(writer, &settlement.payment, &settlement.payment_dates);
        write_earnings(writer, &settlement.earnings);
        write_deductions(writer, &settlement.deductions);
        write_totals(writer, settlement.rounding, &self.totals);
    }
}

pub(crate) struct Header<'a> {
    kind: Kind,
    issuance: &'a Issuance,
    issuer: &'a Issuer<'a>,
    settled: Option<&'a Settled<'a>>,
    party: Party,
    number: String,
    time: String,
    cune: String,
    qr: String,
}

impl<'a> Header<'a> {
    pub(crate) fn new(
        kind: Kind,
        issuance: &'a Issuance,
        issuer: &'a Issuer<'a>,
        time: &str,
        settled: Option<&'a Settled<'a>>,
    ) -> Self {
        let party = issuer.company.party();
        let number = [
            issuance.prefix.as_ref().map(text).unwrap_or_default(),
            text(&issuance.consecutive),
        ]
        .concat();
        let time = format!("{}{COLOMBIA_OFFSET}", single_line(time));
        let figures = settled.map_or(DELETED, Settled::figures);
        let cune = Composition {
            number: &number,
            date: &text(&issuance.period.issue_date),
            time: &time,
            earned: figures.earned,
            deducted: figures.deducted,
            paid: figures.paid,
            employer: &single_line(&party.identification_number),
            employee: &figures.employee,
            xml_type: kind.xml_type,
            pin: issuer.software_pin,
            environment: issuer.environment.code,
        }
        .cune();
        let qr = qr(issuer.catalog_url, &cune);
        Self {
            kind,
            issuance,
            issuer,
            settled,
            party,
            number,
            time,
            cune,
            qr,
        }
    }

    pub(crate) fn write(&self, writer: &mut XmlWriter) {
        let issuance = self.issuance;
        let detailed = self.settled.is_some();
        write_fields(
            writer,
            "NumeroSecuenciaXML",
            &[
                (
                    "CodigoTrabajador",
                    self.settled.and(issuance.worker_code.as_ref()).map(text),
                ),
                ("Prefijo", issuance.prefix.as_ref().map(text)),
                ("Consecutivo", Some(text(&issuance.consecutive))),
                ("Numero", Some(self.number.as_str().into())),
            ],
        );
        write_generation_place(writer, &self.party);
        let security_code = software_security_code(
            self.issuer.software_id,
            self.issuer.software_pin,
            &self.number,
        );
        write_provider(writer, &self.party, self.issuer.software_id, &security_code);
        writer.leaf("CodigoQR", &[], &self.qr);
        write_fields(
            writer,
            "InformacionGeneral",
            &[
                ("Version", Some(self.kind.version.into())),
                ("Ambiente", Some(self.issuer.environment.code.into())),
                ("TipoXML", Some(self.kind.xml_type.into())),
                ("CUNE", Some(self.cune.as_str().into())),
                ("EncripCUNE", Some(CUNE_ALGORITHM.into())),
                ("FechaGen", Some(text(&issuance.period.issue_date))),
                ("HoraGen", Some(self.time.as_str().into())),
                (
                    "PeriodoNomina",
                    detailed.then_some(issuance.payroll_period.code.into()),
                ),
                (
                    "TipoMoneda",
                    detailed.then_some(self.issuer.currency.code.into()),
                ),
                ("TRM", detailed.then_some(EXCHANGE_RATE.into())),
            ],
        );
        if let Some(notes) = &issuance.notes {
            writer.leaf("Notas", &[], &text(notes));
        }
        write_employer(writer, &self.party);
        if let Some(settled) = self.settled {
            settled.write(writer, issuance.worker_code.as_ref());
        }
    }

    pub(crate) fn stamped(self, xml: String) -> Stamped {
        Stamped {
            xml,
            code: self.cune,
            qr: self.qr,
        }
    }
}

pub fn render_payroll(
    request: &PayrollRequest,
    issuer: &Issuer,
    time: &str,
) -> Result<Stamped, TotalsError> {
    let settled = Settled::new(&request.settlement)?;
    let header = Header::new(INDIVIDUAL, &request.issuance, issuer, time, Some(&settled));
    let xml = write_document(INDIVIDUAL, |root| {
        if let Some(novelty) = &request.novelty {
            let novelty_cune = novelty.uuidnov.as_ref().map(text).unwrap_or_default();
            root.leaf(
                "Novedad",
                &[("CUNENov", &novelty_cune)],
                novelty.novelty.literal(),
            );
        }
        write_period(root, &request.issuance.period);
        header.write(root);
    });
    Ok(header.stamped(xml))
}
