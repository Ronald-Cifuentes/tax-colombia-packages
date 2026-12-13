use dian::unique_code::sha384_hex;
use serde_json::{Value, json};

use crate::support::{equivalent_code, equivalent_document, render_equivalent};

fn public_services_bill() -> Value {
    let mut document = equivalent_document(24);
    document["due_date"] = json!("2025-10-25");
    document["tax_point_date"] = json!("2025-10-20");
    document["payment_reference"] = json!("REF-987654");
    document["invoice_period"] = json!({"start_date": "2025-09-01", "end_date": "2025-09-30"});
    document["stratum_id"] = json!("3");
    document["type_use_id"] = json!(2);
    document["contract_number"] = json!("CT-0001");
    document["customer"]["address"] = json!("CALLE 5 # 6-7");
    document["customer"]["municipality_id"] = json!(1);
    document["allowance_charges"] = json!([{"charge_indicator": false, "allowance_charge_reason": "Subsidio", "amount": "1000.00"}]);
    document["legal_monetary_totals"] = json!({"line_extension_amount": "20000.00", "tax_exclusive_amount": "20000.00", "tax_inclusive_amount": "23800.00", "allowance_total_amount": "1000.00", "payable_amount": "22800.00"});
    document["public_services"] = json!([energy_service(), {
        "type_spd_id": 1, "extension_agency_name": "EMPRESA SPD SA ESP", "extension_reason": "ASEO SAS ESP", "contract": "AS-77",
        "sender_party": {"identification_number": "900555444", "name": "ASEO SAS ESP"},
        "subscriber_parties": [{"name": "Ana Gómez"}]
    }]);
    document
}

fn energy_service() -> Value {
    let kilowatts = |quantity: &str| json!({"quantity": quantity, "unit_measure_id": 797});
    let days = |quantity: &str| json!({"quantity": quantity, "unit_measure_id": 606});
    let tons = |quantity: &str| json!({"quantity": quantity, "unit_measure_id": 1032});
    json!({
        "type_spd_id": 7, "extension_agency_name": "EMPRESA SPD SA ESP", "extension_reason": "EMPRESA SPD SA ESP",
        "contract": "CT-0001", "issue_date": "2020-01-15", "notes": ["Servicio de energía"],
        "subscriber_parties": [{"name": "Ana Gómez", "electronic_mail": "ana@example.com", "postal_addresses": [{"street_name": "CALLE 5 # 6-7",
            "additional_street_name": "Apto 101", "city_name": "Medellín", "country_subentity": "Antioquia", "residential_stratum": "3"}]}],
        "subscriber_consumptions": [{"duration_of_the_billing_cycle": "1", "unit_of_time": "1", "notes": ["Ciclo mensual"], "consumption_sections": [{
            "partial_consumptions": [{
                "total_metered_quantity": kilowatts("150"), "consumption_payable_amount": "20000.00",
                "consumption_price": {"quantity": kilowatts("150"), "partial_line_extension_amount": "21000.00"},
                "credits": [{"reason": "Subsidio", "amount": "1500.00"}], "debits": [{"reason": "Cargo fijo", "amount": "500.00"}],
                "unstructured_prices": [{"price_amount": "140.00", "base_quantity": kilowatts("1")}],
                "utility_meters": [{"meter_number": "MED-123", "meter_reading": {"previous_meter_reading_date": "2025-09-01", "previous_meter_quantity": kilowatts("1000"),
                    "latest_meter_reading_date": "2025-09-30", "latest_meter_quantity": kilowatts("1150"), "meter_reading_method": "Lectura directa", "duration_measure": days("30")}}]
            }],
            "consumption_histories": [{"previous_payments": ["19500.00"],
                "consumed_months": [{"total_invoiced_quantity": kilowatts("140"), "period": {"start_date": "2025-08-01", "end_date": "2025-08-31", "duration_measure": days("31"), "period_payable_amount": "19500.00"}}],
                "consumption_averages": [{"consumption_average": days("145"), "duration_measure_average": days("30")}]}],
            "quantity_wastes": [{
                "history_wastes": [{"total_invoiced_quantity": tons("0.12"), "periods": [{"scheme_name": "Usable", "start_date": "2025-09-01", "end_date": "2025-09-30"}]}],
                "period_wastes": [{"ordinary_unusable": tons("0.05"), "sweeping_cleaning": tons("0.01"), "cleaning_urban": tons("0.02"), "useless": tons("0.03")}]
            }],
            "sub_invoice_lines": [{"id": "AC-1", "item": {"bs_name": "Financiación nevera", "description": "Acuerdo de pago"},
                "payment_terms": {"installments_to_pay": "12", "installments_paid": "3", "interest_rate": "1.5"},
                "balance": {"pending_payment": "900000.00", "transactions": [{"description": "Cuota 4", "credit_line_amount": "100000.00"}],
                    "adjustment": {"credit": "0.00", "debit": "1500.00"}}}]
        }]}]
    })
}

fn assert_fragments(xml: &str, fragments: &[&str]) {
    for expected in fragments {
        assert!(xml.contains(expected), "missing {expected}");
    }
}

#[test]
fn public_service_bills_report_the_billing_period_and_the_subscriber_property() {
    let xml = render_equivalent(public_services_bill(), "SRV");
    assert_fragments(
        &xml,
        &[
            "<cbc:CustomizationID>601</cbc:CustomizationID><cbc:ProfileID>DIAN 2.1: Documento Equivalente SPD</cbc:ProfileID>",
            "<cbc:DueDate>2025-10-25</cbc:DueDate><cbc:InvoiceTypeCode>60</cbc:InvoiceTypeCode><cbc:TaxPointDate>2025-10-20</cbc:TaxPointDate><cbc:DocumentCurrencyCode>COP</cbc:DocumentCurrencyCode><cbc:AccountingCostCode>REF-987654</cbc:AccountingCostCode><cbc:LineCountNumeric>1</cbc:LineCountNumeric><cac:InvoicePeriod><cbc:StartDate>2025-09-01</cbc:StartDate><cbc:EndDate>2025-09-30</cbc:EndDate></cac:InvoicePeriod>",
            "<cac:AccountingSupplierParty><cbc:AdditionalAccountID>1</cbc:AdditionalAccountID>",
            "<cac:AccountingCustomerParty><cbc:CustomerAssignedAccountID>CT-0001</cbc:CustomerAssignedAccountID><cbc:AdditionalAccountID>2</cbc:AdditionalAccountID>",
            r#"<cac:PhysicalLocation><cbc:LocationTypeCode listID="02">3</cbc:LocationTypeCode><cac:Address><cbc:ID>05001</cbc:ID>"#,
            r#"<cac:AllowanceCharge><cbc:ID schemeName="1">1</cbc:ID><cbc:ChargeIndicator>false</cbc:ChargeIndicator>"#,
            "<cbc:AccountingCostCode>1</cbc:AccountingCostCode>",
            "<cbc:PackSizeNumeric>0</cbc:PackSizeNumeric><cac:SellersItemIdentification><cbc:ID>BOL</cbc:ID>",
        ],
    );
    assert!(!xml.contains("sts:InvoiceControl"));
    assert!(!xml.contains("cac:PaymentTerms"));
    assert_eq!(xml.matches("<cbc:CustomerAssignedAccountID>").count(), 1);
    let composition = "SRV12025-10-0120:00:00-05:0020000.00013800.00040.00030.0022800.00900123456222222222222123452";
    assert_eq!(equivalent_code(&xml), sha384_hex(composition));
}

#[test]
fn public_service_extensions_detail_each_service_and_its_consumption() {
    let xml = render_equivalent(public_services_bill(), "SRV");
    assert_fragments(
        &xml,
        &[
            r#"<ext:UBLExtension><cbc:ID schemeID="SPD">1</cbc:ID><cbc:Name>Energía</cbc:Name><ext:ExtensionAgencyName>EMPRESA SPD SA ESP</ext:ExtensionAgencyName><ext:ExtensionReason>EMPRESA SPD SA ESP</ext:ExtensionReason><ext:ExtensionContent><SERVICES_SPD><ID schemeName="Contrato">CT-0001</ID><IssueDate>2020-01-15</IssueDate><Note>Servicio de energía</Note>"#,
            "<SubscriberParty><PartyName><Name>Ana Gómez</Name></PartyName><PostalAddress><StreetName>CALLE 5 # 6-7</StreetName><AdditionalStreetName>Apto 101</AdditionalStreetName><CityName>Medellín</CityName><CountrySubentity>Antioquia</CountrySubentity><Country>Colombia</Country><ResidentialStratum>3</ResidentialStratum></PostalAddress><ElectronicMail>ana@example.com</ElectronicMail></SubscriberParty>",
            r#"<SubscriberConsumption><DurationOfTheBillingCycle unitOfTime="1">1</DurationOfTheBillingCycle><Note>Ciclo mensual</Note><ConsumptionSection><SPDDebitsForPartialConsumption><SPDDebitForPartialConsumption><TotalMeteredQuantity unitCode="KWH">150</TotalMeteredQuantity><ConsumptionPayableAmount currencyID="COP">20000.00</ConsumptionPayableAmount><Consumptionprice><Quantity unitCode="KWH">150</Quantity><PartialLineExtensionAmount currencyID="COP">21000.00</PartialLineExtensionAmount></Consumptionprice>"#,
            r#"<DescuentosCreditoAlItem><DescuentoCreditoAlItem><ID>1</ID><AllowanceReason>Subsidio</AllowanceReason><Amount currencyID="COP">1500.00</Amount></DescuentoCreditoAlItem></DescuentosCreditoAlItem><CargosDebitoAlItem><CargoDebitoAlItem><ID>1</ID><ChargeReason>Cargo fijo</ChargeReason><Amount currencyID="COP">500.00</Amount></CargoDebitoAlItem></CargosDebitoAlItem>"#,
            r#"<UnstructuredPrice><PriceAmount currencyID="COP">140.00</PriceAmount><BaseQuantity unitCode="KWH">1</BaseQuantity></UnstructuredPrice>"#,
            r#"<UtilityMeter><MeterNumber>MED-123</MeterNumber><MeterReading><PreviousMeterReadingDate>2025-09-01</PreviousMeterReadingDate><PreviousMeterQuantity unitCode="KWH">1000</PreviousMeterQuantity><LatestMeterReadingDate>2025-09-30</LatestMeterReadingDate><LatestMeterQuantity unitCode="KWH">1150</LatestMeterQuantity><MeterReadingMethod>Lectura directa</MeterReadingMethod><DurationMeasure unitCode="DAY">30</DurationMeasure></MeterReading></UtilityMeter></SPDDebitForPartialConsumption></SPDDebitsForPartialConsumption>"#,
            r#"<ConsumptionHistory><PreviousPayment currencyID="COP">19500.00</PreviousPayment><Consummonth><TotalInvoicedQuantity unitCode="KWH">140</TotalInvoicedQuantity><Period><StartDate>2025-08-01</StartDate><EndDate>2025-08-31</EndDate><DurationMeasure unitCode="DAY">31</DurationMeasure><PeriodPayableAmount currencyID="COP">19500.00</PeriodPayableAmount></Period></Consummonth><ConsumAverages><ConsumptionAverage unitCode="DAY">145</ConsumptionAverage><DurationMeasureAverage unitCode="DAY">30</DurationMeasureAverage></ConsumAverages></ConsumptionHistory>"#,
            r#"<QuantityWaste><HistoryWaste><TotalInvoicedQuantity unitCode="TNE">0.12</TotalInvoicedQuantity><Period schemeName="Usable"><StartDate>2025-09-01</StartDate><EndDate>2025-09-30</EndDate></Period></HistoryWaste><PeriodWaste><OrdinaryUnusable unitCode="TNE">0.05</OrdinaryUnusable><SweepingCleaning unitCode="TNE">0.01</SweepingCleaning><CleaningUrban unitCode="TNE">0.02</CleaningUrban><useless unitCode="TNE">0.03</useless></PeriodWaste></QuantityWaste>"#,
            r#"<SubInvoiceLines><SubInvoiceLine><ID>AC-1</ID><ItemBienServicio><BSName>Financiación nevera</BSName><Description>Acuerdo de pago</Description></ItemBienServicio><SubscriberPaymentsTerms><Termino concepto="cuotasAPagar">12</Termino><Termino concepto="cuotasPagadas">3</Termino><InterestRate><cbc:Percent>1.5</cbc:Percent></InterestRate></SubscriberPaymentsTerms><Balance><pendingpayment><DebitLineAmount currencyID="COP">900000.00</DebitLineAmount></pendingpayment><Transactions><Transaction><TransactionDescription>Cuota 4</TransactionDescription><CreditLineAmount currencyID="COP">100000.00</CreditLineAmount></Transaction></Transactions><AdjustmentAccounting><DescuentoCreditoAlItem currencyID="COP">0.00</DescuentoCreditoAlItem><CargoDebitoAlItem currencyID="COP">1500.00</CargoDebitoAlItem></AdjustmentAccounting></Balance></SubInvoiceLine></SubInvoiceLines></ConsumptionSection></SubscriberConsumption></SERVICES_SPD></ext:ExtensionContent></ext:UBLExtension>"#,
            r#"<ext:UBLExtension><cbc:ID schemeID="SPD">2</cbc:ID><cbc:Name>Residuos</cbc:Name><ext:ExtensionAgencyName>EMPRESA SPD SA ESP</ext:ExtensionAgencyName><ext:ExtensionReason>ASEO SAS ESP</ext:ExtensionReason><ext:ExtensionContent><OTHERCOMPANY_SPD><ID schemeName="Contrato">AS-77</ID><SenderParty><PartyIdentification><ID schemeName="31" schemeID="3">900555444</ID></PartyIdentification><PartyName><Name>ASEO SAS ESP</Name></PartyName></SenderParty><SubscriberParty><PartyName><Name>Ana Gómez</Name></PartyName></SubscriberParty></OTHERCOMPANY_SPD></ext:ExtensionContent></ext:UBLExtension>"#,
        ],
    );
}

#[test]
fn on_site_public_service_bills_use_the_on_site_profile() {
    let mut document = equivalent_document(24);
    document["type_operation_id"] = json!(29);
    document["customer"]["address"] = json!("CALLE 5 # 6-7");
    let xml = render_equivalent(document, "SRV");
    assert_fragments(
        &xml,
        &[
            "<cbc:CustomizationID>602</cbc:CustomizationID><cbc:ProfileID>DIAN 2.1: Documento Equivalente SPD – ON SITE</cbc:ProfileID>",
            r#"<cac:PhysicalLocation><cbc:LocationTypeCode listID="01"></cbc:LocationTypeCode>"#,
        ],
    );
    assert!(!xml.contains("cbc:CustomerAssignedAccountID"));
    assert!(!xml.contains("cbc:TaxPointDate"));
}

#[test]
fn public_service_extensions_omit_the_groups_a_service_does_not_report() {
    let mut document = equivalent_document(24);
    document["public_services"] = json!([{
        "subscriber_parties": [{"postal_addresses": [{}]}],
        "subscriber_consumptions": [{"consumption_sections": [
            {
                "partial_consumptions": [{"utility_meters": [{}]}],
                "consumption_histories": [{"consumed_months": [{}]}],
                "sub_invoice_lines": [{}, {"payment_terms": {}, "balance": {}}]
            },
            {}
        ]}]
    }]);
    let xml = render_equivalent(document, "SRV");
    let service = [
        r#"<ext:UBLExtension><cbc:ID schemeID="SPD">1</cbc:ID><cbc:Name></cbc:Name><ext:ExtensionAgencyName></ext:ExtensionAgencyName><ext:ExtensionReason></ext:ExtensionReason>"#,
        "<ext:ExtensionContent><SERVICES_SPD><SubscriberParty><PostalAddress><Country>Colombia</Country></PostalAddress></SubscriberParty>",
        "<SubscriberConsumption><ConsumptionSection><SPDDebitsForPartialConsumption><SPDDebitForPartialConsumption><UtilityMeter></UtilityMeter></SPDDebitForPartialConsumption></SPDDebitsForPartialConsumption>",
        "<ConsumptionHistory><Consummonth></Consummonth></ConsumptionHistory>",
        "<SubInvoiceLines><SubInvoiceLine></SubInvoiceLine><SubInvoiceLine><SubscriberPaymentsTerms></SubscriberPaymentsTerms><Balance></Balance></SubInvoiceLine></SubInvoiceLines></ConsumptionSection>",
        "<ConsumptionSection></ConsumptionSection></SubscriberConsumption></SERVICES_SPD></ext:ExtensionContent></ext:UBLExtension>",
    ]
    .concat();
    assert_fragments(&xml, &[&service]);
}

#[test]
fn senders_without_a_check_digit_omit_the_scheme_identifier() {
    let mut document = equivalent_document(24);
    document["public_services"] = json!([{"sender_party": {"identification_number": "AB-55"}}]);
    let xml = render_equivalent(document, "SRV");
    assert_fragments(
        &xml,
        &[
            r#"<SenderParty><PartyIdentification><ID schemeName="31">AB-55</ID></PartyIdentification></SenderParty>"#,
        ],
    );
}
