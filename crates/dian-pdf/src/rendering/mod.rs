use dian::ubl::Amount;
use qrcode::bits::Bits;
use qrcode::render::svg;
use qrcode::types::{QrError, Version};
use qrcode::{EcLevel, QrCode};
use serde::Serialize;
use typst::foundations::{Bytes, Dict, IntoValue, Value};

use crate::amount_in_words::{Language, spell_out};
use crate::printable_document::{DocumentKind, PrintableDocument};
use crate::templates::{Layout, Template, layout};
use crate::typesetting::typeset;

#[cfg(test)]
mod tests;

const MAXIMUM_QR_VERSION: i16 = 40;
const CENTS: u32 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderError {
    TemplateNotShipped {
        kind: DocumentKind,
        template: Template,
    },
    QrCode(QrError),
    Typesetting(Vec<String>),
}

impl std::fmt::Display for RenderError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TemplateNotShipped { kind, template } => {
                write!(
                    formatter,
                    "apidian ships no graphic representation for {kind:?} with {template:?}"
                )
            }
            Self::QrCode(error) => write!(formatter, "the QR text cannot be encoded: {error}"),
            Self::Typesetting(messages) => write!(
                formatter,
                "the graphic representation cannot be typeset: {}",
                messages.join("; ")
            ),
        }
    }
}

impl std::error::Error for RenderError {}

#[derive(Serialize)]
struct Words {
    payable: String,
    gross: String,
    net: String,
    due: String,
    due_in_pesos: String,
    due_in_english: String,
    balance: String,
    balance_in_pesos: String,
    due_with_allowances: String,
    due_in_foreign_currency: String,
    due_in_foreign_currency_in_english: String,
}

impl Words {
    fn of(document: &PrintableDocument) -> Self {
        let totals = &document.totals;
        let payable = totals.payable_amount;
        let allowances = totals.allowance_total_amount.unwrap_or_default();
        let balance = document.previous_balance.unwrap_or_default();
        let withholdings: Amount = document
            .withholdings
            .iter()
            .map(|withholding| withholding.tax_amount)
            .sum();
        let currency = document.currency.as_deref();
        let spell = |amount: Amount, currency: Option<&str>| {
            spell_out(amount.rounded(CENTS), currency, Language::Spanish)
        };
        let due = payable + balance - withholdings;
        let foreign = document.export.as_ref().map_or(Amount::ZERO, |export| {
            due.rounded(CENTS)
                .divided_by(export.exchange_rate)
                .unwrap_or_default()
                .rounded(CENTS)
        });
        Self {
            payable: spell(payable, currency),
            gross: spell(payable + allowances, currency),
            net: spell(payable - withholdings, currency),
            due: spell(due, currency),
            due_in_pesos: spell(due, None),
            due_in_english: spell_out(due.rounded(CENTS), currency, Language::English),
            balance: spell(payable + balance, currency),
            balance_in_pesos: spell(payable + balance, None),
            due_with_allowances: spell(due + allowances, currency),
            due_in_foreign_currency: spell(foreign, currency),
            due_in_foreign_currency_in_english: spell_out(foreign, currency, Language::English),
        }
    }
}

#[derive(Serialize)]
struct View<'a> {
    document: &'a PrintableDocument,
    layout: Layout,
    words: Words,
}

fn quick_response_code(text: &str) -> Result<String, RenderError> {
    let code = (1..=MAXIMUM_QR_VERSION)
        .find_map(|version| {
            let mut bits = Bits::new(Version::Normal(version));
            let fits = bits.push_byte_data(text.as_bytes()).is_ok()
                && bits.push_terminator(EcLevel::Q).is_ok();
            fits.then(|| QrCode::with_bits(bits, EcLevel::Q).ok())
                .flatten()
        })
        .ok_or(RenderError::QrCode(QrError::DataTooLong))?;
    Ok(code
        .render::<svg::Color<'_>>()
        .quiet_zone(false)
        .module_dimensions(1, 1)
        .build())
}

fn image(bytes: Option<&[u8]>) -> Value {
    bytes.map_or(Value::None, |bytes| Bytes::new(bytes.to_vec()).into_value())
}

fn inputs(document: &PrintableDocument) -> Result<Dict, RenderError> {
    let layout =
        layout(document.kind, document.template).ok_or(RenderError::TemplateNotShipped {
            kind: document.kind,
            template: document.template,
        })?;
    let view = View {
        document,
        layout,
        words: Words::of(document),
    };
    let json = serde_json::to_vec(&view).unwrap_or_default();
    let mut inputs = Dict::new();
    inputs.insert("view".into(), Bytes::new(json).into_value());
    inputs.insert(
        "qr".into(),
        Bytes::from_string(quick_response_code(&document.qr_text)?).into_value(),
    );
    inputs.insert("logo".into(), image(document.logo.as_deref()));
    inputs.insert("signature".into(), image(document.signature.as_deref()));
    inputs.insert(
        "provider-logo".into(),
        image(document.provider_logo.as_deref()),
    );
    Ok(inputs)
}

pub fn render(document: &PrintableDocument) -> Result<Vec<u8>, RenderError> {
    typeset(inputs(document)?).map_err(|diagnostics| {
        RenderError::Typesetting(
            diagnostics
                .iter()
                .map(|diagnostic| diagnostic.message.to_string())
                .collect(),
        )
    })
}
