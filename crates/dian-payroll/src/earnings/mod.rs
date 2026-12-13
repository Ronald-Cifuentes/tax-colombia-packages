use dian::catalog::Code;
use dian::fields::Text;
use dian::ubl::{Amount, XmlWriter};
use serde::Deserialize;

use crate::catalog::{self, Rate};
use crate::document::{
    Concept, Field, Valued, amount, subtotal, text, write_amounts, write_concepts, write_fields,
    write_group, write_if_any, write_values,
};
use crate::fields::{list, single};

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Deserialize)]
pub struct Overtime {
    pub start_time: Option<Text>,
    pub end_time: Option<Text>,
    pub quantity: Text,
    #[serde(
        rename = "percentage",
        deserialize_with = "catalog::type_overtime_surcharge"
    )]
    pub type_overtime_surcharge: &'static Rate,
    pub payment: Amount,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Leave {
    pub start_date: Option<Text>,
    pub end_date: Option<Text>,
    pub quantity: Text,
    pub payment: Amount,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Absence {
    pub start_date: Option<Text>,
    pub end_date: Option<Text>,
    pub quantity: Text,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CompensatedVacation {
    pub quantity: Text,
    pub payment: Amount,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServiceBonus {
    pub quantity: Text,
    pub payment: Amount,
    #[serde(rename = "paymentNS")]
    pub non_salary_payment: Option<Amount>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Severance {
    pub payment: Amount,
    pub percentage: Amount,
    pub interest_payment: Amount,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Disability {
    pub start_date: Option<Text>,
    pub end_date: Option<Text>,
    pub quantity: Text,
    #[serde(rename = "type", deserialize_with = "catalog::type_disability")]
    pub type_disability: &'static Code,
    pub payment: Amount,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Bonus {
    pub salary_bonus: Option<Amount>,
    pub non_salary_bonus: Option<Amount>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Aid {
    pub salary_assistance: Option<Amount>,
    pub non_salary_assistance: Option<Amount>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OtherConcept {
    pub description_concept: Text,
    pub salary_concept: Option<Amount>,
    pub non_salary_concept: Option<Amount>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Compensation {
    pub ordinary_compensation: Amount,
    pub extraordinary_compensation: Amount,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EpctvBonus {
    #[serde(rename = "paymentS")]
    pub salary_payment: Option<Amount>,
    #[serde(rename = "paymentNS")]
    pub non_salary_payment: Option<Amount>,
    pub salary_food_payment: Option<Amount>,
    pub non_salary_food_payment: Option<Amount>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Commission {
    pub commission: Amount,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ThirdPartyPayment {
    pub third_party_payment: Amount,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Advance {
    pub advance: Amount,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Earnings {
    pub worked_days: Text,
    pub salary: Amount,
    pub transportation_allowance: Option<Amount>,
    pub salary_viatics: Option<Amount>,
    pub non_salary_viatics: Option<Amount>,
    #[serde(rename = "HEDs", default, deserialize_with = "list")]
    pub heds: Vec<Overtime>,
    #[serde(rename = "HENs", default, deserialize_with = "list")]
    pub hens: Vec<Overtime>,
    #[serde(rename = "HRNs", default, deserialize_with = "list")]
    pub hrns: Vec<Overtime>,
    #[serde(rename = "HEDDFs", default, deserialize_with = "list")]
    pub heddfs: Vec<Overtime>,
    #[serde(rename = "HRDDFs", default, deserialize_with = "list")]
    pub hrddfs: Vec<Overtime>,
    #[serde(rename = "HENDFs", default, deserialize_with = "list")]
    pub hendfs: Vec<Overtime>,
    #[serde(rename = "HRNDFs", default, deserialize_with = "list")]
    pub hrndfs: Vec<Overtime>,
    #[serde(default, deserialize_with = "list")]
    pub common_vacation: Vec<Leave>,
    #[serde(default, deserialize_with = "list")]
    pub paid_vacation: Vec<CompensatedVacation>,
    #[serde(default, deserialize_with = "single")]
    pub service_bonus: Option<ServiceBonus>,
    #[serde(default, deserialize_with = "single")]
    pub severance: Option<Severance>,
    #[serde(default, deserialize_with = "list")]
    pub work_disabilities: Vec<Disability>,
    #[serde(default, deserialize_with = "list")]
    pub maternity_leave: Vec<Leave>,
    #[serde(default, deserialize_with = "list")]
    pub paid_leave: Vec<Leave>,
    #[serde(default, deserialize_with = "list")]
    pub non_paid_leave: Vec<Absence>,
    #[serde(default, deserialize_with = "list")]
    pub bonuses: Vec<Bonus>,
    #[serde(default, deserialize_with = "list")]
    pub aid: Vec<Aid>,
    #[serde(default, deserialize_with = "list")]
    pub legal_strike: Vec<Absence>,
    #[serde(default, deserialize_with = "list")]
    pub other_concepts: Vec<OtherConcept>,
    #[serde(default, deserialize_with = "list")]
    pub compensations: Vec<Compensation>,
    #[serde(default, deserialize_with = "list")]
    pub epctv_bonuses: Vec<EpctvBonus>,
    #[serde(default, deserialize_with = "list")]
    pub commissions: Vec<Commission>,
    #[serde(default, deserialize_with = "list")]
    pub third_party_payments: Vec<ThirdPartyPayment>,
    #[serde(default, deserialize_with = "list")]
    pub advances: Vec<Advance>,
    pub endowment: Option<Amount>,
    pub sustenance_support: Option<Amount>,
    pub telecommuting: Option<Amount>,
    pub withdrawal_bonus: Option<Amount>,
    pub compensation: Option<Amount>,
    pub refund: Option<Amount>,
    pub accrued_total: Amount,
}

fn dated<'a>(
    start: Option<&'a Text>,
    end: Option<&'a Text>,
    rest: impl IntoIterator<Item = Field<'a>>,
) -> Vec<Field<'a>> {
    [
        ("FechaInicio", start.map(text)),
        ("FechaFin", end.map(text)),
    ]
    .into_iter()
    .chain(rest)
    .collect()
}

impl Concept for Overtime {
    fn fields(&self) -> Vec<Field<'_>> {
        vec![
            ("HoraInicio", self.start_time.as_ref().map(text)),
            ("HoraFin", self.end_time.as_ref().map(text)),
            ("Cantidad", Some(text(&self.quantity))),
            (
                "Porcentaje",
                Some(self.type_overtime_surcharge.percentage.into()),
            ),
            ("Pago", Some(amount(self.payment))),
        ]
    }
}

impl Valued for Overtime {
    fn amounts(&self) -> Vec<Amount> {
        vec![self.payment]
    }
}

impl Concept for Leave {
    fn fields(&self) -> Vec<Field<'_>> {
        dated(
            self.start_date.as_ref(),
            self.end_date.as_ref(),
            [
                ("Cantidad", Some(text(&self.quantity))),
                ("Pago", Some(amount(self.payment))),
            ],
        )
    }
}

impl Valued for Leave {
    fn amounts(&self) -> Vec<Amount> {
        vec![self.payment]
    }
}

impl Concept for Absence {
    fn fields(&self) -> Vec<Field<'_>> {
        dated(
            self.start_date.as_ref(),
            self.end_date.as_ref(),
            [("Cantidad", Some(text(&self.quantity)))],
        )
    }
}

impl Concept for CompensatedVacation {
    fn fields(&self) -> Vec<Field<'_>> {
        vec![
            ("Cantidad", Some(text(&self.quantity))),
            ("Pago", Some(amount(self.payment))),
        ]
    }
}

impl Valued for CompensatedVacation {
    fn amounts(&self) -> Vec<Amount> {
        vec![self.payment]
    }
}

impl Concept for ServiceBonus {
    fn fields(&self) -> Vec<Field<'_>> {
        vec![
            ("Cantidad", Some(text(&self.quantity))),
            ("Pago", Some(amount(self.payment))),
            ("PagoNS", self.non_salary_payment.map(amount)),
        ]
    }
}

impl Valued for ServiceBonus {
    fn amounts(&self) -> Vec<Amount> {
        [Some(self.payment), self.non_salary_payment]
            .into_iter()
            .flatten()
            .collect()
    }
}

impl Concept for Severance {
    fn fields(&self) -> Vec<Field<'_>> {
        vec![
            ("Pago", Some(amount(self.payment))),
            ("Porcentaje", Some(amount(self.percentage))),
            ("PagoIntereses", Some(amount(self.interest_payment))),
        ]
    }
}

impl Valued for Severance {
    fn amounts(&self) -> Vec<Amount> {
        vec![self.payment, self.interest_payment]
    }
}

impl Concept for Disability {
    fn fields(&self) -> Vec<Field<'_>> {
        dated(
            self.start_date.as_ref(),
            self.end_date.as_ref(),
            [
                ("Cantidad", Some(text(&self.quantity))),
                ("Tipo", Some(self.type_disability.code.into())),
                ("Pago", Some(amount(self.payment))),
            ],
        )
    }
}

impl Valued for Disability {
    fn amounts(&self) -> Vec<Amount> {
        vec![self.payment]
    }
}

impl Concept for Bonus {
    fn fields(&self) -> Vec<Field<'_>> {
        vec![
            ("BonificacionS", self.salary_bonus.map(amount)),
            ("BonificacionNS", self.non_salary_bonus.map(amount)),
        ]
    }
}

impl Valued for Bonus {
    fn amounts(&self) -> Vec<Amount> {
        [self.salary_bonus, self.non_salary_bonus]
            .into_iter()
            .flatten()
            .collect()
    }
}

impl Concept for Aid {
    fn fields(&self) -> Vec<Field<'_>> {
        vec![
            ("AuxilioS", self.salary_assistance.map(amount)),
            ("AuxilioNS", self.non_salary_assistance.map(amount)),
        ]
    }
}

impl Valued for Aid {
    fn amounts(&self) -> Vec<Amount> {
        [self.salary_assistance, self.non_salary_assistance]
            .into_iter()
            .flatten()
            .collect()
    }
}

impl Concept for OtherConcept {
    fn fields(&self) -> Vec<Field<'_>> {
        vec![
            ("DescripcionConcepto", Some(text(&self.description_concept))),
            ("ConceptoS", self.salary_concept.map(amount)),
            ("ConceptoNS", self.non_salary_concept.map(amount)),
        ]
    }
}

impl Valued for OtherConcept {
    fn amounts(&self) -> Vec<Amount> {
        [self.salary_concept, self.non_salary_concept]
            .into_iter()
            .flatten()
            .collect()
    }
}

impl Concept for Compensation {
    fn fields(&self) -> Vec<Field<'_>> {
        vec![
            ("CompensacionO", Some(amount(self.ordinary_compensation))),
            (
                "CompensacionE",
                Some(amount(self.extraordinary_compensation)),
            ),
        ]
    }
}

impl Valued for Compensation {
    fn amounts(&self) -> Vec<Amount> {
        vec![self.ordinary_compensation, self.extraordinary_compensation]
    }
}

impl Concept for EpctvBonus {
    fn fields(&self) -> Vec<Field<'_>> {
        vec![
            ("PagoS", self.salary_payment.map(amount)),
            ("PagoNS", self.non_salary_payment.map(amount)),
            ("PagoAlimentacionS", self.salary_food_payment.map(amount)),
            (
                "PagoAlimentacionNS",
                self.non_salary_food_payment.map(amount),
            ),
        ]
    }
}

impl Valued for EpctvBonus {
    fn amounts(&self) -> Vec<Amount> {
        [
            self.salary_payment,
            self.non_salary_payment,
            self.salary_food_payment,
            self.non_salary_food_payment,
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

impl Earnings {
    fn overtime(&self) -> [(&'static str, &'static str, &[Overtime]); 7] {
        [
            ("HEDs", "HED", &self.heds),
            ("HENs", "HEN", &self.hens),
            ("HRNs", "HRN", &self.hrns),
            ("HEDDFs", "HEDDF", &self.heddfs),
            ("HRDDFs", "HRDDF", &self.hrddfs),
            ("HENDFs", "HENDF", &self.hendfs),
            ("HRNDFs", "HRNDF", &self.hrndfs),
        ]
    }

    fn transport(&self) -> [(&'static str, Option<Amount>); 3] {
        [
            ("AuxilioTransporte", self.transportation_allowance),
            ("ViaticoManuAlojS", self.salary_viatics),
            ("ViaticoManuAlojNS", self.non_salary_viatics),
        ]
    }

    fn values(&self) -> [(&'static str, &'static str, Vec<Amount>); 3] {
        [
            (
                "Comisiones",
                "Comision",
                self.commissions
                    .iter()
                    .map(|item| item.commission)
                    .collect(),
            ),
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
        ]
    }

    fn singles(&self) -> [(&'static str, Option<Amount>); 6] {
        [
            ("Dotacion", self.endowment),
            ("ApoyoSost", self.sustenance_support),
            ("Teletrabajo", self.telecommuting),
            ("BonifRetiro", self.withdrawal_bonus),
            ("Indemnizacion", self.compensation),
            ("Reintegro", self.refund),
        ]
    }

    pub(crate) fn total(&self) -> Amount {
        let concepts = self
            .overtime()
            .into_iter()
            .map(|(_, _, items)| subtotal(items))
            .chain([
                subtotal(&self.common_vacation),
                subtotal(&self.paid_vacation),
                subtotal(self.service_bonus.as_slice()),
                subtotal(self.severance.as_slice()),
                subtotal(&self.work_disabilities),
                subtotal(&self.maternity_leave),
                subtotal(&self.paid_leave),
                subtotal(&self.bonuses),
                subtotal(&self.aid),
                subtotal(&self.other_concepts),
                subtotal(&self.compensations),
                subtotal(&self.epctv_bonuses),
            ]);
        let values = self.values().into_iter().flat_map(|(_, _, values)| values);
        let singles = self
            .transport()
            .into_iter()
            .chain(self.singles())
            .filter_map(|(_, value)| value);
        [self.salary]
            .into_iter()
            .chain(concepts)
            .chain(values)
            .chain(singles)
            .sum()
    }
}

pub(crate) fn write_earnings(writer: &mut XmlWriter, earnings: &Earnings) {
    writer.element("Devengados", &[], |element| {
        write_fields(
            element,
            "Basico",
            &[
                ("DiasTrabajados", Some(text(&earnings.worked_days))),
                ("SueldoTrabajado", Some(amount(earnings.salary))),
            ],
        );
        write_if_any(
            element,
            "Transporte",
            &earnings
                .transport()
                .map(|(name, value)| (name, value.map(amount))),
        );
        for (group, name, items) in earnings.overtime() {
            write_group(element, group, name, items);
        }
        if !earnings.common_vacation.is_empty() || !earnings.paid_vacation.is_empty() {
            element.element("Vacaciones", &[], |vacations| {
                write_concepts(vacations, "VacacionesComunes", &earnings.common_vacation);
                write_concepts(vacations, "VacacionesCompensadas", &earnings.paid_vacation);
            });
        }
        write_concepts(element, "Primas", earnings.service_bonus.as_slice());
        write_concepts(element, "Cesantias", earnings.severance.as_slice());
        write_group(
            element,
            "Incapacidades",
            "Incapacidad",
            &earnings.work_disabilities,
        );
        if !earnings.maternity_leave.is_empty()
            || !earnings.paid_leave.is_empty()
            || !earnings.non_paid_leave.is_empty()
        {
            element.element("Licencias", &[], |licenses| {
                write_concepts(licenses, "LicenciaMP", &earnings.maternity_leave);
                write_concepts(licenses, "LicenciaR", &earnings.paid_leave);
                write_concepts(licenses, "LicenciaNR", &earnings.non_paid_leave);
            });
        }
        write_group(element, "Bonificaciones", "Bonificacion", &earnings.bonuses);
        write_group(element, "Auxilios", "Auxilio", &earnings.aid);
        write_group(
            element,
            "HuelgasLegales",
            "HuelgaLegal",
            &earnings.legal_strike,
        );
        write_group(
            element,
            "OtrosConceptos",
            "OtroConcepto",
            &earnings.other_concepts,
        );
        write_group(
            element,
            "Compensaciones",
            "Compensacion",
            &earnings.compensations,
        );
        write_group(element, "BonoEPCTVs", "BonoEPCTV", &earnings.epctv_bonuses);
        for (group, name, values) in earnings.values() {
            write_values(element, group, name, &values);
        }
        write_amounts(element, &earnings.singles());
    });
}
