use dian::catalog::{self as reference, Code};
use dian::fields::Text;
use dian::ubl::XmlWriter;
use serde::{Deserialize, Deserializer};

use crate::catalog;
use crate::document::{text, write_fields};

const CASH: &str = "1";

#[derive(Debug, Clone, Deserialize)]
pub struct Payment {
    #[serde(rename = "payment_method_id", deserialize_with = "payment_method")]
    pub payment_method: &'static Code,
    pub bank_name: Option<Text>,
    pub account_type: Option<Text>,
    pub account_number: Option<Text>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PaymentDate {
    pub payment_date: Text,
}

fn payment_method<'de, D: Deserializer<'de>>(deserializer: D) -> Result<&'static Code, D::Error> {
    catalog::listed(deserializer, "payment_methods", |id| {
        reference::payment_methods().get(id)
    })
}

pub(crate) fn write_payment(writer: &mut XmlWriter, payment: &Payment, dates: &[PaymentDate]) {
    write_fields(
        writer,
        "Pago",
        &[
            ("Forma", Some(CASH.into())),
            ("Metodo", Some(payment.payment_method.code.into())),
            ("Banco", payment.bank_name.as_ref().map(text)),
            ("TipoCuenta", payment.account_type.as_ref().map(text)),
            ("NumeroCuenta", payment.account_number.as_ref().map(text)),
        ],
    );
    writer.element("FechasPagos", &[], |element| {
        for date in dates {
            element.leaf("FechaPago", &[], &text(&date.payment_date));
        }
    });
}
