use serde::Deserialize;

use crate::ubl::{Amount, XmlWriter};

#[derive(Debug, Clone, Default, Deserialize)]
pub struct LegalMonetaryTotals {
    pub line_extension_amount: Amount,
    pub tax_exclusive_amount: Amount,
    pub tax_inclusive_amount: Amount,
    pub allowance_total_amount: Option<Amount>,
    pub charge_total_amount: Option<Amount>,
    pub pre_paid_amount: Option<Amount>,
    pub payable_amount: Amount,
}

pub fn write_monetary_total(
    writer: &mut XmlWriter,
    node: &str,
    currency: &str,
    totals: &LegalMonetaryTotals,
) {
    let currency_attribute = [("currencyID", currency)];
    writer.element(&format!("cac:{node}"), &[], |element| {
        element.leaf(
            "cbc:LineExtensionAmount",
            &currency_attribute,
            &totals.line_extension_amount.fixed(2),
        );
        element.leaf(
            "cbc:TaxExclusiveAmount",
            &currency_attribute,
            &totals.tax_exclusive_amount.fixed(2),
        );
        element.leaf(
            "cbc:TaxInclusiveAmount",
            &currency_attribute,
            &totals.tax_inclusive_amount.fixed(2),
        );
        for (name, value) in [
            ("cbc:AllowanceTotalAmount", totals.allowance_total_amount),
            ("cbc:ChargeTotalAmount", totals.charge_total_amount),
            ("cbc:PrepaidAmount", totals.pre_paid_amount),
        ] {
            if let Some(value) = value.filter(|amount| amount.is_truthy()) {
                element.leaf(name, &currency_attribute, &value.fixed(2));
            }
        }
        element.leaf(
            "cbc:PayableAmount",
            &currency_attribute,
            &totals.payable_amount.fixed(2),
        );
    });
}
