use dian::fields::Text;
use dian::ubl::{Amount, XmlWriter};
use serde::Deserialize;

use crate::catalog::{self, Rate};
use crate::document::{
    Concept, Field, Valued, amount, subtotal, text, write_amounts, write_fields, write_group,
    write_if_any, write_values,
};
use crate::earnings::{Advance, ThirdPartyPayment};
use crate::fields::list;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Deserialize)]
pub struct LaborUnion {
    pub percentage: Amount,
    pub deduction: Amount,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Sanction {
    pub public_sanction: Amount,
    pub private_sanction: Amount,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Order {
    pub description: Text,
    pub deduction: Amount,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OtherDeduction {
    pub other_deduction: Amount,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Deductions {
    #[serde(
        rename = "eps_type_law_deductions_id",
        deserialize_with = "catalog::type_law_deduction"
    )]
    pub eps_type_law_deduction: &'static Rate,
    pub eps_deduction: Amount,
    #[serde(
        rename = "pension_type_law_deductions_id",
        deserialize_with = "catalog::type_law_deduction"
    )]
    pub pension_type_law_deduction: &'static Rate,
    pub pension_deduction: Amount,
    #[serde(
        rename = "fondossp_type_law_deductions_id",
        default,
        deserialize_with = "catalog::optional_type_law_deduction"
    )]
    pub fondossp_type_law_deduction: Option<&'static Rate>,
    #[serde(rename = "fondosp_deduction_SP")]
    pub fondosp_deduction_sp: Option<Amount>,
    #[serde(
        rename = "fondossp_sub_type_law_deductions_id",
        default,
        deserialize_with = "catalog::optional_type_law_deduction"
    )]
    pub fondossp_sub_type_law_deduction: Option<&'static Rate>,
    pub fondosp_deduction_sub: Option<Amount>,
    #[serde(default, deserialize_with = "list")]
    pub labor_union: Vec<LaborUnion>,
    #[serde(default, deserialize_with = "list")]
    pub sanctions: Vec<Sanction>,
    #[serde(default, deserialize_with = "list")]
    pub orders: Vec<Order>,
    #[serde(default, deserialize_with = "list")]
    pub third_party_payments: Vec<ThirdPartyPayment>,
    #[serde(default, deserialize_with = "list")]
    pub advances: Vec<Advance>,
    #[serde(default, deserialize_with = "list")]
    pub other_deductions: Vec<OtherDeduction>,
    pub voluntary_pension: Option<Amount>,
    pub withholding_at_source: Option<Amount>,
    pub afc: Option<Amount>,
    pub cooperative: Option<Amount>,
    pub tax_liens: Option<Amount>,
    pub supplementary_plan: Option<Amount>,
    pub education: Option<Amount>,
    pub refund: Option<Amount>,
    pub debt: Option<Amount>,
    pub deductions_total: Amount,
}

impl Concept for LaborUnion {
    fn fields(&self) -> Vec<Field<'_>> {
        vec![
            ("Porcentaje", Some(amount(self.percentage))),
            ("Deduccion", Some(amount(self.deduction))),
        ]
    }
}

impl Valued for LaborUnion {
    fn amounts(&self) -> Vec<Amount> {
        vec![self.deduction]
    }
}

impl Concept for Sanction {
    fn fields(&self) -> Vec<Field<'_>> {
        vec![
            ("SancionPublic", Some(amount(self.public_sanction))),
            ("SancionPriv", Some(amount(self.private_sanction))),
        ]
    }
}

impl Valued for Sanction {
    fn amounts(&self) -> Vec<Amount> {
        vec![self.public_sanction, self.private_sanction]
    }
}

impl Concept for Order {
    fn fields(&self) -> Vec<Field<'_>> {
        vec![
            ("Descripcion", Some(text(&self.description))),
            ("Deduccion", Some(amount(self.deduction))),
        ]
    }
}

impl Valued for Order {
    fn amounts(&self) -> Vec<Amount> {
        vec![self.deduction]
    }
}

impl Deductions {
    fn values(&self) -> [(&'static str, &'static str, Vec<Amount>); 3] {
        [
            (
                "PagosTerceros",
                "PagoTercero",
                self.third_party_payments
                    .iter()
                    .map(|item| item.third_party_payment)
                    .collect(),
            ),
            (
                "Anticipos",
                "Anticipo",
                self.advances.iter().map(|item| item.advance).collect(),
            ),
            (
                "OtrasDeducciones",
                "OtraDeduccion",
                self.other_deductions
                    .iter()
                    .map(|item| item.other_deduction)
                    .collect(),
            ),
        ]
    }

    fn singles(&self) -> [(&'static str, Option<Amount>); 9] {
        [
            ("PensionVoluntaria", self.voluntary_pension),
            ("RetencionFuente", self.withholding_at_source),
            ("AFC", self.afc),
            ("Cooperativa", self.cooperative),
            ("EmbargoFiscal", self.tax_liens),
            ("PlanComplementarios", self.supplementary_plan),
            ("Educacion", self.education),
            ("Reintegro", self.refund),
            ("Deuda", self.debt),
        ]
    }

    pub(crate) fn total(&self) -> Amount {
        let concepts = [
            subtotal(&self.labor_union),
            subtotal(&self.sanctions),
            subtotal(&self.orders),
        ];
        let values = self.values().into_iter().flat_map(|(_, _, values)| values);
        let funds = [self.fondosp_deduction_sp, self.fondosp_deduction_sub]
            .into_iter()
            .flatten();
        let singles = self.singles().into_iter().filter_map(|(_, value)| value);
        [self.eps_deduction, self.pension_deduction]
            .into_iter()
            .chain(concepts)
            .chain(values)
            .chain(funds)
            .chain(singles)
            .sum()
    }
}

pub(crate) fn write_deductions(writer: &mut XmlWriter, deductions: &Deductions) {
    writer.element("Deducciones", &[], |element| {
        write_fields(
            element,
            "Salud",
            &[
                (
                    "Porcentaje",
                    Some(deductions.eps_type_law_deduction.percentage.into()),
                ),
                ("Deduccion", Some(amount(deductions.eps_deduction))),
            ],
        );
        write_fields(
            element,
            "FondoPension",
            &[
                (
                    "Porcentaje",
                    Some(deductions.pension_type_law_deduction.percentage.into()),
                ),
                ("Deduccion", Some(amount(deductions.pension_deduction))),
            ],
        );
        write_if_any(
            element,
            "FondoSP",
            &[
                (
                    "Porcentaje",
                    deductions
                        .fondossp_type_law_deduction
                        .map(|rate| rate.percentage.into()),
                ),
                ("DeduccionSP", deductions.fondosp_deduction_sp.map(amount)),
                (
                    "PorcentajeSub",
                    deductions
                        .fondossp_sub_type_law_deduction
                        .map(|rate| rate.percentage.into()),
                ),
                ("DeduccionSub", deductions.fondosp_deduction_sub.map(amount)),
            ],
        );
        write_group(element, "Sindicatos", "Sindicato", &deductions.labor_union);
        write_group(element, "Sanciones", "Sancion", &deductions.sanctions);
        write_group(element, "Libranzas", "Libranza", &deductions.orders);
        for (group, name, values) in deductions.values() {
            write_values(element, group, name, &values);
        }
        write_amounts(element, &deductions.singles());
    });
}
