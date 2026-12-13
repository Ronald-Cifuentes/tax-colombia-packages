use serde::Deserialize;

use crate::catalog::{self, Code, ItemIdentificationType};
use crate::charges::{AllowanceCharge, ChargeContext, write_allowance_charges};
use crate::fields::{Flag, Identifier, Text};
use crate::notes::NoteKind;
use crate::parties::DIAN_AGENCY;
use crate::taxes::{TaxTotal, write_tax_totals};
use crate::ubl::{Amount, Attribute, XmlWriter, single_line};

const ADMINISTRATION: &str = "Administración";
const FREE_PRICE: &str = "0.00";

#[derive(Debug, Clone, Deserialize)]
pub struct InvoiceLine {
    pub unit_measure_id: Identifier,
    pub invoiced_quantity: Amount,
    pub line_extension_amount: Amount,
    #[serde(default)]
    pub free_of_charge_indicator: Flag,
    pub reference_price_id: Option<Identifier>,
    #[serde(default)]
    pub allowance_charges: Vec<AllowanceCharge>,
    #[serde(default)]
    pub tax_totals: Vec<TaxTotal>,
    pub description: Text,
    pub notes: Option<Text>,
    pub code: Text,
    pub type_item_identification_id: Identifier,
    pub price_amount: Amount,
    pub base_quantity: Amount,
    pub type_generation_transmition_id: Option<Identifier>,
    pub start_date: Option<Text>,
    pub agentparty: Option<Text>,
    pub agentparty_dv: Option<Text>,
    pub brandname: Option<Text>,
    pub modelname: Option<Text>,
    pub seller_code: Option<Text>,
    #[serde(default, rename = "is_RNDC")]
    pub is_rndc: Flag,
    #[serde(rename = "RNDC_consignment_number")]
    pub rndc_consignment_number: Option<Text>,
    pub internal_consignment_number: Option<Text>,
    pub value_consignment: Option<Text>,
    pub unit_measure_consignment_id: Option<Identifier>,
    pub quantity_consignment: Option<Text>,
}

impl InvoiceLine {
    fn unit_code(&self) -> &'static str {
        catalog::unit_measures()
            .get(self.unit_measure_id.0)
            .map_or("", |unit| unit.code)
    }

    fn item_identification(&self) -> Option<&'static ItemIdentificationType> {
        catalog::type_item_identifications().get(self.type_item_identification_id.0)
    }

    fn generation(&self) -> Option<&'static Code> {
        self.type_generation_transmition_id
            .and_then(|identifier| catalog::type_generation_transmitions().get(identifier.0))
    }

    fn reference_price(&self) -> &'static str {
        self.reference_price_id
            .and_then(|identifier| catalog::reference_prices().get(identifier.0))
            .map_or("", |price| price.code)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineNumbering {
    Plain,
    Mandate,
    Transport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChargeIdentification {
    Plain,
    WithScheme,
}

#[derive(Debug, Clone, Copy)]
pub struct LineContext<'a> {
    pub currency: &'a str,
    pub numbering: LineNumbering,
    pub charge_identification: ChargeIdentification,
    pub equivalent_document: bool,
    pub public_services: bool,
    pub support_document: bool,
    pub service_contract_note: Option<&'a str>,
}

#[derive(Debug, Clone, Copy)]
pub struct NoteLineContext<'a> {
    pub currency: &'a str,
    pub document_currency: &'a str,
    pub transport: bool,
    pub equivalent_document: bool,
}

pub fn write_invoice_lines(writer: &mut XmlWriter, context: LineContext, lines: &[InvoiceLine]) {
    for (index, line) in lines.iter().enumerate() {
        writer.element("cac:InvoiceLine", &[], |element| {
            write_line(element, context, index + 1, line);
        });
    }
}

pub fn write_note_lines(
    writer: &mut XmlWriter,
    context: NoteLineContext,
    kind: NoteKind,
    lines: &[InvoiceLine],
) {
    let element_name = match kind {
        NoteKind::Credit => "cac:CreditNoteLine",
        NoteKind::Debit => "cac:DebitNoteLine",
    };
    for (index, line) in lines.iter().enumerate() {
        writer.element(element_name, &[], |element| {
            write_note_line(element, context, kind, index + 1, line);
        });
    }
}

fn write_line(writer: &mut XmlWriter, context: LineContext, position: usize, line: &InvoiceLine) {
    let currency_attribute = [("currencyID", context.currency)];
    let position = position.to_string();
    let scheme = match context.numbering {
        LineNumbering::Plain => None,
        LineNumbering::Mandate => Some("1"),
        LineNumbering::Transport => Some(if line.is_rndc.0 { "1" } else { "0" }),
    };
    match scheme {
        Some(scheme) => writer.leaf("cbc:ID", &[("schemeID", scheme)], &position),
        None => writer.leaf("cbc:ID", &[], &position),
    }
    if single_line(line.description.as_str()) == ADMINISTRATION
        && let Some(note) = context.service_contract_note
    {
        writer.leaf(
            "cbc:Note",
            &[],
            &format!(
                "Contrato de servicios AIU por concepto de: {}",
                single_line(note)
            ),
        );
    }
    write_line_note(writer, line);
    writer.leaf(
        "cbc:InvoicedQuantity",
        &[("unitCode", line.unit_code())],
        &line.invoiced_quantity.fixed(6),
    );
    writer.leaf(
        "cbc:LineExtensionAmount",
        &currency_attribute,
        &line.line_extension_amount.fixed(2),
    );
    if context.public_services {
        writer.leaf("cbc:AccountingCostCode", &[], &position);
    }
    if let Some(generation) = line.generation() {
        writer.element("cac:InvoicePeriod", &[], |period| {
            period.leaf(
                "cbc:StartDate",
                &[],
                &single_line(line.start_date.as_ref().map_or("", Text::as_str)),
            );
            period.leaf("cbc:DescriptionCode", &[], &generation.id.to_string());
            period.leaf("cbc:Description", &[], &single_line(generation.name));
        });
    }
    if !context.support_document {
        writer.leaf(
            "cbc:FreeOfChargeIndicator",
            &[],
            line.free_of_charge_indicator.literal(),
        );
    }
    if line.free_of_charge_indicator.0 {
        write_pricing_reference(writer, context.currency, line, None);
    }
    let charges = ChargeContext {
        currency: context.currency,
        equivalent_document: context.equivalent_document,
        numbered_scheme: context.public_services
            || context.charge_identification == ChargeIdentification::WithScheme,
    };
    write_allowance_charges(writer, charges, &line.allowance_charges);
    write_tax_totals(writer, context.currency, &line.tax_totals);
    writer.element("cac:Item", &[], |item| write_item(item, context, line));
    write_price(writer, context.currency, &line.price_amount.fixed(2), line);
}

fn write_note_line(
    writer: &mut XmlWriter,
    context: NoteLineContext,
    kind: NoteKind,
    position: usize,
    line: &InvoiceLine,
) {
    writer.leaf("cbc:ID", &[], &position.to_string());
    write_line_note(writer, line);
    let quantity = match kind {
        NoteKind::Credit => "cbc:CreditedQuantity",
        NoteKind::Debit => "cbc:DebitedQuantity",
    };
    writer.leaf(
        quantity,
        &[("unitCode", line.unit_code())],
        &line.invoiced_quantity.fixed(6),
    );
    writer.leaf(
        "cbc:LineExtensionAmount",
        &[("currencyID", context.document_currency)],
        &line.line_extension_amount.fixed(2),
    );
    if kind == NoteKind::Credit {
        writer.leaf(
            "cbc:FreeOfChargeIndicator",
            &[],
            line.free_of_charge_indicator.literal(),
        );
    }
    if line.free_of_charge_indicator.0 {
        write_pricing_reference(writer, context.currency, line, Some(line.reference_price()));
    }
    write_tax_totals(writer, context.currency, &line.tax_totals);
    let charges = ChargeContext {
        currency: context.currency,
        equivalent_document: context.equivalent_document,
        numbered_scheme: false,
    };
    write_allowance_charges(writer, charges, &line.allowance_charges);
    writer.element("cac:Item", &[], |item| {
        item.leaf(
            "cbc:Description",
            &[],
            &single_line(line.description.as_str()),
        );
        let identification = line.item_identification();
        let scheme_id = identification.map_or("", |kind| kind.code);
        let scheme_name = match kind {
            NoteKind::Credit => {
                write_brand_and_model(item, line);
                identification.map_or("", |kind| kind.name)
            }
            NoteKind::Debit => scheme_id,
        };
        let attributes = [
            ("schemeID", scheme_id),
            ("schemeName", scheme_name),
            (
                "schemeAgencyID",
                identification.map_or("", |kind| kind.agency_code),
            ),
        ];
        write_standard_identification(item, &attributes, line);
        if context.transport && line.is_rndc.0 {
            write_consignment(item, line);
        }
    });
    let price = if line.free_of_charge_indicator.0 {
        FREE_PRICE.to_owned()
    } else {
        line.price_amount.fixed(2)
    };
    write_price(writer, context.document_currency, &price, line);
}

fn write_line_note(writer: &mut XmlWriter, line: &InvoiceLine) {
    if let Some(notes) = &line.notes {
        writer.leaf("cbc:Note", &[], &single_line(notes.as_str()));
    }
}

fn write_pricing_reference(
    writer: &mut XmlWriter,
    currency: &str,
    line: &InvoiceLine,
    price_type: Option<&str>,
) {
    writer.element("cac:PricingReference", &[], |pricing| {
        pricing.element("cac:AlternativeConditionPrice", &[], |price| {
            price.leaf(
                "cbc:PriceAmount",
                &[("currencyID", currency)],
                &line.price_amount.fixed(2),
            );
            if let Some(price_type) = price_type {
                price.leaf("cbc:PriceTypeCode", &[], &single_line(price_type));
            }
        });
    });
}

fn write_price(writer: &mut XmlWriter, currency: &str, amount: &str, line: &InvoiceLine) {
    writer.element("cac:Price", &[], |price| {
        price.leaf("cbc:PriceAmount", &[("currencyID", currency)], amount);
        price.leaf(
            "cbc:BaseQuantity",
            &[("unitCode", line.unit_code())],
            &line.base_quantity.fixed(6),
        );
    });
}

fn write_brand_and_model(writer: &mut XmlWriter, line: &InvoiceLine) {
    if let Some(brand) = &line.brandname {
        writer.leaf("cbc:BrandName", &[], &single_line(brand.as_str()));
    }
    if let Some(model) = &line.modelname {
        writer.leaf("cbc:ModelName", &[], &single_line(model.as_str()));
    }
}

fn write_standard_identification(
    writer: &mut XmlWriter,
    attributes: &[Attribute],
    line: &InvoiceLine,
) {
    writer.element("cac:StandardItemIdentification", &[], |standard| {
        standard.leaf("cbc:ID", attributes, &single_line(line.code.as_str()));
    });
}

fn write_item(writer: &mut XmlWriter, context: LineContext, line: &InvoiceLine) {
    writer.leaf(
        "cbc:Description",
        &[],
        &single_line(line.description.as_str()),
    );
    if context.public_services {
        writer.leaf("cbc:PackSizeNumeric", &[], "0");
        writer.element("cac:SellersItemIdentification", &[], |identification| {
            identification.leaf("cbc:ID", &[], &single_line(line.code.as_str()));
            identification.leaf(
                "cbc:ExtendedID",
                &[],
                &single_line(line.seller_code.as_ref().map_or("", Text::as_str)),
            );
        });
    }
    write_brand_and_model(writer, line);
    let identification = line.item_identification();
    let scheme_id = identification.map_or("", |kind| kind.code);
    if context.public_services {
        write_standard_identification(
            writer,
            &[
                ("schemeAgencyID", "195"),
                ("schemeID", scheme_id),
                ("schemeName", "EAN13"),
            ],
            line,
        );
    } else {
        let attributes = [
            ("schemeID", scheme_id),
            ("schemeName", identification.map_or("", |kind| kind.name)),
            (
                "schemeAgencyID",
                identification.map_or("", |kind| kind.agency_code),
            ),
        ];
        write_standard_identification(writer, &attributes, line);
    }
    if let Some(agent) = &line.agentparty {
        writer.element("cac:InformationContentProviderParty", &[], |provider| {
            provider.element("cac:PowerOfAttorney", &[], |power| {
                power.element("cac:AgentParty", &[], |agent_party| {
                    agent_party.element("cac:PartyIdentification", &[], |identification| {
                        let dv = single_line(line.agentparty_dv.as_ref().map_or("", Text::as_str))
                            .into_owned();
                        let attributes = [
                            DIAN_AGENCY[0],
                            DIAN_AGENCY[1],
                            ("schemeID", &dv),
                            ("schemeName", "31"),
                        ];
                        identification.leaf("cbc:ID", &attributes, &single_line(agent.as_str()));
                    });
                });
            });
        });
    }
    if context.numbering == LineNumbering::Transport && line.is_rndc.0 {
        write_consignment(writer, line);
    }
}

fn write_consignment(writer: &mut XmlWriter, line: &InvoiceLine) {
    let text =
        |value: &Option<Text>| single_line(value.as_ref().map_or("", Text::as_str)).into_owned();
    for (name, value) in [
        ("01", text(&line.rndc_consignment_number)),
        ("02", text(&line.internal_consignment_number)),
    ] {
        writer.element("cac:AdditionalItemProperty", &[], |property| {
            property.leaf("cbc:Name", &[], name);
            property.leaf("cbc:Value", &[], &value);
        });
    }
    writer.element("cac:AdditionalItemProperty", &[], |property| {
        property.leaf("cbc:Name", &[], "03");
        property.leaf("cbc:Value", &[], &text(&line.value_consignment));
        let unit = line
            .unit_measure_consignment_id
            .and_then(|identifier| catalog::unit_measures().get(identifier.0));
        property.leaf(
            "cbc:ValueQuantity",
            &[("unitCode", unit.map_or("", |unit| unit.code))],
            &text(&line.quantity_consignment),
        );
    });
}
