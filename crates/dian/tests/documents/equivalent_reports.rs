use dian::unique_code::sha384_hex;
use serde_json::json;

use crate::support::{equivalent_code, equivalent_document, render_equivalent};

#[test]
fn games_daily_reports_are_issued_to_dian_with_establishment_information() {
    let mut document = equivalent_document(18);
    document["customer"] = json!({"identification_number": "800197268", "name": "DIAN"});
    document["establishment_information"] = json!({
        "establishment_address": "Calle 10 # 20-30", "money_deposit": "500000.00",
        "games": [{"type_of_game": "Mesa", "game_type_total": "4"}, {"type_of_game": "Bingo", "game_type_total": "1"}],
        "machine_credits": [{"game_machine_serial": "MAQ-001", "credit_value": "15000.00"}]
    });
    let xml = render_equivalent(document, "JUE");
    let customer = [
        "<cac:AccountingCustomerParty><cac:Party><cac:PartyTaxScheme>",
        "<cbc:RegistrationName>Unidad Administrativa Especial Dirección de Impuestos y Aduanas Nacionales</cbc:RegistrationName>",
        r#"<cbc:CompanyID schemeAgencyID="195" schemeAgencyName="CO, DIAN (Dirección de Impuestos y Aduanas Nacionales)" schemeID="4" schemeName="31">800197268</cbc:CompanyID>"#,
        "<cac:TaxScheme><cbc:ID>ZZ</cbc:ID><cbc:Name>No aplica</cbc:Name></cac:TaxScheme></cac:PartyTaxScheme></cac:Party></cac:AccountingCustomerParty>",
    ]
    .concat();
    for expected in [
        "<cbc:CustomizationID>321</cbc:CustomizationID><cbc:ProfileID>DIAN 2.1: Documento en juegos localizados y no localizados - relación diaria de control de ventas</cbc:ProfileID>",
        "<cbc:InvoiceTypeCode>32</cbc:InvoiceTypeCode>",
        r#"<InfoEstablishment><InfoPoint><EstablishmentAddress>Calle 10 # 20-30</EstablishmentAddress><MoneyDeposit>500000.00</MoneyDeposit></InfoPoint><GameInformation><TypeOfGame>Mesa</TypeOfGame><GameTypeTotal>4</GameTypeTotal><TypeOfGame>Bingo</TypeOfGame><GameTypeTotal>1</GameTypeTotal></GameInformation><CreditValueOfTheMachine><GameMachineSerial>MAQ-001</GameMachineSerial><CreditValue currencyID="COP">15000.00</CreditValue></CreditValueOfTheMachine></InfoEstablishment>"#,
        &customer,
    ] {
        assert!(xml.contains(expected), "missing {expected}");
    }
    assert!(!xml.contains("sts:InvoiceControl"));
    let composition =
        "JUE12025-10-0120:00:00-05:0020000.00013800.00040.00030.0023800.00900123456800197268123452";
    assert_eq!(equivalent_code(&xml), sha384_hex(composition));
}

#[test]
fn final_games_reports_use_the_final_daily_report_operation() {
    let mut document = equivalent_document(18);
    document["type_operation_id"] = json!(38);
    let xml = render_equivalent(document, "JUE");
    assert!(xml.contains("<cbc:CustomizationID>322</cbc:CustomizationID>"));
}

#[test]
fn financial_statements_carry_only_the_mandatory_extensions() {
    let mut document = equivalent_document(21);
    document["due_date"] = json!("2025-10-30");
    let xml = render_equivalent(document, "EXT");
    for expected in [
        "<cbc:CustomizationID>10</cbc:CustomizationID><cbc:ProfileID>DIAN 2.1: Extracto</cbc:ProfileID>",
        "<cbc:IssueTime>20:00:00-05:00</cbc:IssueTime><cbc:InvoiceTypeCode>45</cbc:InvoiceTypeCode>",
        "</FabricanteSoftware></ext:ExtensionContent></ext:UBLExtension></ext:UBLExtensions>",
        "<cbc:TaxLevelCode>R-99-PN</cbc:TaxLevelCode><cac:TaxScheme><cbc:ID>ZZ</cbc:ID><cbc:Name>No aplica</cbc:Name></cac:TaxScheme></cac:PartyTaxScheme><cac:Contact><cbc:ElectronicMail>cliente@example.com</cbc:ElectronicMail></cac:Contact>",
    ] {
        assert!(xml.contains(expected), "missing {expected}");
    }
    assert!(!xml.contains("cbc:DueDate"));
    assert_eq!(xml.matches("<ext:UBLExtension>").count(), 3);
    let composition = "EXT12025-10-0120:00:00-05:0020000.00013800.00040.00030.0023800.00900123456222222222222123452";
    assert_eq!(equivalent_code(&xml), sha384_hex(composition));
}

#[test]
fn securities_settlements_report_the_operation_amounts() {
    let mut document = equivalent_document(23);
    document["settlement_information"] = json!({
        "consecutive": "OP-77", "fulfillment_date": "2025-10-03", "nominal_quantity": "1000",
        "total_assignment_price": "980000.00", "yield_amount": "2000.00", "value": "982000.00", "commission_percentage": "0.25"
    });
    let xml = render_equivalent(document, "BLS");
    for expected in [
        "<cbc:CustomizationID>551</cbc:CustomizationID><cbc:ProfileID>DIAN 2.1: Comprobante de liquidación de operaciones expedido por Bolsa de Valores y operaciones de la bolsa agropecuaria y de otros commodities</cbc:ProfileID>",
        "<cbc:InvoiceTypeCode>55</cbc:InvoiceTypeCode>",
        r#"<CustomTagGeneral><Group><AdditionalCollection schemeName="Información adicional del documento"><Name>Consecutivo</Name><Value>OP-77</Value><Name>Fecha de cumplimiento</Name><Value>2025-10-03</Value></AdditionalCollection><CollectionTotal schemeName="Monto de liquidación de la operación"><Name>Cantidad nominal</Name><Value>1000</Value><Name>precio cesión total</Name><Value>980000.00</Value><Name>montoderendimientos</Name><Value>2000.00</Value><Name>Valor</Name><Value>982000.00</Value><Name>Porcentaje de la comisión</Name><Value>0.25</Value></CollectionTotal></Group></CustomTagGeneral>"#,
    ] {
        assert!(xml.contains(expected), "missing {expected}");
    }
    assert!(!xml.contains("precio de registro"));
    let composition = "BLS12025-10-0120:00:00-05:0020000.00013800.00040.00030.0023800.00900123456222222222222123452";
    assert_eq!(equivalent_code(&xml), sha384_hex(composition));
}

#[test]
fn agricultural_exchange_settlements_use_their_own_operation() {
    let mut document = equivalent_document(23);
    document["type_operation_id"] = json!(40);
    document["settlement_information"] = json!({"registration_price": "15000.00"});
    let xml = render_equivalent(document, "BLS");
    assert!(xml.contains("<cbc:CustomizationID>552</cbc:CustomizationID>"));
    assert!(xml.contains("<Name>precio de registro</Name><Value>15000.00</Value>"));
}
