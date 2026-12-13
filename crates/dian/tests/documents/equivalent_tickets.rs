use dian::unique_code::sha384_hex;
use serde_json::json;

use crate::support::{equivalent_code, equivalent_document, render_equivalent};

const FINAL_CONSUMER_TAX_SCHEME: &str = r#"<cbc:CompanyID schemeAgencyID="195" schemeAgencyName="CO, DIAN (Dirección de Impuestos y Aduanas Nacionales)" schemeID="" schemeName="13">222222222222</cbc:CompanyID>"#;

fn assert_fragments(xml: &str, present: &[&str], absent: &[&str]) {
    for expected in present {
        assert!(xml.contains(expected), "missing {expected}");
    }
    for unexpected in absent {
        assert!(!xml.contains(unexpected), "unexpected {unexpected}");
    }
}

fn nit_buyer() -> serde_json::Value {
    json!({"identification_number": "900765432", "dv": "6", "name": "CLIENTE SAS", "phone": "3104567890", "email": "compras@cliente.com",
        "address": "CALLE 2 # 3-4", "municipality_id": 1, "type_document_identification_id": 6, "type_organization_id": 1,
        "tax_id": 1, "type_liability_id": 7})
}

#[test]
fn cinema_tickets_report_showrooms_and_functions() {
    let mut document = equivalent_document(16);
    document["due_date"] = json!("2025-10-30");
    document["showroom_information"] = json!([{
        "showroom": "Cine Andino", "showroom_address": "Cra 11 # 82-71",
        "data_shows": [
            {"exhibition_room": "Sala 3", "total_chairs": "F10, F11", "name_function": "La película", "select_location": "Preferencial", "date_function": "2025-10-01", "time_function": "20:30"},
            {"exhibition_room": "Sala 4", "total_chairs": "2", "name_function": "Otra película"}
        ]
    }]);
    let xml = render_equivalent(document, "CIN");
    let customer = [
        "<cac:AccountingCustomerParty><cbc:AdditionalAccountID>2</cbc:AdditionalAccountID><cac:Party>",
        r#"<cac:PartyIdentification><cbc:ID schemeName="13">222222222222</cbc:ID></cac:PartyIdentification>"#,
        "<cac:PartyName><cbc:Name>Consumidor Final</cbc:Name></cac:PartyName>",
        "<cac:PartyTaxScheme><cbc:RegistrationName>Consumidor Final</cbc:RegistrationName>",
        FINAL_CONSUMER_TAX_SCHEME,
        "<cbc:TaxLevelCode>R-99-PN</cbc:TaxLevelCode><cac:TaxScheme><cbc:ID>ZZ</cbc:ID><cbc:Name>No aplica</cbc:Name></cac:TaxScheme></cac:PartyTaxScheme>",
        "<cac:Contact><cbc:ElectronicMail>cliente@example.com</cbc:ElectronicMail></cac:Contact></cac:Party></cac:AccountingCustomerParty>",
    ]
    .concat();
    assert_fragments(
        &xml,
        &[
            "<cbc:CustomizationID>10</cbc:CustomizationID><cbc:ProfileID>DIAN 2.1: Boleta de ingreso a cine</cbc:ProfileID>",
            "<cbc:IssueTime>20:00:00-05:00</cbc:IssueTime><cbc:InvoiceTypeCode>25</cbc:InvoiceTypeCode>",
            "<FabricanteSoftware><InformacionDelFabricanteDelSoftware><Name>NombreApellido</Name><Value>Ana Gómez</Value><Name>RazonSocial</Name><Value>SOFTWARE SAS</Value><Name>NombreSoftware</Name><Value>Taquilla Fácil</Value></InformacionDelFabricanteDelSoftware></FabricanteSoftware>",
            "<ShowroomInformation><Showroom>Cine Andino</Showroom><ShowroomAddress>Cra 11 # 82-71</ShowroomAddress><DataShow><ExhibitionRoom>Sala 3</ExhibitionRoom><TotalChairs>F10, F11</TotalChairs><NameFunction>La película</NameFunction><SelectLocation>Preferencial</SelectLocation><DateFunction>2025-10-01</DateFunction><TimeFunction>20:30</TimeFunction></DataShow><DataShow><ExhibitionRoom>Sala 4</ExhibitionRoom><TotalChairs>2</TotalChairs><NameFunction>Otra película</NameFunction></DataShow></ShowroomInformation>",
            &customer,
        ],
        &["sts:InvoiceControl", "cbc:DueDate", "cac:PaymentTerms"],
    );
    let composition = "CIN12025-10-0120:00:00-05:0020000.00013800.00040.00030.0023800.00900123456222222222222123452";
    assert_eq!(equivalent_code(&xml), sha384_hex(composition));
}

#[test]
fn public_show_tickets_carry_producer_and_event_information() {
    let mut document = equivalent_document(17);
    document["public_shows_information"] = json!([{
        "producer_name": "PRODUCTORA SAS", "producer_nit": "901234567", "lep_code": "LEP-123",
        "event_name": "Concierto", "ticket_location": "Platea A-12", "pulep_code": "ABC123", "ticket_type": "Individual",
        "sale_phase": "Preventa", "event_category": "Mayores de edad", "municipality_id": 1,
        "event_location": "Teatro Metropolitano", "date_event": "2025-11-20", "time_event": "19:30:00"
    }, {
        "producer_name": "OTRA SAS", "producer_nit": "901234568", "event_name": "Partido", "ticket_location": "Oriental"
    }]);
    let xml = render_equivalent(document, "ESP");
    assert_fragments(
        &xml,
        &[
            "<cbc:CustomizationID>271</cbc:CustomizationID><cbc:ProfileID>DIAN 2.1: Boleta de ingreso a espectáculos públicos</cbc:ProfileID>",
            "<cbc:InvoiceTypeCode>27</cbc:InvoiceTypeCode>",
            "<PublicShowsInformation><Producer><ProducerName>PRODUCTORA SAS</ProducerName><ProducerNIT>901234567</ProducerNIT><LEPCode>LEP-123</LEPCode></Producer><EventInformation><EventName>Concierto</EventName><TicketLocation>Platea A-12</TicketLocation><PULEPCode>ABC123</PULEPCode><TicketType>Individual</TicketType><SalePhase>Preventa</SalePhase><EventCategory>Mayores de edad</EventCategory><CountrySubentity>Antioquia</CountrySubentity><CountrySubentityCode>05</CountrySubentityCode><CityName>Medellín</CityName><ID>05001</ID><EventLocation>Teatro Metropolitano</EventLocation><DateEvent>2025-11-20</DateEvent><TimeEvent>19:30:00-05:00</TimeEvent></EventInformation></PublicShowsInformation>",
            "<PublicShowsInformation><Producer><ProducerName>OTRA SAS</ProducerName><ProducerNIT>901234568</ProducerNIT></Producer><EventInformation><EventName>Partido</EventName><TicketLocation>Oriental</TicketLocation></EventInformation></PublicShowsInformation>",
            "<cac:InvoiceLine><cbc:ID>1</cbc:ID>",
        ],
        &["sts:InvoiceControl"],
    );
    let composition = "ESP12025-10-0120:00:00-05:0020000.00013800.00040.00030.0023800.00900123456222222222222123452";
    assert_eq!(equivalent_code(&xml), sha384_hex(composition));
}

#[test]
fn ticket_agents_mandate_each_line_to_its_producer() {
    let mut document = equivalent_document(17);
    document["type_operation_id"] = json!(34);
    document["customer"] = nit_buyer();
    document["invoice_lines"][0]["agentparty"] = json!("901234567");
    document["invoice_lines"][0]["agentparty_dv"] = json!("1");
    let xml = render_equivalent(document, "ESP");
    let customer = [
        "<cac:AccountingCustomerParty><cbc:AdditionalAccountID>1</cbc:AdditionalAccountID><cac:Party>",
        r#"<cac:PartyIdentification><cbc:ID schemeName="31" schemeID="6">900765432</cbc:ID></cac:PartyIdentification>"#,
        "<cac:PartyName><cbc:Name>CLIENTE SAS</cbc:Name></cac:PartyName>",
        "<cac:PhysicalLocation><cac:Address><cbc:ID>05001</cbc:ID><cbc:CityName>Medellín</cbc:CityName><cbc:CountrySubentity>Antioquia</cbc:CountrySubentity><cbc:CountrySubentityCode>05</cbc:CountrySubentityCode>",
        "<cac:AddressLine><cbc:Line>CALLE 2 # 3-4</cbc:Line></cac:AddressLine>",
        "<cac:Country><cbc:IdentificationCode>CO</cbc:IdentificationCode>",
        r#"<cbc:Name languageID="es">Colombia</cbc:Name></cac:Country></cac:Address></cac:PhysicalLocation>"#,
        r#"<cac:PartyTaxScheme><cbc:RegistrationName>CLIENTE SAS</cbc:RegistrationName><cbc:CompanyID schemeAgencyID="195" schemeAgencyName="CO, DIAN (Dirección de Impuestos y Aduanas Nacionales)" schemeID="6" schemeName="31">900765432</cbc:CompanyID>"#,
        "<cbc:TaxLevelCode>O-13</cbc:TaxLevelCode><cac:TaxScheme><cbc:ID>01</cbc:ID><cbc:Name>IVA</cbc:Name></cac:TaxScheme></cac:PartyTaxScheme>",
        "<cac:Contact><cbc:Telephone>3104567890</cbc:Telephone><cbc:ElectronicMail>compras@cliente.com</cbc:ElectronicMail></cac:Contact></cac:Party></cac:AccountingCustomerParty>",
    ]
    .concat();
    assert_fragments(
        &xml,
        &[
            "<cbc:CustomizationID>272</cbc:CustomizationID>",
            &customer,
            r#"<cac:InvoiceLine><cbc:ID schemeID="1">1</cbc:ID>"#,
            r#"<cac:InformationContentProviderParty><cac:PowerOfAttorney><cac:AgentParty><cac:PartyIdentification><cbc:ID schemeAgencyID="195" schemeAgencyName="CO, DIAN (Dirección de Impuestos y Aduanas Nacionales)" schemeID="1" schemeName="31">901234567</cbc:ID>"#,
        ],
        &[],
    );
    let composition =
        "ESP12025-10-0120:00:00-05:0020000.00013800.00040.00030.0023800.00900123456900765432123452";
    assert_eq!(equivalent_code(&xml), sha384_hex(composition));
}

#[test]
fn land_passenger_tickets_describe_the_trip_without_buyer_contact() {
    let mut document = equivalent_document(19);
    document["due_date"] = json!("2025-10-01");
    document["customer"]["address"] = json!("Terminal del Norte");
    document["customer"]["municipality_id"] = json!(1);
    document["ticket_information"] = json!({"transport_mode": "Intermunicipal", "transport_id": "ABC123", "transport_mean": "Bus", "origin": "Medellín", "destination": "Bogotá"});
    let xml = render_equivalent(document, "TTR");
    let customer = [
        "<cac:PartyName><cbc:Name>Consumidor Final</cbc:Name></cac:PartyName>",
        "<cac:PhysicalLocation><cac:Address><cbc:ID>05001</cbc:ID>",
        "<cbc:TaxLevelCode>R-99-PN</cbc:TaxLevelCode><cac:TaxScheme><cbc:ID>ZZ</cbc:ID><cbc:Name>No aplica</cbc:Name></cac:TaxScheme></cac:PartyTaxScheme></cac:Party></cac:AccountingCustomerParty>",
    ];
    assert_fragments(
        &xml,
        &[
            "<cbc:CustomizationID>10</cbc:CustomizationID><cbc:ProfileID>DIAN 2.1: Documento Equivalente Tiquete de Transporte Terrestre de Pasajeros</cbc:ProfileID>",
            "<cbc:DueDate>2025-10-01</cbc:DueDate><cbc:InvoiceTypeCode>35</cbc:InvoiceTypeCode>",
            "<InformacionAdicional><InformacionTicket><Name>ModoTransporte</Name><Value>Intermunicipal</Value><Name>IDMediodeTransporte</Name><Value>ABC123</Value><Name>Mediodetransporte</Name><Value>Bus</Value><Name>LugardeOrigen</Name><Value>Medellín</Value><Name>LugardeDestino</Name><Value>Bogotá</Value></InformacionTicket></InformacionAdicional>",
            customer[0],
            customer[1],
            customer[2],
        ],
        &["sts:InvoiceControl", "cac:PaymentTerms"],
    );
    let composition = "TTR12025-10-0120:00:00-05:0020000.00013800.00040.00030.0023800.00900123456222222222222123452";
    assert_eq!(equivalent_code(&xml), sha384_hex(composition));
}

#[test]
fn toll_receipts_report_untaxed_totals_and_a_minimal_payer() {
    let mut document = equivalent_document(20);
    document["due_date"] = json!("2025-10-01");
    document["customer"] = nit_buyer();
    document["tax_totals"] = json!([]);
    document["invoice_lines"][0]["tax_totals"] = json!([]);
    document["legal_monetary_totals"] = json!({"line_extension_amount": "20000.00", "tax_exclusive_amount": "0.00", "tax_inclusive_amount": "20000.00", "payable_amount": "20000.00"});
    let xml = render_equivalent(document, "PJS");
    let payer = [
        "<cac:AccountingCustomerParty><cbc:AdditionalAccountID>1</cbc:AdditionalAccountID><cac:Party>",
        r#"<cac:PartyIdentification><cbc:ID schemeName="31" schemeID="6">900765432</cbc:ID></cac:PartyIdentification>"#,
        "<cac:PartyName><cbc:Name>CLIENTE SAS</cbc:Name></cac:PartyName><cac:PartyTaxScheme><cbc:RegistrationName>CLIENTE SAS</cbc:RegistrationName>",
        r#"<cbc:CompanyID schemeAgencyID="195" schemeAgencyName="CO, DIAN (Dirección de Impuestos y Aduanas Nacionales)" schemeID="6" schemeName="31">900765432</cbc:CompanyID>"#,
        "<cac:TaxScheme><cbc:ID>ZZ</cbc:ID><cbc:Name>No aplica</cbc:Name></cac:TaxScheme></cac:PartyTaxScheme></cac:Party></cac:AccountingCustomerParty>",
    ]
    .concat();
    assert_fragments(
        &xml,
        &[
            "<cbc:CustomizationID>10</cbc:CustomizationID><cbc:ProfileID>DIAN 2.1: Documento Equivalente para el cobro de Peajes</cbc:ProfileID>",
            "<cbc:DueDate>2025-10-01</cbc:DueDate><cbc:InvoiceTypeCode>40</cbc:InvoiceTypeCode>",
            "</FabricanteSoftware></ext:ExtensionContent></ext:UBLExtension></ext:UBLExtensions>",
            &payer,
        ],
        &["sts:InvoiceControl", "cac:TaxTotal"],
    );
    let composition =
        "PJS12025-10-0120:00:00-05:0020000.00010.00040.00030.0020000.00900123456900765432123452";
    assert_eq!(equivalent_code(&xml), sha384_hex(composition));
}

#[test]
fn air_passenger_tickets_classify_charges_and_share_interoperability_data() {
    let mut document = equivalent_document(22);
    document["due_date"] = json!("2025-10-30");
    document["allowance_charges"] = json!([{"charge_indicator": true, "allowance_charge_reason": "Costo administrativo", "amount": "5000.00"}]);
    document["invoice_lines"][0]["allowance_charges"] = json!([{"charge_indicator": false, "discount_id": 4, "allowance_charge_reason": "Promoción", "amount": "1000.00", "base_amount": "20000.00"}]);
    document["interoperability"] = json!({
        "collections": [{"scheme_name": "Número de reserva", "information": [{"name": "Reserva", "value": "XYZ123"}]}],
        "travelers": [{"scheme_name": "Datos del pasajero", "information": [{"name": "Nombreyapellido", "value": "Ana Gómez"}, {"name": "Númerodeldocumentodeidentidad", "value": "1020304050"}]}]
    });
    let xml = render_equivalent(document, "TAE");
    assert_fragments(
        &xml,
        &[
            "<cbc:CustomizationID>10</cbc:CustomizationID><cbc:ProfileID>DIAN 2.1: Documento equivalente – Tiquete o boleto aéreo de pasajeros</cbc:ProfileID>",
            "<cbc:IssueTime>20:00:00-05:00</cbc:IssueTime><cbc:InvoiceTypeCode>50</cbc:InvoiceTypeCode>",
            r#"<cac:AllowanceCharge><cbc:ID schemeName="1">1</cbc:ID><cbc:ChargeIndicator>true</cbc:ChargeIndicator>"#,
            r#"<cac:AllowanceCharge><cbc:ID schemeName="1">1</cbc:ID><cbc:ChargeIndicator>false</cbc:ChargeIndicator><cbc:AllowanceChargeReasonCode>00</cbc:AllowanceChargeReasonCode>"#,
            r#"<Interoperabilidad><Group SchemeName="Tiquete o billete de transporte aéreo de pasajeros"><Collection SchemeName="Número de reserva"><AdditionalInformation><Name>Reserva</Name><Value>XYZ123</Value></AdditionalInformation></Collection><Collectiontraveler schemeName="Datos del pasajero"><AdditionalInformation><Name>Nombreyapellido</Name><Value>Ana Gómez</Value></AdditionalInformation><AdditionalInformation><Name>Númerodeldocumentodeidentidad</Name><Value>1020304050</Value></AdditionalInformation></Collectiontraveler></Group></Interoperabilidad>"#,
            "<cac:Contact><cbc:ElectronicMail>cliente@example.com</cbc:ElectronicMail></cac:Contact></cac:Party></cac:AccountingCustomerParty>",
        ],
        &["sts:InvoiceControl", "cbc:DueDate", "cac:PaymentTerms"],
    );
    let composition = "TAE12025-10-0120:00:00-05:0020000.00013800.00040.00030.0023800.00900123456222222222222123452";
    assert_eq!(equivalent_code(&xml), sha384_hex(composition));
}

#[test]
fn air_passenger_tickets_without_interoperability_carry_only_the_manufacturer_extension() {
    let xml = render_equivalent(equivalent_document(22), "TAE");
    assert!(xml.contains(
        "</FabricanteSoftware></ext:ExtensionContent></ext:UBLExtension></ext:UBLExtensions>"
    ));
    assert!(!xml.contains("Interoperabilidad"));
}
