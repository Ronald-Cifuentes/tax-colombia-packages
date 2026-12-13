use super::*;

#[test]
fn every_catalog_loads_all_rows_of_the_apidian_database() {
    let sizes = [
        countries().iter().count(),
        credit_note_discrepancy_responses().iter().count(),
        credit_note_discrepancy_responses_sd().iter().count(),
        debit_note_discrepancy_responses().iter().count(),
        departments().iter().count(),
        discounts().iter().count(),
        equivalent_credit_note_discrepancy_responses()
            .iter()
            .count(),
        event_operations().iter().count(),
        events().iter().count(),
        health_contracting_payment_methods().iter().count(),
        health_coverages().iter().count(),
        health_invoice_without_contracts().iter().count(),
        health_type_document_identifications().iter().count(),
        health_type_operations().iter().count(),
        incoterms().iter().count(),
        languages().iter().count(),
        mandatary_types().iter().count(),
        mandator_types().iter().count(),
        municipalities().iter().count(),
        payment_forms().iter().count(),
        payment_methods().iter().count(),
        prepaid_payment_types().iter().count(),
        reference_prices().iter().count(),
        taxes().iter().count(),
        type_currencies().iter().count(),
        type_discounts().iter().count(),
        type_document_identifications().iter().count(),
        type_documents().iter().count(),
        type_environments().iter().count(),
        type_generation_transmitions().iter().count(),
        type_item_identifications().iter().count(),
        type_liabilities().iter().count(),
        type_operations().iter().count(),
        type_organizations().iter().count(),
        type_regimes().iter().count(),
        type_rejections().iter().count(),
        type_spds().iter().count(),
        type_uses().iter().count(),
        unit_measures().iter().count(),
    ];
    assert_eq!(
        sizes,
        [
            249, 6, 5, 4, 33, 12, 5, 36, 24, 4, 20, 9, 13, 7, 12, 370, 4, 4, 1122, 2, 77, 5, 3, 23,
            179, 4, 12, 26, 2, 2, 4, 5, 34, 2, 2, 4, 8, 4, 1093
        ]
    );
}

#[test]
fn rows_expose_every_apidian_column() {
    assert_eq!(
        municipalities().get(1),
        Some(&Municipality {
            id: 1,
            department_id: 2,
            name: "Medellín",
            code: "05001",
            facturador_code: "12601"
        })
    );
    assert_eq!(
        departments()
            .get(2)
            .map(|department| (department.country_id, department.code)),
        Some((46, "05"))
    );
    assert_eq!(
        taxes().get(15).map(|tax| (tax.name, tax.code)),
        Some(("No aplica", "ZZ"))
    );
    assert_eq!(
        taxes().get(1).map(|tax| tax.description),
        Some("Impuesto sobre la Ventas")
    );
    assert_eq!(
        type_documents().get(11),
        Some(&DocumentType {
            id: 11,
            name: "Documento Soporte Electrónico",
            code: "05",
            algorithm: "CUDS-SHA384",
            prefix: "dse"
        })
    );
    assert_eq!(
        type_document_identifications().get(6),
        Some(&IdentificationType {
            id: 6,
            name: "NIT",
            code: "31",
            rips_code: "NI"
        })
    );
    assert_eq!(
        type_item_identifications()
            .get(4)
            .map(|kind| (kind.code, kind.agency_code)),
        Some(("999", ""))
    );
    assert_eq!(unit_measures().get(70).map(|unit| unit.code), Some("94"));
    assert_eq!(
        event_operations().get(6),
        Some(&EventOperation {
            id: 6,
            event_id: 10,
            name: "Endoso con responsabilidad del endosante",
            code: "371"
        })
    );
    assert_eq!(
        events().get(10).map(|event| (event.code, event.name)),
        Some(("037", "Endoso en propiedad"))
    );
    assert_eq!(
        mandator_types().get(1).map(|kind| (kind.code, kind.name)),
        Some(("Mandante-FE", "Mandante Facturador Electrónico"))
    );
    assert_eq!(
        mandatary_types().get(3).map(|kind| (kind.code, kind.name)),
        Some(("M-PT", "Mandatario Proveedor Tecnológico"))
    );
    assert_eq!(countries().get(999), None);
}

#[test]
fn malformed_rows_are_rejected() {
    assert_eq!(Code::parse(&["x", "name", "code"]), None);
    assert_eq!(Code::parse(&["1", "name"]), None);
    assert_eq!(Department::parse(&["1", "x", "name", "code"]), None);
    assert_eq!(Department::parse(&["x", "1", "name", "code"]), None);
    assert_eq!(Department::parse(&["1"]), None);
    assert_eq!(EventOperation::parse(&["x", "8", "name", "035"]), None);
    assert_eq!(EventOperation::parse(&["1", "x", "name", "035"]), None);
    assert_eq!(EventOperation::parse(&["1", "8", "name"]), None);
    assert_eq!(Municipality::parse(&["x", "2", "name", "code", "1"]), None);
    assert_eq!(Municipality::parse(&["1", "x", "name", "code", "1"]), None);
    assert_eq!(Municipality::parse(&["1", "2", "name", "code"]), None);
    assert_eq!(Tax::parse(&["x", "name", "description", "code"]), None);
    assert_eq!(Tax::parse(&["1", "name"]), None);
    assert_eq!(
        IdentificationType::parse(&["x", "name", "code", "rips"]),
        None
    );
    assert_eq!(IdentificationType::parse(&["1", "name"]), None);
    assert_eq!(
        DocumentType::parse(&["x", "name", "code", "algorithm", "prefix"]),
        None
    );
    assert_eq!(DocumentType::parse(&["1", "name"]), None);
    assert_eq!(
        ItemIdentificationType::parse(&["x", "name", "code", "agency"]),
        None
    );
    assert_eq!(ItemIdentificationType::parse(&["1", "name"]), None);
}

#[test]
fn loading_skips_header_and_unparseable_lines() {
    let catalog: Catalog<Code> = Catalog::load("id\tname\tcode\n2\tb\tB\nbroken\n1\ta\tA\n");
    assert_eq!(catalog.iter().map(|row| row.id).collect::<Vec<_>>(), [1, 2]);
}
