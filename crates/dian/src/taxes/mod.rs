use serde::Deserialize;

use crate::catalog::{self, Code, Tax};
use crate::fields::{Identifier, Text};
use crate::ubl::{Amount, XmlWriter, single_line};

const FIXED_VALUE_TAXES: [u32; 6] = [2, 10, 19, 20, 21, 23];
const NAMED_BY_REQUEST_TAX: u32 = 15;
const TAX_TOTAL_GROUPS: u32 = 23;
const WITHHOLDING_GROUPS: u32 = 9;

#[derive(Debug, Clone, Deserialize)]
pub struct TaxTotal {
    pub tax_id: Identifier,
    pub tax_name: Option<Text>,
    pub percent: Option<Amount>,
    pub tax_amount: Amount,
    pub taxable_amount: Option<Amount>,
    pub unit_measure_id: Option<Identifier>,
    pub per_unit_amount: Option<Amount>,
    pub base_unit_measure: Option<Amount>,
}

impl TaxTotal {
    fn tax(&self) -> Option<&'static Tax> {
        catalog::taxes().get(self.tax_id.0)
    }

    fn unit_measure(&self) -> Option<&'static Code> {
        self.unit_measure_id
            .and_then(|identifier| catalog::unit_measures().get(identifier.0))
    }

    fn is_fixed_value(&self) -> bool {
        FIXED_VALUE_TAXES.contains(&self.tax_id.0)
    }

    fn scheme_name(&self, tax: &'static Tax) -> &str {
        if self.tax_id.0 == NAMED_BY_REQUEST_TAX {
            self.tax_name.as_ref().map_or("", Text::as_str)
        } else {
            tax.name
        }
    }
}

pub fn write_tax_totals(writer: &mut XmlWriter, currency: &str, taxes: &[TaxTotal]) {
    for group in 1..=TAX_TOTAL_GROUPS {
        let members: Vec<(&TaxTotal, &Tax)> = taxes
            .iter()
            .filter_map(|total| total.tax().map(|tax| (total, tax)))
            .filter(|(_, tax)| tax.id == group)
            .collect();
        if members.is_empty() {
            continue;
        }
        let currency_attribute = [("currencyID", currency)];
        writer.element("cac:TaxTotal", &[], |tax_total| {
            let sum: Amount = members.iter().map(|(total, _)| total.tax_amount).sum();
            tax_total.leaf("cbc:TaxAmount", &currency_attribute, &sum.fixed(2));
            tax_total.leaf("cbc:RoundingAmount", &currency_attribute, "0.00");
            for (total, tax) in &members {
                tax_total.element("cac:TaxSubtotal", &[], |subtotal| {
                    let taxable = total.taxable_amount.unwrap_or_default();
                    subtotal.leaf("cbc:TaxableAmount", &currency_attribute, &taxable.fixed(2));
                    subtotal.leaf(
                        "cbc:TaxAmount",
                        &currency_attribute,
                        &total.tax_amount.fixed(2),
                    );
                    let fixed_base = total
                        .base_unit_measure
                        .filter(|base| total.is_fixed_value() && base.is_truthy());
                    if let Some(base) = fixed_base {
                        let unit = total.unit_measure().map_or("", |unit| unit.code);
                        subtotal.leaf("cbc:BaseUnitMeasure", &[("unitCode", unit)], &base.fixed(6));
                        let per_unit = total.per_unit_amount.unwrap_or_default();
                        subtotal.leaf("cbc:PerUnitAmount", &currency_attribute, &per_unit.fixed(2));
                    }
                    write_category(
                        subtotal,
                        total.percent.map(|percent| percent.fixed(2)),
                        tax.code,
                        total.scheme_name(tax),
                    );
                });
            }
        });
    }
}

pub fn write_withholding_tax_totals(writer: &mut XmlWriter, currency: &str, taxes: &[TaxTotal]) {
    for group in 1..=WITHHOLDING_GROUPS {
        let code = format!("0{group}");
        let members: Vec<(&TaxTotal, &Tax)> = taxes
            .iter()
            .filter_map(|total| total.tax().map(|tax| (total, tax)))
            .filter(|(_, tax)| tax.code == code)
            .collect();
        if members.is_empty() {
            continue;
        }
        let currency_attribute = [("currencyID", currency)];
        writer.element("cac:WithholdingTaxTotal", &[], |withholding| {
            let sum: Amount = members.iter().map(|(total, _)| total.tax_amount).sum();
            withholding.leaf("cbc:TaxAmount", &currency_attribute, &sum.fixed(3));
            for (total, tax) in &members {
                withholding.element("cac:TaxSubtotal", &[], |subtotal| {
                    if total.is_fixed_value() {
                        let unit = total.unit_measure().map_or("", |unit| unit.code);
                        subtotal.leaf(
                            "cbc:BaseUnitMeasure",
                            &[("unitCode", unit)],
                            &total.base_unit_measure.unwrap_or_default().fixed(6),
                        );
                        subtotal.leaf(
                            "cbc:PerUnitAmount",
                            &currency_attribute,
                            &total.per_unit_amount.unwrap_or_default().fixed(3),
                        );
                    } else {
                        subtotal.leaf(
                            "cbc:TaxableAmount",
                            &currency_attribute,
                            &total.taxable_amount.unwrap_or_default().fixed(3),
                        );
                    }
                    subtotal.leaf(
                        "cbc:TaxAmount",
                        &currency_attribute,
                        &total.tax_amount.fixed(3),
                    );
                    write_category(
                        subtotal,
                        total.percent.map(|percent| percent.fixed(3)),
                        tax.code,
                        tax.name,
                    );
                });
            }
        });
    }
}

fn write_category(writer: &mut XmlWriter, percent: Option<String>, code: &str, name: &str) {
    writer.element("cac:TaxCategory", &[], |category| {
        if let Some(percent) = percent {
            category.leaf("cbc:Percent", &[], &percent);
        }
        category.element("cac:TaxScheme", &[], |scheme| {
            scheme.leaf("cbc:ID", &[], &single_line(code));
            scheme.leaf("cbc:Name", &[], &single_line(name));
        });
    });
}
