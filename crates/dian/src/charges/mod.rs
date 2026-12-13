use serde::Deserialize;

use crate::catalog;
use crate::fields::{Flag, Identifier, Text};
use crate::ubl::{Amount, XmlWriter, single_line};

#[cfg(test)]
mod tests;

const NO_REASON_CODE: &str = "00";

#[derive(Debug, Clone, Default, Deserialize)]
pub struct AllowanceCharge {
    pub discount_id: Option<Identifier>,
    pub type_discount_id: Option<Identifier>,
    #[serde(default)]
    pub charge_indicator: Flag,
    pub allowance_charge_reason: Option<Text>,
    pub multiplier_factor_numeric: Option<Amount>,
    pub amount: Option<Amount>,
    pub base_amount: Option<Amount>,
}

impl AllowanceCharge {
    fn multiplier(&self) -> String {
        self.multiplier_factor_numeric
            .or_else(|| {
                self.amount
                    .unwrap_or_default()
                    .percent_of(self.base_amount.unwrap_or_default())
            })
            .unwrap_or_default()
            .fixed(2)
    }

    fn reason_code(&self, equivalent_document: bool) -> Option<&'static str> {
        if let Some(kind) = self
            .type_discount_id
            .and_then(|identifier| catalog::type_discounts().get(identifier.0))
        {
            return Some(kind.code);
        }
        let discount = self
            .discount_id
            .and_then(|identifier| catalog::discounts().get(identifier.0))?;
        if self.charge_indicator.0 {
            return None;
        }
        Some(if equivalent_document {
            NO_REASON_CODE
        } else {
            discount.code
        })
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ChargeContext<'a> {
    pub currency: &'a str,
    pub equivalent_document: bool,
    pub numbered_scheme: bool,
}

pub fn write_allowance_charges(
    writer: &mut XmlWriter,
    context: ChargeContext,
    charges: &[AllowanceCharge],
) {
    for (index, charge) in charges.iter().enumerate() {
        let currency_attribute = [("currencyID", context.currency)];
        writer.element("cac:AllowanceCharge", &[], |element| {
            let position = (index + 1).to_string();
            let scheme: &[(&str, &str)] = if context.numbered_scheme {
                &[("schemeName", "1")]
            } else {
                &[]
            };
            element.leaf("cbc:ID", scheme, &position);
            element.leaf(
                "cbc:ChargeIndicator",
                &[],
                charge.charge_indicator.literal(),
            );
            if let Some(code) = charge.reason_code(context.equivalent_document) {
                element.leaf("cbc:AllowanceChargeReasonCode", &[], code);
            }
            let reason = charge
                .allowance_charge_reason
                .as_ref()
                .map_or("", Text::as_str);
            element.leaf("cbc:AllowanceChargeReason", &[], &single_line(reason));
            element.leaf("cbc:MultiplierFactorNumeric", &[], &charge.multiplier());
            element.leaf(
                "cbc:Amount",
                &currency_attribute,
                &charge.amount.unwrap_or_default().fixed(2),
            );
            if let Some(base) = charge.base_amount.filter(|base| base.is_truthy()) {
                element.leaf("cbc:BaseAmount", &currency_attribute, &base.fixed(2));
            }
        });
    }
}
