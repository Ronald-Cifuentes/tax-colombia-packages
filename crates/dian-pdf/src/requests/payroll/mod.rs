use dian::fields::Text;
use dian::parties::Company;
use dian::ubl::Amount;
use dian::unique_code::Stamped;
use dian_payroll::adjustment::{AdjustmentRequest, Note};
use dian_payroll::catalog::Rate;
use dian_payroll::deductions::Deductions;
use dian_payroll::earnings::Earnings;
use dian_payroll::payroll::{Issuance, PayrollRequest, Settlement};

use super::{RepresentationRequest, party, text};
use crate::printable_document::{
    DocumentKind, Issuer, Party, Payroll, PayrollAdjustment, PayrollConcept, PayrollPayment,
    PayrollPeriod, PayrollWorker, PrintableDocument, SoftwareProvider,
};

#[cfg(test)]
mod tests;

const COLOMBIA: u32 = 46;

#[derive(Debug, Clone, Copy)]
pub struct PayrollContext<'a> {
    pub company: &'a Company,
    pub stamped: &'a Stamped,
    pub time: &'a str,
    pub software_id: &'a str,
    pub representation: &'a RepresentationRequest,
}

struct Concepts(Vec<PayrollConcept>);

impl Concepts {
    fn add(
        &mut self,
        concept: &str,
        quantity: Option<&Text>,
        percentage: Option<Amount>,
        amount: Amount,
    ) {
        self.0.push(PayrollConcept {
            concept: concept.to_owned(),
            quantity: text(quantity),
            percentage,
            amount,
        });
    }

    fn paid(&mut self, concept: &str, amount: Amount) {
        self.add(concept, None, None, amount);
    }

    fn counted(&mut self, concept: &str, quantity: &Text, amount: Amount) {
        self.add(concept, Some(quantity), None, amount);
    }

    fn rated(&mut self, concept: &str, percentage: Option<Amount>, amount: Amount) {
        self.add(concept, None, percentage, amount);
    }

    fn optional(&mut self, concept: &str, amount: Option<Amount>) {
        if let Some(amount) = amount {
            self.paid(concept, amount);
        }
    }

    fn wages(&mut self, source: &Earnings) {
        self.counted("Sueldo trabajado", &source.worked_days, source.salary);
        self.optional("Auxilio de transporte", source.transportation_allowance);
        self.optional(
            "Viáticos de manutención y alojamiento salariales",
            source.salary_viatics,
        );
        self.optional(
            "Viáticos de manutención y alojamiento no salariales",
            source.non_salary_viatics,
        );
        let overtime = [
            &source.heds,
            &source.hens,
            &source.hrns,
            &source.heddfs,
            &source.hrddfs,
            &source.hendfs,
            &source.hrndfs,
        ];
        for hour in overtime.into_iter().flatten() {
            let surcharge = hour.type_overtime_surcharge;
            self.add(
                surcharge.name,
                Some(&hour.quantity),
                rate(surcharge),
                hour.payment,
            );
        }
    }

    fn benefits(&mut self, source: &Earnings) {
        for leave in &source.common_vacation {
            self.counted("Vacaciones disfrutadas", &leave.quantity, leave.payment);
        }
        for vacation in &source.paid_vacation {
            self.counted(
                "Vacaciones compensadas",
                &vacation.quantity,
                vacation.payment,
            );
        }
        if let Some(bonus) = &source.service_bonus {
            self.counted("Prima de servicios", &bonus.quantity, bonus.payment);
            self.optional("Prima de servicios no salarial", bonus.non_salary_payment);
        }
        if let Some(severance) = &source.severance {
            self.paid("Cesantías", severance.payment);
            self.rated(
                "Intereses de cesantías",
                Some(severance.percentage),
                severance.interest_payment,
            );
        }
    }

    fn absences(&mut self, source: &Earnings) {
        for disability in &source.work_disabilities {
            let concept = format!(
                "Incapacidad {}",
                disability.type_disability.name.to_lowercase()
            );
            self.counted(&concept, &disability.quantity, disability.payment);
        }
        for (name, leaves) in [
            (
                "Licencia de maternidad o paternidad",
                &source.maternity_leave,
            ),
            ("Licencia remunerada", &source.paid_leave),
        ] {
            for leave in leaves {
                self.counted(name, &leave.quantity, leave.payment);
            }
        }
        for (name, absences) in [
            ("Licencia no remunerada", &source.non_paid_leave),
            ("Huelga legal", &source.legal_strike),
        ] {
            for absence in absences {
                self.counted(name, &absence.quantity, Amount::ZERO);
            }
        }
    }

    fn bonuses(&mut self, source: &Earnings) {
        for bonus in &source.bonuses {
            self.optional("Bonificación salarial", bonus.salary_bonus);
            self.optional("Bonificación no salarial", bonus.non_salary_bonus);
        }
        for aid in &source.aid {
            self.optional("Auxilio salarial", aid.salary_assistance);
            self.optional("Auxilio no salarial", aid.non_salary_assistance);
        }
        for concept in &source.other_concepts {
            let description = concept.description_concept.as_str();
            self.optional(&format!("{description} salarial"), concept.salary_concept);
            self.optional(
                &format!("{description} no salarial"),
                concept.non_salary_concept,
            );
        }
        for compensation in &source.compensations {
            self.paid("Compensación ordinaria", compensation.ordinary_compensation);
            self.paid(
                "Compensación extraordinaria",
                compensation.extraordinary_compensation,
            );
        }
        for bonus in &source.epctv_bonuses {
            self.optional("Bono EPCTV salarial", bonus.salary_payment);
            self.optional("Bono EPCTV no salarial", bonus.non_salary_payment);
            self.optional(
                "Bono EPCTV de alimentación salarial",
                bonus.salary_food_payment,
            );
            self.optional(
                "Bono EPCTV de alimentación no salarial",
                bonus.non_salary_food_payment,
            );
        }
    }

    fn other_earnings(&mut self, source: &Earnings) {
        for commission in &source.commissions {
            self.paid("Comisión", commission.commission);
        }
        for payment in &source.third_party_payments {
            self.paid("Pago a terceros", payment.third_party_payment);
        }
        for advance in &source.advances {
            self.paid("Anticipo", advance.advance);
        }
        self.optional("Dotación", source.endowment);
        self.optional("Apoyo de sostenimiento", source.sustenance_support);
        self.optional("Teletrabajo", source.telecommuting);
        self.optional("Bonificación por retiro", source.withdrawal_bonus);
        self.optional("Indemnización", source.compensation);
        self.optional("Reintegro", source.refund);
    }

    fn social_security(&mut self, source: &Deductions) {
        self.rated(
            "Salud",
            rate(source.eps_type_law_deduction),
            source.eps_deduction,
        );
        self.rated(
            "Fondo de pensión",
            rate(source.pension_type_law_deduction),
            source.pension_deduction,
        );
        if let Some(amount) = source.fondosp_deduction_sp {
            self.rated(
                "Fondo de solidaridad pensional",
                source.fondossp_type_law_deduction.and_then(rate),
                amount,
            );
        }
        if let Some(amount) = source.fondosp_deduction_sub {
            self.rated(
                "Fondo de subsistencia",
                source.fondossp_sub_type_law_deduction.and_then(rate),
                amount,
            );
        }
        for union in &source.labor_union {
            self.rated("Sindicato", Some(union.percentage), union.deduction);
        }
    }

    fn other_deductions(&mut self, source: &Deductions) {
        for sanction in &source.sanctions {
            self.paid("Sanción pública", sanction.public_sanction);
            self.paid("Sanción privada", sanction.private_sanction);
        }
        for order in &source.orders {
            self.paid(
                &format!("Libranza {}", order.description.as_str()),
                order.deduction,
            );
        }
        for payment in &source.third_party_payments {
            self.paid("Pago a terceros", payment.third_party_payment);
        }
        for advance in &source.advances {
            self.paid("Anticipo", advance.advance);
        }
        for other in &source.other_deductions {
            self.paid("Otra deducción", other.other_deduction);
        }
        self.optional("Pensión voluntaria", source.voluntary_pension);
        self.optional("Retención en la fuente", source.withholding_at_source);
        self.optional("Ahorro fomento a la construcción (AFC)", source.afc);
        self.optional("Cooperativa", source.cooperative);
        self.optional("Embargo fiscal", source.tax_liens);
        self.optional("Plan complementario", source.supplementary_plan);
        self.optional("Educación", source.education);
        self.optional("Reintegro", source.refund);
        self.optional("Deuda", source.debt);
    }
}

fn rate(rate: &Rate) -> Option<Amount> {
    rate.percentage.parse().ok()
}

fn earnings(source: &Earnings) -> Vec<PayrollConcept> {
    let mut concepts = Concepts(Vec::new());
    concepts.wages(source);
    concepts.benefits(source);
    concepts.absences(source);
    concepts.bonuses(source);
    concepts.other_earnings(source);
    concepts.0
}

fn deductions(source: &Deductions) -> Vec<PayrollConcept> {
    let mut concepts = Concepts(Vec::new());
    concepts.social_security(source);
    concepts.other_deductions(source);
    concepts.0
}

fn settled(issuance: &Issuance, settlement: &Settlement) -> (Party, Payroll) {
    let worker = &settlement.worker;
    let names = [
        Some(&worker.first_name),
        worker.middle_name.as_ref(),
        Some(&worker.surname),
        worker.second_surname.as_ref(),
    ];
    let workplace = worker.workplace;
    let counterparty = Party {
        name: names
            .into_iter()
            .flatten()
            .map(Text::as_str)
            .collect::<Vec<_>>()
            .join(" "),
        identification_number: worker.identification_number.0.clone(),
        address: worker.address.0.clone(),
        municipality: workplace.municipality.name.to_owned(),
        department: workplace.department.name.to_owned(),
        country: workplace.country.name.to_owned(),
        colombian: workplace.country.id == COLOMBIA,
        ..Party::default()
    };
    let earned = settlement.earnings.accrued_total;
    let deducted = settlement.deductions.deductions_total;
    let payment = &settlement.payment;
    let payroll = Payroll {
        worker: Some(PayrollWorker {
            identification_type: worker.payroll_type_document_identification.name.to_owned(),
            worker_type: worker.type_worker.name.to_owned(),
            worker_subtype: worker.sub_type_worker.name.to_owned(),
            contract_type: worker.type_contract.name.to_owned(),
            code: text(issuance.worker_code.as_ref()),
            salary: worker.salary,
            integral_salary: worker.integral_salary.0,
            high_risk_pension: worker.high_risk_pension.0,
        }),
        payment: Some(PayrollPayment {
            method: payment.payment_method.name.to_owned(),
            bank: text(payment.bank_name.as_ref()),
            account_type: text(payment.account_type.as_ref()),
            account_number: text(payment.account_number.as_ref()),
            dates: settlement
                .payment_dates
                .iter()
                .map(|date| date.payment_date.0.clone())
                .collect(),
        }),
        earnings: earnings(&settlement.earnings),
        deductions: deductions(&settlement.deductions),
        earnings_total: earned,
        deductions_total: deducted,
        net_total: earned - deducted,
        rounding: settlement.rounding,
        ..Payroll::default()
    };
    (counterparty, payroll)
}

fn document(
    issuance: &Issuance,
    counterparty: Party,
    payroll: Payroll,
    context: &PayrollContext,
) -> PrintableDocument {
    let company = context.company;
    let source = company.party();
    let period = &issuance.period;
    PrintableDocument {
        kind: DocumentKind::Payroll,
        prefix: text(issuance.prefix.as_ref()).unwrap_or_default(),
        number: issuance.consecutive.0.clone(),
        date: period.issue_date.0.clone(),
        time: context.time.to_owned(),
        issuer: Issuer {
            company: party(&source, source.liability.name.to_owned()),
            ..Issuer::default()
        },
        counterparty,
        unique_code: context.stamped.code.clone(),
        qr_text: context.stamped.qr.clone(),
        notes: text(issuance.notes.as_ref()),
        head_note: text(context.representation.head_note.as_ref()),
        foot_note: text(context.representation.foot_note.as_ref()),
        payroll: Some(Payroll {
            period: PayrollPeriod {
                payroll_period: issuance.payroll_period.name.to_owned(),
                admission_date: period.admission_date.0.clone(),
                retirement_date: text(period.retirement_date.as_ref()),
                settlement_start_date: period.settlement_start_date.0.clone(),
                settlement_end_date: period.settlement_end_date.0.clone(),
                worked_time: period.worked_time,
            },
            software_provider: SoftwareProvider {
                name: company.name.clone(),
                identification_number: company.identification_number.clone(),
                software: context.software_id.to_owned(),
            },
            ..payroll
        }),
        ..PrintableDocument::default()
    }
}

#[must_use]
pub fn payroll(request: &PayrollRequest, context: &PayrollContext) -> PrintableDocument {
    let (counterparty, payroll) = settled(&request.issuance, &request.settlement);
    document(&request.issuance, counterparty, payroll, context)
}

#[must_use]
pub fn payroll_adjustment(
    request: &AdjustmentRequest,
    context: &PayrollContext,
) -> PrintableDocument {
    let predecessor = &request.predecessor;
    let (note, counterparty, payroll) = match &request.note {
        Note::Replace(settlement) => {
            let (counterparty, payroll) = settled(&request.issuance, settlement);
            ("Reemplazar", counterparty, payroll)
        }
        Note::Delete => ("Eliminar", Party::default(), Payroll::default()),
    };
    let adjustment = PayrollAdjustment {
        note: note.to_owned(),
        number: predecessor.predecessor_number.0.clone(),
        unique_code: predecessor.predecessor_cune.0.clone(),
        issue_date: predecessor.predecessor_issue_date.0.clone(),
    };
    document(
        &request.issuance,
        counterparty,
        Payroll {
            adjustment: Some(adjustment),
            ..payroll
        },
        context,
    )
}
