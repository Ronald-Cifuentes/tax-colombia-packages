use super::*;

fn customer(json: &str) -> Party {
    serde_json::from_str::<Customer>(json)
        .expect("customer")
        .party()
}

#[test]
fn check_digit_follows_the_dian_modulus_eleven_weights() {
    assert_eq!(check_digit("900123456"), Some(8));
    assert_eq!(check_digit(" 800197268 "), Some(4));
    assert_eq!(check_digit("800000008"), Some(0));
    assert_eq!(check_digit("800000001"), Some(1));
    assert_eq!(check_digit("123456789012345"), Some(2));
}

#[test]
fn check_digit_is_absent_for_non_numeric_or_too_long_identifications() {
    for invalid in ["", "AB123", "12-3", "1234567890123456"] {
        assert_eq!(check_digit(invalid), None);
    }
}

#[test]
fn country_and_municipality_resolve_from_names_ignoring_case_and_accents() {
    let foreign = customer(
        r#"{"identification_number": "1", "name": "A", "country_name": "estados unidos", "municipality_name": "Miami"}"#,
    );
    assert_eq!(
        (foreign.country.code, foreign.is_colombian()),
        ("US", false)
    );
    let local = customer(
        r#"{"identification_number": "1", "name": "A", "country_name": "Colombia", "municipality_name": "BOGOTA", "state_name": "bogotá"}"#,
    );
    assert_eq!(local.location.municipality.code, "11001");
    let without_state = customer(
        r#"{"identification_number": "1", "name": "A", "country_id": 46, "municipality_name": "MEDELLÍN"}"#,
    );
    assert_eq!(without_state.location.municipality.code, "05001");
    let in_colombia_by_name = customer(
        r#"{"identification_number": "1", "name": "A", "country_id": 65, "country_name": "Colombia", "municipality_name": "Medellín"}"#,
    );
    assert_eq!(in_colombia_by_name.location.municipality.code, "05001");
}

#[test]
fn municipality_resolves_from_the_facturador_code_before_names() {
    let party = customer(
        r#"{"identification_number": "1", "name": "A", "municipality_id_fact": "12601", "municipality_name": "Cali"}"#,
    );
    assert_eq!(party.location.municipality.name, "Medellín");
    let unknown = customer(
        r#"{"identification_number": "1", "name": "A", "municipality_id_fact": "0", "country_id": 46, "municipality_name": "Zzz"}"#,
    );
    assert_eq!(unknown.location.municipality.code, "76001");
    let foreign = customer(
        r#"{"identification_number": "1", "name": "A", "country_id": 65, "municipality_name": "Medellín"}"#,
    );
    assert_eq!(foreign.location.municipality.code, "76001");
}

#[test]
fn defaults_follow_apidian_relations_and_join_additional_liabilities() {
    let party = customer(
        r#"{"identification_number": "222222222222", "name": "Consumidor final", "type_liability_id": 117, "type_liability_ids": [14, 7, 14]}"#,
    );
    assert!(party.final_consumer());
    assert_eq!(party.identification.code, "13");
    assert_eq!(party.organization.code, "2");
    assert_eq!(party.regime.code, "49");
    assert_eq!(party.language.code, "es");
    assert_eq!(party.liability.code, "R-99-PN");
    assert_eq!(party.liability_code, "O-13;O-23;R-99-PN");
}

fn render(parties: &DocumentParties) -> String {
    crate::ubl::XmlWriter::document("Root", &[], |root| write_document_parties(root, parties))
}

#[test]
fn public_service_customers_report_their_stratum_and_foreign_sellers_their_postal_zone() {
    let company = Company::default().party();
    let establishment = Establishment::default();
    let customer = customer(r#"{"identification_number": "1", "name": "A", "address": "CALLE 1"}"#);
    let public_services = DocumentParties {
        company: &company,
        establishment: &establishment,
        counterparty: &customer,
        role: Counterparty::Customer,
        document_type: document_types::PUBLIC_SERVICES,
        prefix: "SPD",
        economic_activity: None,
        stratum: Some("3"),
        use_type: None,
        customer_account: None,
    };
    assert!(render(&public_services).contains(
        r#"<cac:PhysicalLocation><cbc:LocationTypeCode listID="01">3</cbc:LocationTypeCode>"#
    ));
    let seller = customer_with_postal_zone();
    let support = DocumentParties {
        counterparty: &seller,
        role: Counterparty::Seller,
        document_type: document_types::SUPPORT_DOCUMENT,
        stratum: None,
        ..public_services
    };
    assert!(render(&support).contains("<cbc:ID>00001</cbc:ID><cbc:CityName>Miami</cbc:CityName><cbc:PostalZone>33101</cbc:PostalZone>"));
}

fn customer_with_postal_zone() -> Party {
    customer(
        r#"{"identification_number": "1", "name": "A", "address": "Main St", "country_id": 65, "municipality_name": "Miami", "postal_zone_code": "33101"}"#,
    )
}

#[test]
fn customer_contacts_carry_only_the_channels_the_customer_has() {
    let company = Company::default().party();
    let establishment = Establishment::default();
    let email_customer =
        customer(r#"{"identification_number": "1", "name": "A", "email": "a@example.com"}"#);
    let phone_customer =
        customer(r#"{"identification_number": "1", "name": "A", "phone": "3001234567"}"#);
    let email_only = DocumentParties {
        company: &company,
        establishment: &establishment,
        counterparty: &email_customer,
        role: Counterparty::Customer,
        document_type: 1,
        prefix: "SETP",
        economic_activity: None,
        stratum: None,
        use_type: None,
        customer_account: None,
    };
    let phone_only = DocumentParties {
        counterparty: &phone_customer,
        ..email_only
    };
    assert!(render(&email_only).contains(
        "<cac:Contact><cbc:ElectronicMail>a@example.com</cbc:ElectronicMail></cac:Contact>"
    ));
    assert!(
        render(&phone_only)
            .contains("<cac:Contact><cbc:Telephone>3001234567</cbc:Telephone></cac:Contact>")
    );
}
