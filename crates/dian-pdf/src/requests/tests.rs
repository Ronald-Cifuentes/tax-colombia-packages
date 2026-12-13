use super::*;

fn company() -> Company {
    Company {
        name: "ORACLE TEST SAS".into(),
        email: "oracle@example.com".into(),
        identification_number: "900123456".into(),
        dv: Some("8".into()),
        type_document_identification_id: 6,
        type_organization_id: 1,
        type_regime_id: 1,
        type_liability_id: 14,
        municipality_id: 820,
        country_id: 46,
        language_id: 79,
        tax_id: 1,
        address: "CALLE 1 # 2-3".into(),
        phone: "3001234567".into(),
        ..Company::default()
    }
}

fn resolution() -> Resolution {
    Resolution {
        prefix: "SETP".into(),
        number: "18760000001".into(),
        ..Resolution::default()
    }
}

fn stamped() -> Stamped {
    Stamped {
        xml: String::new(),
        code: "cufe".into(),
        qr: "https://catalogo-vpfe-hab.dian.gov.co/document/searchqr?documentkey=cufe".into(),
    }
}

const HEADER: &str = r#""number": 990000001, "date": "2026-12-11", "notes": "Nota", "idcurrency": 35,
    "actividadeconomica": "4711", "establishment_name": "Sede Norte", "establishment_municipality": 1006,
    "payment_form": {"payment_form_id": 2, "payment_method_id": 30, "payment_due_date": "2027-01-10", "duration_measure": "30"},
    "order_reference": {"id_order": "OC-77", "issue_date_order": "2026-12-01"},
    "allowance_charges": [{"charge_indicator": true, "allowance_charge_reason": "FLETE", "amount": "100.00", "base_amount": "1000.00"}, {"charge_indicator": false}],
    "tax_totals": [{"tax_id": 1, "tax_amount": "19.00", "percent": "19", "taxable_amount": "100.00"}],
    "with_holding_tax_total": [{"tax_id": 6, "tax_name": "RETEFUENTE", "tax_amount": "2.50", "percent": "2.5", "taxable_amount": "100.00"}],
    "customer": {"identification_number": "900765432", "dv": "6", "name": "CLIENTE", "type_liability_id": 14, "type_liability_ids": [7, 14],
        "country_id": 233, "municipality_name": "Miami", "state_name": "Florida", "phone": "555", "address": "Main St"}"#;

const TOTALS: &str = r#"{"line_extension_amount": "100.00", "tax_exclusive_amount": "100.00", "tax_inclusive_amount": "119.00",
    "allowance_total_amount": "0.00", "payable_amount": "116.50"}"#;

const LINES: &str = r#"[{"unit_measure_id": 70, "invoiced_quantity": "2", "line_extension_amount": "100.00", "description": "PRODUCTO",
    "notes": "Nota de linea", "code": "P-1", "type_item_identification_id": 4, "price_amount": "50.00", "base_quantity": "1",
    "allowance_charges": [{"charge_indicator": false, "allowance_charge_reason": "DESCUENTO", "amount": "1.00", "base_amount": "100.00"}, {}],
    "tax_totals": [{"tax_id": 1, "tax_name": "", "tax_amount": "19.00", "percent": "19.00", "taxable_amount": "100.00"}, {"tax_id": 2, "tax_amount": "0"}]},
    {"unit_measure_id": 70, "invoiced_quantity": "1", "line_extension_amount": "0", "description": "OBSEQUIO", "code": "P-2",
    "type_item_identification_id": 4, "price_amount": "0", "base_quantity": "1"}]"#;

fn representation() -> RepresentationRequest {
    serde_json::from_str(
        r#"{"head_note": "Encabezado", "foot_note": "Pie", "ivaresponsable": "Responsable de IVA", "nombretipodocid": "NIT",
        "tarifaica": "9.66", "seze": "2019-2020", "number_account": "123", "seller": {"name": "VENDEDOR"},
        "bank_accounts": [{"description": "Banco", "number": "0001"}], "previous_balance": "10.50", "disable_confirmation_text": false,
        "invoice_lines": [{"lot_code": "L-1", "date_of_due": "2027-12-31", "purchase_order_number": "PO-1"}]}"#,
    )
    .expect("representation")
}

fn context<'a>(
    company: &'a Company,
    resolution: &'a Resolution,
    stamped: &'a Stamped,
    representation: &'a RepresentationRequest,
) -> Context<'a> {
    Context {
        company,
        resolution,
        stamped,
        today: Moment {
            date: "2026-12-12",
            time: "08:00:00",
        },
        template: Template::select(Some(2), None, false),
        representation,
    }
}

#[test]
fn invoices_become_printable_documents_with_every_apidian_view_value() {
    let json = format!(
        r#"{{"type_document_id": 1, {HEADER}, "legal_monetary_totals": {TOTALS}, "invoice_lines": {LINES},
        "deliveryterms": {{"loss_risk_responsibility_code": "FOB", "loss_risk": "Libre a bordo"}},
        "k_supplement": {{"FctConvCop": "4000.50", "MonedaCop": "USD", "destination": "Miami"}}, "calculationrate": "4000", "calculationratedate": "2026-12-11"}}"#
    );
    let request: InvoiceRequest = serde_json::from_str(&json).expect("invoice");
    let (company, resolution, stamped, representation) =
        (company(), resolution(), stamped(), representation());
    let document = invoice(
        &request,
        &context(&company, &resolution, &stamped, &representation),
    );
    assert_eq!(
        (
            document.kind,
            document.prefix.as_str(),
            document.number.as_str()
        ),
        (DocumentKind::Invoice, "SETP", "990000001")
    );
    assert_eq!(
        (document.date.as_str(), document.time.as_str()),
        ("2026-12-11", "08:00:00")
    );
    assert_eq!(
        document.issuer.company.liabilities,
        "Agente de retención en el impuesto sobre las ventas"
    );
    assert_eq!(document.issuer.company.department, "Quindío");
    assert_eq!(
        document.issuer.establishment.municipality.as_deref(),
        Some("Cali")
    );
    assert_eq!(
        document.issuer.establishment.department.as_deref(),
        Some("Valle del Cauca")
    );
    assert_eq!(
        document.issuer.special_economic_zone.as_deref(),
        Some("2019-2020")
    );
    let customer = &document.counterparty;
    assert!(!customer.colombian);
    assert_eq!(
        (customer.municipality.as_str(), customer.department.as_str()),
        ("Miami", "Florida")
    );
    assert_eq!(
        customer.liabilities,
        "Gran contribuyente, Agente de retención en el impuesto sobre las ventas"
    );
    assert_eq!(document.payment_forms[0].form, "Crédito");
    assert_eq!(document.lines[0].taxes[0].name, "IVA");
    assert_eq!(document.lines[0].unit_measure, "Unidad");
    assert_eq!(document.lines[0].lot_code.as_deref(), Some("L-1"));
    assert_eq!(document.lines[1].purchase_order_number, None);
    assert_eq!(document.withholdings[0].name, "RETEFUENTE");
    assert!(document.allowance_charges[0].charge_indicator);
    assert_eq!(document.totals.payable_amount.to_string(), "116.50");
    assert_eq!(
        document.previous_balance.map(|balance| balance.to_string()),
        Some("10.50".into())
    );
    assert_eq!(document.currency.as_deref(), Some("Peso colombiano"));
    assert!(document.point_of_sale.is_none());
    assert!(document.health.is_none());
    assert!(document.payment_confirmation);
    assert_eq!(document.unique_code, "cufe");
    let export = document.export.expect("export");
    assert_eq!(
        (export.exchange_rate.to_string(), export.currency.as_deref()),
        ("4000.50".into(), Some("Dólar estadounidense"))
    );
    assert_eq!(
        export.calculation_rate.map(|rate| rate.to_string()),
        Some("4000".into())
    );
}

#[test]
fn notes_carry_their_billing_reference_and_kind() {
    let reference = r#""billing_reference": {"number": "SETP990000001", "uuid": "cufe-original", "issue_date": "2026-12-01"}"#;
    let credit: CreditNoteRequest = serde_json::from_str(&format!(
        r#"{{"type_document_id": 4, {HEADER}, {reference}, "legal_monetary_totals": {TOTALS}, "credit_note_lines": {LINES},
        "health_fields": {{"invoice_period_start_date": "2026-11-01", "users_info": [{{"provider_code": "760010001", "health_coverage_id": 4}}]}}}}"#
    ))
    .expect("credit note");
    let debit: DebitNoteRequest = serde_json::from_str(&format!(
        r#"{{"type_document_id": 5, {HEADER}, {reference}, "requested_monetary_totals": {TOTALS}, "debit_note_lines": {LINES}}}"#
    ))
    .expect("debit note");
    let (company, resolution, stamped) = (company(), resolution(), stamped());
    let representation = RepresentationRequest::default();
    let context = context(&company, &resolution, &stamped, &representation);
    let credit_note = credit_note(&credit, &context);
    assert_eq!(credit_note.kind, DocumentKind::CreditNote);
    assert_eq!(
        credit_note
            .billing_reference
            .as_ref()
            .map(|reference| reference.unique_code.as_str()),
        Some("cufe-original")
    );
    assert!(credit_note.export.is_none());
    assert!(!credit_note.payment_confirmation);
    let health = credit_note.health.expect("health sector");
    assert_eq!(
        (
            health.period_start_date.as_deref(),
            health.period_end_date.as_deref(),
            health.print_users
        ),
        (Some("2026-11-01"), None, false)
    );
    assert_eq!(
        (
            health.users[0].coverage.as_str(),
            health.users[0].first_name.as_deref()
        ),
        ("Cobertura Poliza SOAT", None)
    );
    let debit_note = debit_note(&debit, &context);
    assert_eq!(debit_note.kind, DocumentKind::DebitNote);
    assert_eq!(debit_note.lines.len(), 2);
    assert!(debit_note.health.is_none());
}

#[test]
fn document_types_map_to_their_printable_kind() {
    let kinds = [
        (1, DocumentKind::Invoice),
        (3, DocumentKind::ContingencyInvoice),
        (4, DocumentKind::CreditNote),
        (5, DocumentKind::DebitNote),
        (11, DocumentKind::SupportDocument),
        (13, DocumentKind::SupportDocumentAdjustment),
        (15, DocumentKind::PointOfSale),
        (25, DocumentKind::EquivalentDebitNote),
        (26, DocumentKind::EquivalentCreditNote),
    ];
    for (type_document_id, expected) in kinds {
        assert_eq!(kind(type_document_id), expected);
    }
    assert!(reference(None).is_none());
}

#[test]
fn invoices_without_delivery_terms_are_not_exports() {
    let json = format!(
        r#"{{"type_document_id": 3, {HEADER}, "legal_monetary_totals": {TOTALS}, "invoice_lines": {LINES}}}"#
    );
    let request: InvoiceRequest = serde_json::from_str(&json).expect("invoice");
    let (company, resolution, stamped) = (company(), resolution(), stamped());
    let representation = RepresentationRequest::default();
    let document = invoice(
        &request,
        &context(&company, &resolution, &stamped, &representation),
    );
    assert_eq!(document.kind, DocumentKind::ContingencyInvoice);
    assert!(document.export.is_none());
}

#[test]
fn health_invoices_carry_the_period_and_the_users_apidian_enterprise_prints() {
    let json = format!(
        r#"{{"type_document_id": 1, {HEADER}, "legal_monetary_totals": {TOTALS}, "invoice_lines": {LINES},
        "health_fields": {{"invoice_period_start_date": "2026-11-01", "invoice_period_end_date": "2026-11-30",
            "health_type_operation_id": 1, "print_users_info_to_pdf": true, "users_info": [
            {{"provider_code": "760010001", "health_contracting_payment_method_id": 4, "health_coverage_id": 1,
            "contract_number": "C-9", "policy_number": "P-1", "identification_number": "1094", "first_name": "ANA",
            "surname": "RUIZ", "health_type_document_identification_id": 1, "autorization_numbers": "A-1",
            "mipres": "M-1", "mipres_delivery": "E-1", "co_payment": "3500.00", "moderating_fee": "1200",
            "shared_payment": "0", "advance_payment": "100.50"}},
            {{"provider_code": "760010002"}}]}}}}"#
    );
    let request: InvoiceRequest = serde_json::from_str(&json).expect("health invoice");
    let representation: RepresentationRequest =
        serde_json::from_str(&json).expect("health annotations");
    let (company, resolution, stamped) = (company(), resolution(), stamped());
    let document = invoice(
        &request,
        &context(&company, &resolution, &stamped, &representation),
    );
    let health = document.health.expect("health sector");
    assert_eq!(
        (
            health.period_start_date.as_deref(),
            health.period_end_date.as_deref(),
            health.print_users
        ),
        (Some("2026-11-01"), Some("2026-11-30"), true)
    );
    assert_eq!(health.users.len(), 2);
    let user = &health.users[0];
    assert_eq!(
        [
            user.provider_code.as_str(),
            user.contracting_payment_method.as_str(),
            user.contract_number.as_str(),
            user.coverage.as_str(),
            user.policy_number.as_str(),
            user.authorization_numbers.as_str(),
            user.mipres.as_str(),
            user.mipres_delivery.as_str(),
        ],
        [
            "760010001",
            "Pago por evento",
            "C-9",
            "Plan de beneficios en salud financiado con UPC",
            "P-1",
            "A-1",
            "M-1",
            "E-1",
        ]
    );
    assert_eq!(
        [
            &user.identification_number,
            &user.first_name,
            &user.middle_name,
            &user.surname,
            &user.second_surname,
            &user.identification_type,
        ]
        .map(Option::as_deref),
        [
            Some("1094"),
            Some("ANA"),
            None,
            Some("RUIZ"),
            None,
            Some("Cédula de ciudadanía"),
        ]
    );
    assert_eq!(
        [
            user.co_payment,
            user.moderating_fee,
            user.shared_payment,
            user.advance_payment,
        ]
        .map(|amount| amount.to_string()),
        ["3500.00", "1200", "0", "100.50"].map(String::from)
    );
    let unannotated = &health.users[1];
    assert_eq!(
        (
            unannotated.provider_code.as_str(),
            unannotated.coverage.as_str(),
            unannotated.identification_type.as_deref(),
            unannotated.co_payment.to_string()
        ),
        ("760010002", "", None, "0".to_owned())
    );
}
