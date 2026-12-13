use super::*;

const PAYROLL: &str = include_str!("../../../tests/fixtures/apidian/payroll.json");
const REPLACEMENT: &str =
    include_str!("../../../tests/fixtures/apidian/payroll-adjust-note-replace.json");
const DELETION: &str =
    include_str!("../../../tests/fixtures/apidian/payroll-adjust-note-delete.json");
const EARNINGS: [&str; 50] = [
    "Sueldo trabajado",
    "Auxilio de transporte",
    "Viáticos de manutención y alojamiento salariales",
    "Viáticos de manutención y alojamiento no salariales",
    "Hora Extra Diurna",
    "Hora Extra Diurna",
    "Hora Extra Nocturna",
    "Hora Recargo Nocturno",
    "Hora Recargo Nocturno",
    "Hora Extra Diurna Dominical y Festivos",
    "Hora Recargo Diurno Dominical y Festivos",
    "Hora Recargo Diurno Dominical y Festivos",
    "Hora Extra Nocturna Dominical y Festivos",
    "Hora Recargo Nocturno Dominical y Festivos",
    "Vacaciones disfrutadas",
    "Vacaciones compensadas",
    "Prima de servicios",
    "Prima de servicios no salarial",
    "Cesantías",
    "Intereses de cesantías",
    "Incapacidad laboral",
    "Incapacidad laboral",
    "Licencia de maternidad o paternidad",
    "Licencia remunerada",
    "Licencia no remunerada",
    "Huelga legal",
    "Bonificación salarial",
    "Bonificación salarial",
    "Bonificación no salarial",
    "Auxilio salarial",
    "Auxilio no salarial",
    "INGRESO POR OTROS CONCEPTOS salarial",
    "INGRESO POR OTROS CONCEPTOS no salarial",
    "Compensación ordinaria",
    "Compensación extraordinaria",
    "Bono EPCTV salarial",
    "Bono EPCTV no salarial",
    "Bono EPCTV de alimentación salarial",
    "Bono EPCTV de alimentación no salarial",
    "Comisión",
    "Comisión",
    "Pago a terceros",
    "Anticipo",
    "Anticipo",
    "Dotación",
    "Apoyo de sostenimiento",
    "Teletrabajo",
    "Bonificación por retiro",
    "Indemnización",
    "Reintegro",
];
const DEDUCTIONS: [&str; 22] = [
    "Salud",
    "Fondo de pensión",
    "Fondo de solidaridad pensional",
    "Fondo de subsistencia",
    "Sindicato",
    "Sanción pública",
    "Sanción privada",
    "Libranza LIBRANZA POR PEDIDO NRO 34256 GRUPO EXITO",
    "Pago a terceros",
    "Pago a terceros",
    "Anticipo",
    "Anticipo",
    "Otra deducción",
    "Pensión voluntaria",
    "Retención en la fuente",
    "Ahorro fomento a la construcción (AFC)",
    "Cooperativa",
    "Embargo fiscal",
    "Plan complementario",
    "Educación",
    "Reintegro",
    "Deuda",
];

fn company() -> Company {
    Company {
        name: "ORACLE TEST SAS".into(),
        identification_number: "900123456".into(),
        dv: Some("8".into()),
        type_liability_id: 14,
        municipality_id: 820,
        ..Company::default()
    }
}

fn rendered(json: &str, adjustment: bool) -> PrintableDocument {
    let company = company();
    let stamped = Stamped {
        xml: String::new(),
        code: "cune".into(),
        qr: "https://catalogo-vpfe-hab.dian.gov.co/document/searchqr?documentkey=cune".into(),
    };
    let representation: RepresentationRequest = serde_json::from_str(json).expect("representation");
    let context = PayrollContext {
        company: &company,
        stamped: &stamped,
        time: "10:15:30",
        software_id: "software",
        representation: &representation,
    };
    if adjustment {
        payroll_adjustment(&serde_json::from_str(json).expect("adjustment"), &context)
    } else {
        payroll(&serde_json::from_str(json).expect("payroll"), &context)
    }
}

fn details(json: &str, adjustment: bool) -> Payroll {
    rendered(json, adjustment).payroll.expect("payroll details")
}

fn labels(concepts: &[PayrollConcept]) -> Vec<&str> {
    concepts
        .iter()
        .map(|concept| concept.concept.as_str())
        .collect()
}

fn same(actual: Amount, expected: &str) -> bool {
    actual.within(expected.parse().expect("amount"), Amount::ZERO)
}

fn same_rate(actual: Option<Amount>, expected: &str) -> bool {
    actual.is_some_and(|rate| same(rate, expected))
}

#[test]
fn payroll_documents_identify_the_document_the_employer_and_the_worker() {
    let document = rendered(PAYROLL, false);
    assert_eq!(document.kind, DocumentKind::Payroll);
    assert_eq!(
        (document.prefix.as_str(), document.number.as_str()),
        ("NI", "100051")
    );
    assert_eq!(
        (document.date.as_str(), document.time.as_str()),
        ("2021-07-28", "10:15:30")
    );
    assert_eq!(document.unique_code, "cune");
    assert!(document.qr_text.ends_with("documentkey=cune"));
    assert_eq!(document.issuer.company.name, "ORACLE TEST SAS");
    assert_eq!(
        document.issuer.company.liabilities,
        "Agente de retención en el impuesto sobre las ventas"
    );
    assert_eq!(
        document.notes.as_deref(),
        Some("PRUEBA DE ENVIO DE NOMINA ELECTRONICA")
    );
    assert!(document.head_note.is_some() && document.foot_note.is_some());
    let worker = &document.counterparty;
    assert_eq!(
        (worker.name.as_str(), worker.identification_number.as_str()),
        ("ELIZABETH CARDONA VILLADA", "41946692")
    );
    let place = (
        worker.municipality.as_str(),
        worker.department.as_str(),
        worker.country.as_str(),
    );
    assert_eq!(place, ("Calarcá", "Quindío", "Colombia"));
    assert!(worker.colombian);
}

#[test]
fn payroll_documents_carry_the_labor_relation_period_and_payment() {
    let payroll = details(PAYROLL, false);
    let labor = payroll.worker.expect("worker details");
    let classification = [
        labor.identification_type,
        labor.worker_type,
        labor.worker_subtype,
        labor.contract_type,
    ];
    assert_eq!(
        classification,
        [
            "Cédula de ciudadanía",
            "Dependiente",
            "No Aplica",
            "Termino Fijo"
        ]
        .map(String::from)
    );
    assert_eq!(labor.code.as_deref(), Some("41946692"));
    assert!(same(labor.salary, "1500000"));
    assert!(!labor.integral_salary && !labor.high_risk_pension);
    let period = payroll.period;
    assert_eq!(
        (
            period.payroll_period.as_str(),
            period.admission_date.as_str()
        ),
        ("Quincenal", "2018-10-10")
    );
    assert!(period.retirement_date.is_none());
    let settlement = (
        period.settlement_start_date.as_str(),
        period.settlement_end_date.as_str(),
    );
    assert_eq!(settlement, ("2021-07-01", "2021-07-31"));
    assert!(same(period.worked_time, "785"));
    let payment = payroll.payment.expect("payment");
    assert_eq!(
        (payment.method.as_str(), payment.bank.as_deref()),
        ("Efectivo", Some("BANCO DAVIVIENDA"))
    );
    assert_eq!(
        (
            payment.account_type.as_deref(),
            payment.account_number.as_deref()
        ),
        (Some("AHORROS"), Some("126070603280"))
    );
    assert_eq!(payment.dates, ["2021-03-10"]);
}

#[test]
fn payroll_documents_carry_concepts_totals_and_the_software_provider() {
    let payroll = details(PAYROLL, false);
    assert_eq!(
        labels(&payroll.earnings),
        ["Sueldo trabajado", "Auxilio de transporte"]
    );
    assert_eq!(payroll.earnings[0].quantity.as_deref(), Some("30"));
    assert!(same(payroll.earnings[0].amount, "750000"));
    assert_eq!(labels(&payroll.deductions), ["Salud", "Fondo de pensión"]);
    assert!(same_rate(payroll.deductions[0].percentage, "4"));
    assert!(same(payroll.earnings_total, "859000"));
    assert!(same(payroll.deductions_total, "120000"));
    assert!(same(payroll.net_total, "739000"));
    assert!(payroll.rounding.is_none() && payroll.adjustment.is_none());
    let provider = payroll.software_provider;
    assert_eq!(
        [
            provider.name,
            provider.identification_number,
            provider.software
        ],
        ["ORACLE TEST SAS", "900123456", "software"].map(String::from)
    );
}

#[test]
fn replacement_notes_reference_the_adjusted_document() {
    let payroll = details(REPLACEMENT, true);
    let adjustment = payroll.adjustment.expect("adjustment");
    assert_eq!(
        (
            adjustment.note.as_str(),
            adjustment.number.as_str(),
            adjustment.issue_date.as_str()
        ),
        ("Reemplazar", "1", "2021-07-28")
    );
    assert!(adjustment.unique_code.starts_with("df06457cc644"));
    assert!(payroll.net_total.within(
        payroll.earnings_total - payroll.deductions_total,
        Amount::ZERO
    ));
}

#[test]
fn replacement_notes_spell_every_earning_concept_of_the_technical_annex() {
    let earnings = details(REPLACEMENT, true).earnings;
    assert_eq!(labels(&earnings), EARNINGS);
    let overtime = &earnings[4];
    assert_eq!(overtime.quantity.as_deref(), Some("1"));
    assert!(same_rate(overtime.percentage, "25"));
    assert!(same(overtime.amount, "7812.50"));
    assert!(same_rate(earnings[19].percentage, "12"));
    assert!(same(earnings[19].amount, "180000"));
    assert_eq!(earnings[24].quantity.as_deref(), Some("5"));
    assert!(earnings[24].amount.is_zero());
}

#[test]
fn replacement_notes_spell_every_deduction_concept_of_the_technical_annex() {
    let deductions = details(REPLACEMENT, true).deductions;
    assert_eq!(labels(&deductions), DEDUCTIONS);
    assert!(same_rate(deductions[4].percentage, "2"));
}

#[test]
fn deletion_notes_leave_out_the_worker_and_the_settled_values() {
    let document = rendered(DELETION, true);
    assert_eq!(document.counterparty.name, "");
    let payroll = document.payroll.expect("payroll details");
    assert!(payroll.worker.is_none() && payroll.payment.is_none());
    assert!(payroll.earnings.is_empty() && payroll.deductions.is_empty());
    assert_eq!(payroll.adjustment.expect("adjustment").note, "Eliminar");
    assert_eq!(payroll.period.settlement_end_date, "2021-07-15");
}
