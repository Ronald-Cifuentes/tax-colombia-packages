use serde::Deserialize;

use super::{PESO, write_optional, write_required};
use crate::catalog;
use crate::fields::{Identifier, Text};
use crate::parties::check_digit;
use crate::ubl::{Attribute, XmlWriter, single_line};

const EXTENSION_SCHEME: &str = "SPD";
const OWN_SERVICE: &str = "SERVICES_SPD";
const OTHER_COMPANY_SERVICE: &str = "OTHERCOMPANY_SPD";
const CONTRACT_SCHEME: &str = "Contrato";
const COUNTRY: &str = "Colombia";
const NIT_SCHEME: &str = "31";
const INSTALLMENTS_TO_PAY: &str = "cuotasAPagar";
const INSTALLMENTS_PAID: &str = "cuotasPagadas";

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PublicService {
    pub type_spd_id: Option<Identifier>,
    pub extension_agency_name: Option<Text>,
    pub extension_reason: Option<Text>,
    pub contract: Option<Text>,
    pub issue_date: Option<Text>,
    #[serde(default)]
    pub notes: Vec<Text>,
    pub sender_party: Option<SenderParty>,
    #[serde(default)]
    pub subscriber_parties: Vec<SubscriberParty>,
    #[serde(default)]
    pub subscriber_consumptions: Vec<SubscriberConsumption>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SenderParty {
    pub identification_number: Text,
    pub name: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SubscriberParty {
    pub name: Option<Text>,
    #[serde(default)]
    pub postal_addresses: Vec<PostalAddress>,
    pub electronic_mail: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PostalAddress {
    pub street_name: Option<Text>,
    pub additional_street_name: Option<Text>,
    pub city_name: Option<Text>,
    pub country_subentity: Option<Text>,
    pub residential_stratum: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SubscriberConsumption {
    pub duration_of_the_billing_cycle: Option<Text>,
    pub unit_of_time: Option<Text>,
    #[serde(default)]
    pub notes: Vec<Text>,
    #[serde(default)]
    pub consumption_sections: Vec<ConsumptionSection>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ConsumptionSection {
    #[serde(default)]
    pub partial_consumptions: Vec<PartialConsumption>,
    #[serde(default)]
    pub consumption_histories: Vec<ConsumptionHistory>,
    #[serde(default)]
    pub quantity_wastes: Vec<QuantityWaste>,
    #[serde(default)]
    pub sub_invoice_lines: Vec<SubInvoiceLine>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Measure {
    pub quantity: Text,
    pub unit_measure_id: Option<Identifier>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PartialConsumption {
    pub total_metered_quantity: Option<Measure>,
    pub consumption_payable_amount: Option<Text>,
    pub consumption_price: Option<ConsumptionPrice>,
    #[serde(default)]
    pub credits: Vec<ItemAdjustment>,
    #[serde(default)]
    pub debits: Vec<ItemAdjustment>,
    #[serde(default)]
    pub unstructured_prices: Vec<UnstructuredPrice>,
    #[serde(default)]
    pub utility_meters: Vec<UtilityMeter>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ConsumptionPrice {
    pub quantity: Option<Measure>,
    pub partial_line_extension_amount: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ItemAdjustment {
    pub reason: Option<Text>,
    pub amount: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct UnstructuredPrice {
    pub price_amount: Option<Text>,
    pub base_quantity: Option<Measure>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct UtilityMeter {
    pub meter_number: Option<Text>,
    pub meter_reading: Option<MeterReading>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct MeterReading {
    pub previous_meter_reading_date: Option<Text>,
    pub previous_meter_quantity: Option<Measure>,
    pub latest_meter_reading_date: Option<Text>,
    pub latest_meter_quantity: Option<Measure>,
    pub meter_reading_method: Option<Text>,
    pub duration_measure: Option<Measure>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ConsumptionHistory {
    #[serde(default)]
    pub previous_payments: Vec<Text>,
    #[serde(default)]
    pub consumed_months: Vec<ConsumedMonth>,
    #[serde(default)]
    pub consumption_averages: Vec<ConsumptionAverage>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ConsumedMonth {
    pub total_invoiced_quantity: Option<Measure>,
    pub period: Option<ConsumptionPeriod>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ConsumptionPeriod {
    pub start_date: Option<Text>,
    pub end_date: Option<Text>,
    pub duration_measure: Option<Measure>,
    pub period_payable_amount: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ConsumptionAverage {
    pub consumption_average: Option<Measure>,
    pub duration_measure_average: Option<Measure>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct QuantityWaste {
    #[serde(default)]
    pub history_wastes: Vec<HistoryWaste>,
    #[serde(default)]
    pub period_wastes: Vec<PeriodWaste>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct HistoryWaste {
    pub total_invoiced_quantity: Option<Measure>,
    #[serde(default)]
    pub periods: Vec<WastePeriod>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct WastePeriod {
    pub scheme_name: Option<Text>,
    pub start_date: Option<Text>,
    pub end_date: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PeriodWaste {
    pub ordinary_unusable: Option<Measure>,
    pub sweeping_cleaning: Option<Measure>,
    pub cleaning_urban: Option<Measure>,
    pub useless: Option<Measure>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SubInvoiceLine {
    pub id: Option<Text>,
    pub item: Option<SubInvoiceItem>,
    pub payment_terms: Option<SubscriberPaymentTerms>,
    pub balance: Option<Balance>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SubInvoiceItem {
    pub bs_name: Option<Text>,
    pub description: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SubscriberPaymentTerms {
    pub installments_to_pay: Option<Text>,
    pub installments_paid: Option<Text>,
    pub interest_rate: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Balance {
    pub pending_payment: Option<Text>,
    #[serde(default)]
    pub transactions: Vec<Transaction>,
    pub adjustment: Option<AdjustmentAccounting>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Transaction {
    pub description: Option<Text>,
    pub credit_line_amount: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct AdjustmentAccounting {
    pub credit: Option<Text>,
    pub debit: Option<Text>,
}

pub(super) fn write_public_services(writer: &mut XmlWriter, services: &[PublicService]) {
    for (index, service) in services.iter().enumerate() {
        let name = service
            .type_spd_id
            .and_then(|id| catalog::type_spds().get(id.0))
            .map_or("", |kind| kind.name);
        let root = if service.sender_party.is_some() {
            OTHER_COMPANY_SERVICE
        } else {
            OWN_SERVICE
        };
        writer.element("ext:UBLExtension", &[], |extension| {
            extension.leaf(
                "cbc:ID",
                &[("schemeID", EXTENSION_SCHEME)],
                &(index + 1).to_string(),
            );
            extension.leaf("cbc:Name", &[], name);
            write_required(
                extension,
                "ext:ExtensionAgencyName",
                service.extension_agency_name.as_ref(),
            );
            write_required(
                extension,
                "ext:ExtensionReason",
                service.extension_reason.as_ref(),
            );
            extension.element("ext:ExtensionContent", &[], |content| {
                content.element(root, &[], |body| write_service(body, service));
            });
        });
    }
}

fn write_service(writer: &mut XmlWriter, service: &PublicService) {
    write_optional(
        writer,
        "ID",
        &[("schemeName", CONTRACT_SCHEME)],
        service.contract.as_ref(),
    );
    write_optional(writer, "IssueDate", &[], service.issue_date.as_ref());
    write_notes(writer, &service.notes);
    if let Some(sender) = &service.sender_party {
        writer.element("SenderParty", &[], |party| write_sender(party, sender));
    }
    for subscriber in &service.subscriber_parties {
        writer.element("SubscriberParty", &[], |party| {
            write_subscriber(party, subscriber);
        });
    }
    for consumption in &service.subscriber_consumptions {
        writer.element("SubscriberConsumption", &[], |element| {
            write_consumption(element, consumption);
        });
    }
}

fn write_notes(writer: &mut XmlWriter, notes: &[Text]) {
    for note in notes {
        writer.leaf("Note", &[], &single_line(note.as_str()));
    }
}

fn write_party_name(writer: &mut XmlWriter, name: Option<&Text>) {
    if let Some(name) = name {
        writer.element("PartyName", &[], |party| {
            party.leaf("Name", &[], &single_line(name.as_str()));
        });
    }
}

fn write_sender(writer: &mut XmlWriter, sender: &SenderParty) {
    let number = single_line(sender.identification_number.as_str());
    let digit = check_digit(&number).map(|digit| digit.to_string());
    writer.element("PartyIdentification", &[], |identification| {
        let mut attributes = vec![("schemeName", NIT_SCHEME)];
        if let Some(digit) = &digit {
            attributes.push(("schemeID", digit));
        }
        identification.leaf("ID", &attributes, &number);
    });
    write_party_name(writer, sender.name.as_ref());
}

fn write_subscriber(writer: &mut XmlWriter, subscriber: &SubscriberParty) {
    write_party_name(writer, subscriber.name.as_ref());
    for address in &subscriber.postal_addresses {
        writer.element("PostalAddress", &[], |postal| {
            write_optional(postal, "StreetName", &[], address.street_name.as_ref());
            write_optional(
                postal,
                "AdditionalStreetName",
                &[],
                address.additional_street_name.as_ref(),
            );
            write_optional(postal, "CityName", &[], address.city_name.as_ref());
            write_optional(
                postal,
                "CountrySubentity",
                &[],
                address.country_subentity.as_ref(),
            );
            postal.leaf("Country", &[], COUNTRY);
            write_optional(
                postal,
                "ResidentialStratum",
                &[],
                address.residential_stratum.as_ref(),
            );
        });
    }
    write_optional(
        writer,
        "ElectronicMail",
        &[],
        subscriber.electronic_mail.as_ref(),
    );
}

fn write_consumption(writer: &mut XmlWriter, consumption: &SubscriberConsumption) {
    let unit_of_time: Vec<Attribute> = consumption
        .unit_of_time
        .as_ref()
        .map(|unit| ("unitOfTime", unit.as_str()))
        .into_iter()
        .collect();
    write_optional(
        writer,
        "DurationOfTheBillingCycle",
        &unit_of_time,
        consumption.duration_of_the_billing_cycle.as_ref(),
    );
    write_notes(writer, &consumption.notes);
    for section in &consumption.consumption_sections {
        writer.element("ConsumptionSection", &[], |element| {
            write_section(element, section);
        });
    }
}

fn write_section(writer: &mut XmlWriter, section: &ConsumptionSection) {
    if !section.partial_consumptions.is_empty() {
        writer.element("SPDDebitsForPartialConsumption", &[], |debits| {
            for consumption in &section.partial_consumptions {
                debits.element("SPDDebitForPartialConsumption", &[], |debit| {
                    write_partial_consumption(debit, consumption);
                });
            }
        });
    }
    for history in &section.consumption_histories {
        writer.element("ConsumptionHistory", &[], |element| {
            write_history(element, history);
        });
    }
    for waste in &section.quantity_wastes {
        writer.element("QuantityWaste", &[], |element| write_waste(element, waste));
    }
    if !section.sub_invoice_lines.is_empty() {
        writer.element("SubInvoiceLines", &[], |lines| {
            for line in &section.sub_invoice_lines {
                lines.element("SubInvoiceLine", &[], |element| {
                    write_sub_invoice_line(element, line);
                });
            }
        });
    }
}

fn write_amount(writer: &mut XmlWriter, name: &str, amount: Option<&Text>) {
    write_optional(writer, name, &[("currencyID", PESO)], amount);
}

fn write_measure(writer: &mut XmlWriter, name: &str, measure: Option<&Measure>) {
    if let Some(measure) = measure {
        let unit: Vec<Attribute> = measure
            .unit_measure_id
            .and_then(|id| catalog::unit_measures().get(id.0))
            .map(|unit| ("unitCode", unit.code))
            .into_iter()
            .collect();
        writer.leaf(name, &unit, &single_line(measure.quantity.as_str()));
    }
}

fn write_partial_consumption(writer: &mut XmlWriter, consumption: &PartialConsumption) {
    write_measure(
        writer,
        "TotalMeteredQuantity",
        consumption.total_metered_quantity.as_ref(),
    );
    write_amount(
        writer,
        "ConsumptionPayableAmount",
        consumption.consumption_payable_amount.as_ref(),
    );
    if let Some(price) = &consumption.consumption_price {
        writer.element("Consumptionprice", &[], |element| {
            write_measure(element, "Quantity", price.quantity.as_ref());
            write_amount(
                element,
                "PartialLineExtensionAmount",
                price.partial_line_extension_amount.as_ref(),
            );
        });
    }
    write_adjustments(
        writer,
        ("DescuentosCreditoAlItem", "DescuentoCreditoAlItem"),
        "AllowanceReason",
        &consumption.credits,
    );
    write_adjustments(
        writer,
        ("CargosDebitoAlItem", "CargoDebitoAlItem"),
        "ChargeReason",
        &consumption.debits,
    );
    for price in &consumption.unstructured_prices {
        writer.element("UnstructuredPrice", &[], |element| {
            write_amount(element, "PriceAmount", price.price_amount.as_ref());
            write_measure(element, "BaseQuantity", price.base_quantity.as_ref());
        });
    }
    for meter in &consumption.utility_meters {
        writer.element("UtilityMeter", &[], |element| write_meter(element, meter));
    }
}

fn write_adjustments(
    writer: &mut XmlWriter,
    (group, entry): (&str, &str),
    reason: &str,
    adjustments: &[ItemAdjustment],
) {
    if !adjustments.is_empty() {
        writer.element(group, &[], |list| {
            for (index, adjustment) in adjustments.iter().enumerate() {
                list.element(entry, &[], |element| {
                    element.leaf("ID", &[], &(index + 1).to_string());
                    write_optional(element, reason, &[], adjustment.reason.as_ref());
                    write_amount(element, "Amount", adjustment.amount.as_ref());
                });
            }
        });
    }
}

fn write_meter(writer: &mut XmlWriter, meter: &UtilityMeter) {
    write_optional(writer, "MeterNumber", &[], meter.meter_number.as_ref());
    if let Some(reading) = &meter.meter_reading {
        writer.element("MeterReading", &[], |element| {
            write_optional(
                element,
                "PreviousMeterReadingDate",
                &[],
                reading.previous_meter_reading_date.as_ref(),
            );
            write_measure(
                element,
                "PreviousMeterQuantity",
                reading.previous_meter_quantity.as_ref(),
            );
            write_optional(
                element,
                "LatestMeterReadingDate",
                &[],
                reading.latest_meter_reading_date.as_ref(),
            );
            write_measure(
                element,
                "LatestMeterQuantity",
                reading.latest_meter_quantity.as_ref(),
            );
            write_optional(
                element,
                "MeterReadingMethod",
                &[],
                reading.meter_reading_method.as_ref(),
            );
            write_measure(
                element,
                "DurationMeasure",
                reading.duration_measure.as_ref(),
            );
        });
    }
}

fn write_history(writer: &mut XmlWriter, history: &ConsumptionHistory) {
    for payment in &history.previous_payments {
        write_amount(writer, "PreviousPayment", Some(payment));
    }
    for month in &history.consumed_months {
        writer.element("Consummonth", &[], |element| {
            write_measure(
                element,
                "TotalInvoicedQuantity",
                month.total_invoiced_quantity.as_ref(),
            );
            if let Some(period) = &month.period {
                element.element("Period", &[], |dates| {
                    write_optional(dates, "StartDate", &[], period.start_date.as_ref());
                    write_optional(dates, "EndDate", &[], period.end_date.as_ref());
                    write_measure(dates, "DurationMeasure", period.duration_measure.as_ref());
                    write_amount(
                        dates,
                        "PeriodPayableAmount",
                        period.period_payable_amount.as_ref(),
                    );
                });
            }
        });
    }
    for average in &history.consumption_averages {
        writer.element("ConsumAverages", &[], |element| {
            write_measure(
                element,
                "ConsumptionAverage",
                average.consumption_average.as_ref(),
            );
            write_measure(
                element,
                "DurationMeasureAverage",
                average.duration_measure_average.as_ref(),
            );
        });
    }
}

fn write_waste(writer: &mut XmlWriter, waste: &QuantityWaste) {
    for history in &waste.history_wastes {
        writer.element("HistoryWaste", &[], |element| {
            write_measure(
                element,
                "TotalInvoicedQuantity",
                history.total_invoiced_quantity.as_ref(),
            );
            for period in &history.periods {
                let scheme: Vec<Attribute> = period
                    .scheme_name
                    .as_ref()
                    .map(|scheme| ("schemeName", scheme.as_str()))
                    .into_iter()
                    .collect();
                element.element("Period", &scheme, |dates| {
                    write_optional(dates, "StartDate", &[], period.start_date.as_ref());
                    write_optional(dates, "EndDate", &[], period.end_date.as_ref());
                });
            }
        });
    }
    for period in &waste.period_wastes {
        writer.element("PeriodWaste", &[], |element| {
            write_measure(
                element,
                "OrdinaryUnusable",
                period.ordinary_unusable.as_ref(),
            );
            write_measure(
                element,
                "SweepingCleaning",
                period.sweeping_cleaning.as_ref(),
            );
            write_measure(element, "CleaningUrban", period.cleaning_urban.as_ref());
            write_measure(element, "useless", period.useless.as_ref());
        });
    }
}

fn write_sub_invoice_line(writer: &mut XmlWriter, line: &SubInvoiceLine) {
    write_optional(writer, "ID", &[], line.id.as_ref());
    if let Some(item) = &line.item {
        writer.element("ItemBienServicio", &[], |element| {
            write_optional(element, "BSName", &[], item.bs_name.as_ref());
            write_optional(element, "Description", &[], item.description.as_ref());
        });
    }
    if let Some(terms) = &line.payment_terms {
        writer.element("SubscriberPaymentsTerms", &[], |element| {
            write_optional(
                element,
                "Termino",
                &[("concepto", INSTALLMENTS_TO_PAY)],
                terms.installments_to_pay.as_ref(),
            );
            write_optional(
                element,
                "Termino",
                &[("concepto", INSTALLMENTS_PAID)],
                terms.installments_paid.as_ref(),
            );
            if let Some(rate) = &terms.interest_rate {
                element.element("InterestRate", &[], |interest| {
                    interest.leaf("cbc:Percent", &[], &single_line(rate.as_str()));
                });
            }
        });
    }
    if let Some(balance) = &line.balance {
        writer.element("Balance", &[], |element| write_balance(element, balance));
    }
}

fn write_balance(writer: &mut XmlWriter, balance: &Balance) {
    if let Some(pending) = &balance.pending_payment {
        writer.element("pendingpayment", &[], |element| {
            write_amount(element, "DebitLineAmount", Some(pending));
        });
    }
    if !balance.transactions.is_empty() {
        writer.element("Transactions", &[], |transactions| {
            for transaction in &balance.transactions {
                transactions.element("Transaction", &[], |element| {
                    write_optional(
                        element,
                        "TransactionDescription",
                        &[],
                        transaction.description.as_ref(),
                    );
                    write_amount(
                        element,
                        "CreditLineAmount",
                        transaction.credit_line_amount.as_ref(),
                    );
                });
            }
        });
    }
    if let Some(adjustment) = &balance.adjustment {
        writer.element("AdjustmentAccounting", &[], |element| {
            write_amount(
                element,
                "DescuentoCreditoAlItem",
                adjustment.credit.as_ref(),
            );
            write_amount(element, "CargoDebitoAlItem", adjustment.debit.as_ref());
        });
    }
}
