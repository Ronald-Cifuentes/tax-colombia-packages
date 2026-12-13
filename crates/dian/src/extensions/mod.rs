use serde::Deserialize;

use crate::fields::Text;
use crate::health::{HealthCollection, write_health_collection};
use crate::parties::{DIAN_AGENCY, DIAN_IDENTIFICATION, DIAN_NIT, Party};
use crate::ubl::{Attribute, XmlWriter, single_line};

mod air_ticket;
mod cinema;
mod games;
mod passenger_ticket;
mod public_services;
mod public_shows;
mod securities_settlement;

pub use air_ticket::{InformationCollection, Interoperability, NamedValue};
pub use cinema::{DataShow, ShowroomInformation};
pub use games::{EstablishmentInformation, GameInformation, MachineCredit};
pub use passenger_ticket::TicketInformation;
pub use public_services::{
    AdjustmentAccounting, Balance, ConsumedMonth, ConsumptionAverage, ConsumptionHistory,
    ConsumptionPeriod, ConsumptionPrice, ConsumptionSection, HistoryWaste, ItemAdjustment, Measure,
    MeterReading, PartialConsumption, PeriodWaste, PostalAddress, PublicService, QuantityWaste,
    SenderParty, SubInvoiceItem, SubInvoiceLine, SubscriberConsumption, SubscriberParty,
    SubscriberPaymentTerms, Transaction, UnstructuredPrice, UtilityMeter, WastePeriod,
};
pub use public_shows::PublicShowInformation;
pub use securities_settlement::SettlementInformation;

const PESO: &str = "COP";
const RESOLUTION_DOCUMENT_TYPES: [u32; 5] = [1, 2, 3, 11, 15];
const NIT_IDENTIFICATION: u32 = 6;
const CITIZENSHIP_IDENTIFICATION: u32 = 3;
const CUSTOM_TAG_GENERAL: &str = "CustomTagGeneral";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resolution {
    pub type_document_id: u32,
    pub prefix: Option<String>,
    pub resolution: Option<String>,
    pub technical_key: Option<String>,
    pub from: u64,
    pub to: u64,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

impl Resolution {
    #[must_use]
    pub fn consecutive(&self, number: &str) -> String {
        format!("{}{number}", self.prefix.as_deref().unwrap_or_default())
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ExportSupplement {
    pub responsible_incharge: Option<Text>,
    pub departure_place: Option<Text>,
    pub conveyance: Option<Text>,
    pub transport_document_type: Option<Text>,
    pub transport_document_number: Option<Text>,
    pub transporter_processor: Option<Text>,
    pub merchandise_origin_country: Option<Text>,
    pub destination: Option<Text>,
    pub payment_means: Option<Text>,
    pub insurance_carrier: Option<Text>,
    pub observations: Option<Text>,
    #[serde(rename = "FctConvCop")]
    pub conversion_factor: Option<Text>,
    #[serde(rename = "MonedaCop")]
    pub currency: Option<Text>,
    #[serde(rename = "SubTotalCop")]
    pub subtotal: Option<Text>,
    #[serde(rename = "DescuentoDetalleCop")]
    pub line_discounts: Option<Text>,
    #[serde(rename = "RecargoDetalleCop")]
    pub line_charges: Option<Text>,
    #[serde(rename = "TotalBrutoFacturaCop")]
    pub gross_total: Option<Text>,
    #[serde(rename = "TotIvaCop")]
    pub value_added_tax: Option<Text>,
    #[serde(rename = "TotIncCop")]
    pub consumption_tax: Option<Text>,
    #[serde(rename = "TotBolCop")]
    pub plastic_bag_tax: Option<Text>,
    #[serde(rename = "ImpOtroCop")]
    pub other_taxes: Option<Text>,
    #[serde(rename = "MntImpCop")]
    pub taxes: Option<Text>,
    #[serde(rename = "TotalNetoFacturaCop")]
    pub net_total: Option<Text>,
    #[serde(rename = "MntDctoCop")]
    pub discounts: Option<Text>,
    #[serde(rename = "MntRcgoCop")]
    pub charges: Option<Text>,
    #[serde(rename = "VlrPagarCop")]
    pub payable: Option<Text>,
    #[serde(rename = "ReteFueCop")]
    pub income_withholding: Option<Text>,
    #[serde(rename = "ReteIvaCop")]
    pub vat_withholding: Option<Text>,
    #[serde(rename = "ReteIcaCop")]
    pub ica_withholding: Option<Text>,
    #[serde(rename = "TotAnticiposCop")]
    pub prepayments: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SoftwareManufacturer {
    pub name: Option<Text>,
    pub business_name: Option<Text>,
    pub identification_number: Option<Text>,
    pub software_name: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct BuyerBenefits {
    pub code: Option<Text>,
    pub name: Option<Text>,
    pub points: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CashRegister {
    pub plate_number: Option<Text>,
    pub location: Option<Text>,
    pub cashier: Option<Text>,
    pub cash_type: Option<Text>,
    pub sales_code: Option<Text>,
    pub subtotal: Option<Text>,
}

#[derive(Debug, Clone, Copy)]
pub struct PointOfSale<'a> {
    pub manufacturer: &'a SoftwareManufacturer,
    pub buyer_benefits: &'a BuyerBenefits,
    pub cash_register: &'a CashRegister,
}

#[derive(Debug, Clone, Copy)]
pub struct EventSupplement<'a> {
    pub group: &'a str,
    pub values: &'a [(&'a str, &'a str)],
}

#[derive(Debug, Clone, Copy)]
pub enum EquivalentDetail<'a> {
    Cinema(&'a [ShowroomInformation]),
    PublicShows(&'a [PublicShowInformation]),
    Games(&'a EstablishmentInformation),
    LandPassengerTicket(&'a TicketInformation),
    AirPassengerTicket(&'a Interoperability),
    SecuritiesSettlement(&'a SettlementInformation),
    PublicServices(&'a [PublicService]),
}

#[derive(Debug, Clone, Copy)]
pub struct EquivalentSupplement<'a> {
    pub manufacturer: &'a SoftwareManufacturer,
    pub detail: Option<EquivalentDetail<'a>>,
}

#[derive(Debug, Clone, Copy)]
pub enum Supplement<'a> {
    Export(&'a ExportSupplement),
    PointOfSale(PointOfSale<'a>),
    Health(HealthCollection<'a>),
    Event(EventSupplement<'a>),
    Equivalent(EquivalentSupplement<'a>),
}

#[derive(Debug, Clone, Copy)]
pub struct DianExtensions<'a> {
    pub resolution: Option<&'a Resolution>,
    pub provider: &'a Party,
    pub software_id: &'a str,
    pub qr_code: &'a str,
    pub supplement: Option<Supplement<'a>>,
}

pub fn write_extensions(writer: &mut XmlWriter, extensions: &DianExtensions) {
    writer.element("ext:UBLExtensions", &[], |list| {
        write_extension(list, |content| {
            content.element("sts:DianExtensions", &[], |dian| {
                write_dian_extensions(dian, extensions);
            });
        });
        match extensions.supplement {
            Some(Supplement::Health(collection)) => {
                write_extension(list, |content| {
                    write_health_collection(content, &collection);
                });
            }
            Some(Supplement::Event(event)) => {
                write_name_values(list, CUSTOM_TAG_GENERAL, event.group, event.values);
            }
            Some(
                Supplement::Export(_) | Supplement::PointOfSale(_) | Supplement::Equivalent(_),
            )
            | None => {}
        }
        list.element("ext:UBLExtension", &[], |extension| {
            extension.empty("ext:ExtensionContent", &[]);
        });
        match extensions.supplement {
            Some(Supplement::Export(supplement)) => {
                write_extension(list, |content| write_export_supplement(content, supplement));
            }
            Some(Supplement::PointOfSale(point_of_sale)) => {
                write_point_of_sale(list, point_of_sale);
            }
            Some(Supplement::Equivalent(equivalent)) => write_equivalent(list, equivalent),
            Some(Supplement::Health(_) | Supplement::Event(_)) | None => {}
        }
    });
}

fn write_equivalent(writer: &mut XmlWriter, equivalent: EquivalentSupplement) {
    write_manufacturer(writer, equivalent.manufacturer);
    match equivalent.detail {
        Some(EquivalentDetail::Cinema(showrooms)) => {
            cinema::write_showroom_information(writer, showrooms);
        }
        Some(EquivalentDetail::PublicShows(shows)) => {
            public_shows::write_public_shows_information(writer, shows);
        }
        Some(EquivalentDetail::Games(establishment)) => {
            games::write_establishment_information(writer, establishment);
        }
        Some(EquivalentDetail::LandPassengerTicket(ticket)) => {
            passenger_ticket::write_ticket_information(writer, ticket);
        }
        Some(EquivalentDetail::AirPassengerTicket(interoperability)) => {
            air_ticket::write_interoperability(writer, interoperability);
        }
        Some(EquivalentDetail::SecuritiesSettlement(settlement)) => {
            securities_settlement::write_settlement_information(writer, settlement);
        }
        Some(EquivalentDetail::PublicServices(services)) => {
            public_services::write_public_services(writer, services);
        }
        None => {}
    }
}

fn write_dian_extensions(writer: &mut XmlWriter, extensions: &DianExtensions) {
    let authorized = extensions
        .resolution
        .filter(|resolution| RESOLUTION_DOCUMENT_TYPES.contains(&resolution.type_document_id))
        .and_then(|resolution| {
            resolution
                .resolution
                .as_deref()
                .filter(|number| !number.is_empty())
                .map(|number| (resolution, number))
        });
    if let Some((resolution, number)) = authorized {
        write_invoice_control(writer, resolution, number);
    }
    writer.element("sts:InvoiceSource", &[], |source| {
        let attributes = [
            ("listAgencyID", "6"),
            (
                "listAgencyName",
                "United Nations Economic Commission for Europe",
            ),
            (
                "listSchemeURI",
                "urn:oasis:names:specification:ubl:codelist:gc:CountryIdentificationCode-2.1",
            ),
        ];
        source.leaf(
            "cbc:IdentificationCode",
            &attributes,
            &single_line(extensions.provider.country.code),
        );
    });
    writer.element("sts:SoftwareProvider", &[], |provider| {
        let party = extensions.provider;
        let dv = single_line(party.dv.as_deref().unwrap_or_default()).into_owned();
        let nit_like =
            [NIT_IDENTIFICATION, CITIZENSHIP_IDENTIFICATION].contains(&party.identification.id);
        let mut attributes = vec![DIAN_AGENCY[0], DIAN_AGENCY[1]];
        if nit_like {
            attributes.extend([("schemeID", dv.as_str()), ("schemeName", "31")]);
        } else {
            attributes.push(("schemeName", party.identification.code));
        }
        provider.leaf(
            "sts:ProviderID",
            &attributes,
            &single_line(&party.identification_number),
        );
        provider.leaf(
            "sts:SoftwareID",
            &DIAN_AGENCY,
            &single_line(extensions.software_id),
        );
    });
    writer.empty("sts:SoftwareSecurityCode", &DIAN_AGENCY);
    writer.element("sts:AuthorizationProvider", &[], |provider| {
        provider.leaf(
            "sts:AuthorizationProviderID",
            &DIAN_IDENTIFICATION,
            DIAN_NIT,
        );
    });
    writer.leaf("sts:QRCode", &[], extensions.qr_code);
}

fn write_invoice_control(writer: &mut XmlWriter, resolution: &Resolution, number: &str) {
    writer.element("sts:InvoiceControl", &[], |control| {
        control.leaf("sts:InvoiceAuthorization", &[], &single_line(number));
        control.element("sts:AuthorizationPeriod", &[], |period| {
            period.leaf(
                "cbc:StartDate",
                &[],
                &single_line(resolution.date_from.as_deref().unwrap_or_default()),
            );
            period.leaf(
                "cbc:EndDate",
                &[],
                &single_line(resolution.date_to.as_deref().unwrap_or_default()),
            );
        });
        control.element("sts:AuthorizedInvoices", &[], |invoices| {
            if let Some(prefix) = resolution
                .prefix
                .as_deref()
                .filter(|prefix| !prefix.is_empty())
            {
                invoices.leaf("sts:Prefix", &[], &single_line(prefix));
            }
            invoices.leaf("sts:From", &[], &resolution.from.to_string());
            invoices.leaf("sts:To", &[], &resolution.to.to_string());
        });
    });
}

fn write_export_supplement(writer: &mut XmlWriter, supplement: &ExportSupplement) {
    let information = [
        (
            "Responsable/Encargado",
            text(supplement.responsible_incharge.as_ref()),
        ),
        ("Lugar de Salida", text(supplement.departure_place.as_ref())),
        ("Medio de transporte", text(supplement.conveyance.as_ref())),
        (
            "Tipo de Doc.de transporte",
            text(supplement.transport_document_type.as_ref()),
        ),
        (
            "N° de Doc. de transporte",
            text(supplement.transport_document_number.as_ref()),
        ),
        (
            "Transportadora o Tramitadora",
            text(supplement.transporter_processor.as_ref()),
        ),
        (
            "País de Origen de la M/cia",
            text(supplement.merchandise_origin_country.as_ref()),
        ),
        ("Destino", text(supplement.destination.as_ref())),
        ("Términos de pago", text(supplement.payment_means.as_ref())),
        ("Seguro", text(supplement.insurance_carrier.as_ref())),
        ("Observaciones", text(supplement.observations.as_ref())),
    ];
    let totals = [
        ("FctConvCop", text(supplement.conversion_factor.as_ref())),
        ("MonedaCop", text(supplement.currency.as_ref())),
        ("SubTotalCop", text(supplement.subtotal.as_ref())),
        (
            "DescuentoDetalleCop",
            text(supplement.line_discounts.as_ref()),
        ),
        ("RecargoDetalleCop", text(supplement.line_charges.as_ref())),
        (
            "TotalBrutoFacturaCop",
            text(supplement.gross_total.as_ref()),
        ),
        ("TotIvaCop", text(supplement.value_added_tax.as_ref())),
        ("TotIncCop", text(supplement.consumption_tax.as_ref())),
        ("TotBolCop", text(supplement.plastic_bag_tax.as_ref())),
        ("ImpOtroCop", text(supplement.other_taxes.as_ref())),
        ("MntImpCop", text(supplement.taxes.as_ref())),
        ("TotalNetoFacturaCop", text(supplement.net_total.as_ref())),
        ("MntDctoCop", text(supplement.discounts.as_ref())),
        ("MntRcgoCop", text(supplement.charges.as_ref())),
        ("VlrPagarCop", text(supplement.payable.as_ref())),
        ("ReteFueCop", text(supplement.income_withholding.as_ref())),
        ("ReteIvaCop", text(supplement.vat_withholding.as_ref())),
        ("ReteIcaCop", text(supplement.ica_withholding.as_ref())),
        ("TotAnticiposCop", text(supplement.prepayments.as_ref())),
    ];
    writer.element(CUSTOM_TAG_GENERAL, &[], |custom| {
        custom.element("Interoperabilidad", &[], |interoperability| {
            interoperability.element("Group", &[("schemeName", "Exportación")], |group| {
                group.element(
                    "Collection",
                    &[("schemeName", "DATOS ADICIONALES")],
                    |collection| {
                        for (name, value) in &information {
                            collection.element("AdditionalInformation", &[], |entry| {
                                entry.leaf("name", &[], name);
                                entry.leaf("value", &[], value);
                            });
                        }
                    },
                );
            });
        });
        custom.element("TotalesCop", &[], |section| {
            for (name, value) in &totals {
                section.leaf(name, &[], value);
            }
        });
    });
}

fn write_extension(writer: &mut XmlWriter, content: impl FnOnce(&mut XmlWriter)) {
    writer.element("ext:UBLExtension", &[], |extension| {
        extension.element("ext:ExtensionContent", &[], content);
    });
}

fn text(value: Option<&Text>) -> &str {
    value.map_or("", Text::as_str)
}

fn write_required(writer: &mut XmlWriter, name: &str, value: Option<&Text>) {
    writer.leaf(name, &[], &single_line(text(value)));
}

fn write_optional(
    writer: &mut XmlWriter,
    name: &str,
    attributes: &[Attribute],
    value: Option<&Text>,
) {
    if let Some(value) = value {
        writer.leaf(name, attributes, &single_line(value.as_str()));
    }
}

fn write_pairs(writer: &mut XmlWriter, pairs: &[(&str, &str)]) {
    for (name, value) in pairs {
        writer.leaf("Name", &[], name);
        writer.leaf("Value", &[], &single_line(value));
    }
}

fn write_name_values(
    writer: &mut XmlWriter,
    group: &str,
    information: &str,
    pairs: &[(&str, &str)],
) {
    write_extension(writer, |content| {
        content.element(group, &[], |group| {
            group.element(information, &[], |entries| write_pairs(entries, pairs));
        });
    });
}

fn write_manufacturer(writer: &mut XmlWriter, manufacturer: &SoftwareManufacturer) {
    write_name_values(
        writer,
        "FabricanteSoftware",
        "InformacionDelFabricanteDelSoftware",
        &[
            ("NombreApellido", text(manufacturer.name.as_ref())),
            ("RazonSocial", text(manufacturer.business_name.as_ref())),
            ("NombreSoftware", text(manufacturer.software_name.as_ref())),
        ],
    );
}

fn write_point_of_sale(writer: &mut XmlWriter, point_of_sale: PointOfSale) {
    write_manufacturer(writer, point_of_sale.manufacturer);
    let benefits = point_of_sale.buyer_benefits;
    write_name_values(
        writer,
        "VeneficiosComprador",
        "InformacionVeneficiosComprador",
        &[
            ("Codigo", text(benefits.code.as_ref())),
            ("NombresApellidos", text(benefits.name.as_ref())),
            ("Puntos", text(benefits.points.as_ref())),
        ],
    );
    let register = point_of_sale.cash_register;
    write_name_values(
        writer,
        "PuntoVenta",
        "InformacionCajaVenta",
        &[
            ("PlacaCaja", text(register.plate_number.as_ref())),
            ("UbicaciónCaja", text(register.location.as_ref())),
            ("Cajero", text(register.cashier.as_ref())),
            ("TipoCaja", text(register.cash_type.as_ref())),
            ("CódigoVenta", text(register.sales_code.as_ref())),
            ("SubTotal", text(register.subtotal.as_ref())),
        ],
    );
}
