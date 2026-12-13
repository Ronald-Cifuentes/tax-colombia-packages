use serde::{Deserialize, Deserializer};

use crate::catalog::{self, Code};
use crate::fields::{Identifier, Text};
use crate::ubl::{Amount, XmlWriter, single_line};

const CASH: u32 = 1;
const CASH_PAYMENT_METHOD: u32 = 10;
const DAYS_UNIT: &str = "DAY";

#[derive(Debug, Clone, Deserialize)]
pub struct PaymentForm {
    pub payment_form_id: Identifier,
    pub payment_method_id: Identifier,
    pub payment_due_date: Option<Text>,
    pub duration_measure: Option<Text>,
}

impl Default for PaymentForm {
    fn default() -> Self {
        Self {
            payment_form_id: Identifier(CASH),
            payment_method_id: Identifier(CASH_PAYMENT_METHOD),
            payment_due_date: None,
            duration_measure: None,
        }
    }
}

impl PaymentForm {
    fn form(&self) -> Option<&'static Code> {
        catalog::payment_forms().get(self.payment_form_id.0)
    }

    fn method(&self) -> Option<&'static Code> {
        catalog::payment_methods().get(self.payment_method_id.0)
    }
}

#[derive(Debug, Clone, Default)]
pub struct PaymentForms(pub Vec<PaymentForm>);

impl<'de> Deserialize<'de> for PaymentForms {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum OneOrMany {
            One(PaymentForm),
            Many(Vec<PaymentForm>),
        }
        Ok(Self(match OneOrMany::deserialize(deserializer)? {
            OneOrMany::One(form) => vec![form],
            OneOrMany::Many(forms) => forms,
        }))
    }
}

impl PaymentForms {
    #[must_use]
    pub fn or_default(&self) -> Vec<PaymentForm> {
        if self.0.is_empty() {
            vec![PaymentForm::default()]
        } else {
            self.0.clone()
        }
    }
}

pub fn write_payment_means(writer: &mut XmlWriter, forms: &[PaymentForm], issue_date: &str) {
    for (index, form) in forms.iter().enumerate() {
        writer.element("cac:PaymentMeans", &[], |means| {
            means.leaf(
                "cbc:ID",
                &[],
                &single_line(form.form().map_or("", |code| code.code)),
            );
            means.leaf(
                "cbc:PaymentMeansCode",
                &[],
                &single_line(form.method().map_or("", |code| code.code)),
            );
            let due = form
                .payment_due_date
                .as_ref()
                .map_or(issue_date, Text::as_str);
            means.leaf("cbc:PaymentDueDate", &[], &single_line(due));
            means.leaf("cbc:PaymentID", &[], &index.to_string());
        });
    }
}

pub fn write_payment_terms(writer: &mut XmlWriter, forms: &[PaymentForm]) {
    let Some(first) = forms.first() else { return };
    writer.element("cac:PaymentTerms", &[], |terms| {
        terms.leaf(
            "cbc:ReferenceEventCode",
            &[],
            &single_line(first.form().map_or("", |code| code.code)),
        );
        terms.element("cac:SettlementPeriod", &[], |period| {
            let duration = first.duration_measure.as_ref().map_or("0", Text::as_str);
            period.leaf(
                "cbc:DurationMeasure",
                &[("unitCode", DAYS_UNIT)],
                &single_line(duration),
            );
        });
    });
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PrepaidPayment {
    pub idpayment: Option<Text>,
    pub prepaid_payment_type_id: Option<Identifier>,
    pub paidamount: Option<Amount>,
    pub receiveddate: Option<Text>,
    pub paiddate: Option<Text>,
    pub instructionid: Option<Text>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrepaidIdentity {
    Plain,
    SchemeIsIdentifier,
    SchemeIsPaymentType,
}

pub fn write_prepaid_payment(
    writer: &mut XmlWriter,
    currency: &str,
    payment: &PrepaidPayment,
    identity: PrepaidIdentity,
) {
    let identifier = single_line(payment.idpayment.as_ref().map_or("", Text::as_str)).into_owned();
    writer.element("cac:PrepaidPayment", &[], |element| {
        let scheme = match identity {
            PrepaidIdentity::Plain => None,
            PrepaidIdentity::SchemeIsIdentifier => Some(identifier.clone()),
            PrepaidIdentity::SchemeIsPaymentType => Some(
                payment
                    .prepaid_payment_type_id
                    .and_then(|kind| catalog::prepaid_payment_types().get(kind.0))
                    .map_or_else(String::new, |kind| kind.code.to_owned()),
            ),
        };
        match &scheme {
            Some(scheme) => element.leaf("cbc:ID", &[("schemeID", scheme)], &identifier),
            None => element.leaf("cbc:ID", &[], &identifier),
        }
        element.leaf(
            "cbc:PaidAmount",
            &[("currencyID", currency)],
            &payment.paidamount.unwrap_or_default().fixed(2),
        );
        element.leaf(
            "cbc:ReceivedDate",
            &[],
            &single_line(payment.receiveddate.as_ref().map_or("", Text::as_str)),
        );
        element.leaf(
            "cbc:PaidDate",
            &[],
            &single_line(payment.paiddate.as_ref().map_or("", Text::as_str)),
        );
        if let Some(instruction) = &payment.instructionid {
            element.leaf("cbc:InstructionID", &[], &single_line(instruction.as_str()));
        }
    });
}

#[derive(Debug, Clone, Copy)]
pub struct ExchangeRate<'a> {
    pub source_currency: &'a str,
    pub target_currency: &'a str,
    pub rate: &'a str,
    pub date: &'a str,
}

pub fn write_payment_exchange_rate(writer: &mut XmlWriter, rate: &ExchangeRate) {
    writer.element("cac:PaymentExchangeRate", &[], |element| {
        element.leaf(
            "cbc:SourceCurrencyCode",
            &[],
            &single_line(rate.source_currency),
        );
        element.leaf("cbc:SourceCurrencyBaseRate", &[], "1.00");
        element.leaf(
            "cbc:TargetCurrencyCode",
            &[],
            &single_line(rate.target_currency),
        );
        element.leaf("cbc:TargetCurrencyBaseRate", &[], "1.00");
        element.leaf("cbc:CalculationRate", &[], &single_line(rate.rate));
        element.leaf("cbc:Date", &[], &single_line(rate.date));
    });
}
