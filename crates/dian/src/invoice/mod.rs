use serde::Deserialize;

use crate::catalog::{self, DocumentType};
use crate::charges::{ChargeContext, write_allowance_charges};
use crate::extensions::{
    BuyerBenefits, CashRegister, DianExtensions, EstablishmentInformation, ExportSupplement,
    Interoperability, PublicService, PublicShowInformation, Resolution, SettlementInformation,
    ShowroomInformation, SoftwareManufacturer, Supplement, TicketInformation, write_extensions,
};
use crate::fields::{Identifier, Text};
use crate::header::{
    DocumentError, DocumentHeader, Heading, Issuer, Moment, operation, write_heading,
};
use crate::health::{HealthCollection, HealthFields};
use crate::lines::{
    ChargeIdentification, InvoiceLine, LineContext, LineNumbering, write_invoice_lines,
};
use crate::parties::{
    Counterparty, Customer, DIAN_AGENCY, DocumentParties, Establishment, Party, document_types,
    write_document_parties,
};
use crate::payments::{
    ExchangeRate, PrepaidIdentity, PrepaidPayment, write_payment_exchange_rate,
    write_payment_means, write_payment_terms, write_prepaid_payment,
};
use crate::references::{
    ContingencyReference, InvoicePeriod, write_additional_document_reference,
    write_contingency_reference, write_invoice_period, write_order_reference,
};
use crate::taxes::{write_tax_totals, write_withholding_tax_totals};
use crate::totals::{LegalMonetaryTotals, write_monetary_total};
use crate::ubl::{Attribute, XmlWriter, single_line, ubl_root};

mod equivalent;

use equivalent::Equivalent;

const SALE_PROFILE: &str = "DIAN 2.1: Factura Electrónica de Venta";
const SUPPORT_PROFILE: &str =
    "DIAN 2.1: documento soporte en adquisiciones efectuadas a no obligados a facturar.";
const RESIDENT_OPERATION: u32 = 23;
const PESO: u32 = 35;
const UNIT_RATE: &str = "1";
const ROOT_ATTRIBUTES: [Attribute; 10] = ubl_root!("Invoice", "     ");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvoiceOperation {
    Standard,
    Aiu,
    Mandate,
    Transport,
}

impl InvoiceOperation {
    const fn default_operation(self) -> u32 {
        match self {
            Self::Standard => 10,
            Self::Aiu => 9,
            Self::Mandate => 11,
            Self::Transport => 21,
        }
    }

    const fn numbering(self) -> LineNumbering {
        match self {
            Self::Standard | Self::Aiu => LineNumbering::Plain,
            Self::Mandate => LineNumbering::Mandate,
            Self::Transport => LineNumbering::Transport,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Template {
    Sale,
    Export,
    Transcription,
    DianContingency,
    Support,
    Equivalent(Equivalent),
}

impl Template {
    fn of(document_type: &DocumentType) -> Option<Self> {
        match document_type.code {
            "01" => Some(Self::Sale),
            "02" => Some(Self::Export),
            "03" => Some(Self::Transcription),
            "04" => Some(Self::DianContingency),
            "05" => Some(Self::Support),
            code => Equivalent::of(code).map(Self::Equivalent),
        }
    }

    const fn equivalent(self) -> Option<Equivalent> {
        match self {
            Self::Equivalent(equivalent) => Some(equivalent),
            Self::Sale
            | Self::Export
            | Self::Transcription
            | Self::DianContingency
            | Self::Support => None,
        }
    }

    const fn defines_due_date(self) -> bool {
        match self.equivalent() {
            Some(equivalent) => equivalent.defines_due_date(),
            None => true,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Delivery {
    pub address: Option<Text>,
    pub actual_delivery_date: Option<Text>,
    pub municipality_id: Option<Identifier>,
    pub country_id: Option<Identifier>,
    pub language_id: Option<Identifier>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct DeliveryTerms {
    pub special_terms: Option<Text>,
    pub loss_risk_responsibility_code: Option<Text>,
    pub loss_risk: Option<Text>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct InvoiceRequest {
    #[serde(flatten)]
    pub header: DocumentHeader,
    #[serde(flatten)]
    pub contingency: ContingencyReference,
    pub k_supplement: Option<ExportSupplement>,
    #[serde(default)]
    pub deliveryterms: DeliveryTerms,
    #[serde(rename = "noteAIU")]
    pub note_aiu: Option<Text>,
    pub due_date: Option<Text>,
    pub postal_zone_code: Option<Text>,
    #[serde(default)]
    pub software_manufacturer: SoftwareManufacturer,
    #[serde(default)]
    pub buyer_benefits: BuyerBenefits,
    #[serde(default)]
    pub cash_information: CashRegister,
    #[serde(default)]
    pub ticket_information: TicketInformation,
    #[serde(default)]
    pub showroom_information: Vec<ShowroomInformation>,
    #[serde(default)]
    pub public_shows_information: Vec<PublicShowInformation>,
    #[serde(default)]
    pub establishment_information: EstablishmentInformation,
    pub interoperability: Option<Interoperability>,
    #[serde(default)]
    pub settlement_information: SettlementInformation,
    #[serde(default)]
    pub public_services: Vec<PublicService>,
    pub stratum_id: Option<Text>,
    pub type_use_id: Option<Identifier>,
    pub contract_number: Option<Text>,
    pub tax_point_date: Option<Text>,
    pub payment_reference: Option<Text>,
    pub invoice_period: Option<InvoicePeriod>,
    pub delivery: Option<Delivery>,
    pub deliveryparty: Option<Customer>,
    pub prepaid_payment: Option<PrepaidPayment>,
    #[serde(default)]
    pub prepaid_payments: Vec<PrepaidPayment>,
    pub health_fields: Option<HealthFields>,
    pub legal_monetary_totals: LegalMonetaryTotals,
    pub invoice_lines: Vec<InvoiceLine>,
}

pub fn render_invoice(
    request: &InvoiceRequest,
    operation: InvoiceOperation,
    issuer: &Issuer,
    resolution: &Resolution,
    today: Moment,
) -> Result<String, DocumentError> {
    let header = &request.header;
    let (document_type, template) = catalog::type_documents()
        .get(header.type_document_id.0)
        .and_then(|document_type| {
            Template::of(document_type).map(|template| (document_type, template))
        })
        .ok_or(DocumentError::UnknownDocumentType(
            header.type_document_id.0,
        ))?;
    let health = match &request.health_fields {
        Some(fields) => Some(Health {
            operation: fields.operation()?,
            collection: fields.collection()?,
        }),
        None => None,
    };
    let draft = Draft {
        health,
        ..Draft::new(
            request,
            operation,
            issuer,
            resolution,
            today,
            document_type,
            template,
        )
    };
    Ok(XmlWriter::document(
        "Invoice",
        &ROOT_ATTRIBUTES,
        |invoice| draft.write(invoice),
    ))
}

#[derive(Debug, Clone, Copy)]
struct Health<'a> {
    operation: &'static str,
    collection: Option<HealthCollection<'a>>,
}

struct Draft<'a> {
    request: &'a InvoiceRequest,
    health: Option<Health<'a>>,
    operation: InvoiceOperation,
    issuer: &'a Issuer<'a>,
    resolution: &'a Resolution,
    today: Moment<'a>,
    moment: Moment<'a>,
    document_type: &'static DocumentType,
    template: Template,
    company: Party,
    counterparty: Party,
    document_currency: &'a str,
    exchange: Option<ExchangeRate<'a>>,
}

impl<'a> Draft<'a> {
    fn new(
        request: &'a InvoiceRequest,
        operation: InvoiceOperation,
        issuer: &'a Issuer<'a>,
        resolution: &'a Resolution,
        today: Moment<'a>,
        document_type: &'static DocumentType,
        template: Template,
    ) -> Self {
        let header = &request.header;
        let currency = issuer.currency.code;
        let foreign = match template {
            Template::Export => None,
            Template::Support => header
                .foreign_currency()
                .or_else(|| catalog::type_currencies().get(PESO)),
            _ => header.foreign_currency(),
        };
        let exchange = match (template, header.idcurrency) {
            (Template::Export, _) => None,
            (Template::Support, None) => foreign.map(|source| ExchangeRate {
                source_currency: source.code,
                target_currency: currency,
                rate: UNIT_RATE,
                date: today.date,
            }),
            _ => header.exchange_rate(currency),
        };
        Self {
            request,
            health: None,
            operation,
            issuer,
            resolution,
            today,
            moment: header.moment(today),
            document_type,
            template,
            company: issuer.company.party(),
            counterparty: header.counterparty.party(),
            document_currency: foreign.map_or(currency, |code| code.code),
            exchange,
        }
    }

    fn write(&self, invoice: &mut XmlWriter) {
        self.write_preamble(invoice);
        self.write_references(invoice);
        let header = &self.request.header;
        let establishment = Establishment {
            postal_zone_code: self
                .request
                .postal_zone_code
                .as_ref()
                .map(|code| code.0.clone()),
            ..header.establishment()
        };
        write_document_parties(
            invoice,
            &DocumentParties {
                company: &self.company,
                establishment: &establishment,
                counterparty: &self.counterparty,
                role: match self.template {
                    Template::Support => Counterparty::Seller,
                    Template::Equivalent(equivalent) => equivalent.buyer(),
                    _ => Counterparty::Customer,
                },
                document_type: self.document_type.id,
                prefix: self.resolution.prefix.as_deref().unwrap_or_default(),
                economic_activity: header.actividadeconomica.as_ref().map(Text::as_str),
                stratum: self.request.stratum_id.as_ref().map(Text::as_str),
                use_type: self
                    .request
                    .type_use_id
                    .and_then(|id| catalog::type_uses().get(id.0))
                    .map(|kind| kind.code),
                customer_account: self.request.contract_number.as_ref().map(Text::as_str),
            },
        );
        if self.template == Template::Export {
            write_delivery_terms(invoice, &self.request.deliveryterms);
        }
        if let (Some(delivery), Some(receiver)) =
            (&self.request.delivery, &self.request.deliveryparty)
        {
            write_delivery(invoice, delivery, &receiver.party(), self.today.date);
        }
        self.write_settlement(invoice);
        self.write_totals_and_lines(invoice);
    }

    fn supplement(&self) -> Option<Supplement<'_>> {
        if let Some(equivalent) = self.template.equivalent() {
            return Some(equivalent.supplement(self.request));
        }
        if let Some(collection) = self.health.and_then(|health| health.collection) {
            return Some(Supplement::Health(collection));
        }
        self.request.k_supplement.as_ref().map(Supplement::Export)
    }

    fn customization(&self) -> &'static str {
        let default_operation = match self.template {
            Template::Support => RESIDENT_OPERATION,
            Template::Equivalent(equivalent) => equivalent.default_operation(),
            _ => self.operation.default_operation(),
        };
        self.health.map_or_else(
            || {
                self.request
                    .header
                    .operation_code(operation(default_operation))
            },
            |health| health.operation,
        )
    }

    fn public_services(&self) -> bool {
        self.template == Template::Equivalent(Equivalent::PublicServices)
    }

    fn write_preamble(&self, invoice: &mut XmlWriter) {
        let header = &self.request.header;
        let customization = self.customization();
        let profile = match self.template {
            Template::Support => SUPPORT_PROFILE,
            Template::Equivalent(equivalent) => equivalent.profile(customization),
            _ => SALE_PROFILE,
        };
        write_extensions(
            invoice,
            &DianExtensions {
                resolution: Some(self.resolution),
                provider: &self.company,
                software_id: self.issuer.software_id,
                qr_code: &self.issuer.qr_code(),
                supplement: self.supplement(),
            },
        );
        write_heading(
            invoice,
            &Heading {
                customization,
                profile,
                environment: self.issuer.environment.code,
                id: &self.resolution.consecutive(header.number.as_str()),
                algorithm: self.document_type.algorithm,
                date: self.moment.date,
                time: self.moment.time,
            },
        );
        if self.template.defines_due_date()
            && let Some(due_date) = &self.request.due_date
        {
            invoice.leaf("cbc:DueDate", &[], &single_line(due_date.as_str()));
        }
        invoice.leaf(
            "cbc:InvoiceTypeCode",
            &[],
            &single_line(self.document_type.code),
        );
        if let Some(notes) = &header.notes {
            invoice.leaf("cbc:Note", &[], &single_line(notes.as_str()));
        }
        let public_services = self.public_services();
        if public_services && let Some(date) = &self.request.tax_point_date {
            invoice.leaf("cbc:TaxPointDate", &[], &single_line(date.as_str()));
        }
        invoice.leaf(
            "cbc:DocumentCurrencyCode",
            &[],
            &single_line(self.document_currency),
        );
        if public_services && let Some(reference) = &self.request.payment_reference {
            invoice.leaf(
                "cbc:AccountingCostCode",
                &[],
                &single_line(reference.as_str()),
            );
        }
        invoice.leaf(
            "cbc:LineCountNumeric",
            &[],
            &self.request.invoice_lines.len().to_string(),
        );
        if let Some(fields) = &self.request.health_fields {
            write_invoice_period(invoice, &fields.period());
        }
        if public_services && let Some(period) = &self.request.invoice_period {
            write_invoice_period(invoice, period);
        }
    }

    fn write_references(&self, invoice: &mut XmlWriter) {
        let header = &self.request.header;
        if self.template == Template::Transcription {
            write_contingency_reference(invoice, &self.request.contingency);
        }
        if self.template != Template::Support
            && let Some(order) = &header.order_reference
        {
            write_order_reference(invoice, order);
        }
        if !matches!(self.template, Template::Transcription | Template::Support)
            && let Some(additional) = &header.additional_document_reference
        {
            write_additional_document_reference(invoice, additional);
        }
    }

    fn write_settlement(&self, invoice: &mut XmlWriter) {
        let header = &self.request.header;
        let forms = header.payment_form.or_default();
        write_payment_means(invoice, &forms, self.moment.date);
        if !matches!(self.template, Template::Export | Template::Equivalent(_)) {
            write_payment_terms(invoice, &forms);
        }
        if let Some(prepaid) = &self.request.prepaid_payment {
            let identity = if self.health.is_some() {
                PrepaidIdentity::SchemeIsPaymentType
            } else {
                PrepaidIdentity::Plain
            };
            write_prepaid_payment(invoice, self.document_currency, prepaid, identity);
        }
        let listed = if self.health.is_some() {
            PrepaidIdentity::SchemeIsPaymentType
        } else {
            PrepaidIdentity::SchemeIsIdentifier
        };
        for prepaid in &self.request.prepaid_payments {
            write_prepaid_payment(invoice, self.document_currency, prepaid, listed);
        }
        let equivalent = self.template.equivalent();
        let charges = ChargeContext {
            currency: self.issuer.currency.code,
            equivalent_document: equivalent.is_some(),
            numbered_scheme: equivalent.is_some_and(Equivalent::classifies_charges),
        };
        write_allowance_charges(invoice, charges, &header.allowance_charges);
        if let Some(exchange) = &self.exchange {
            write_payment_exchange_rate(invoice, exchange);
        }
    }

    fn write_totals_and_lines(&self, invoice: &mut XmlWriter) {
        let header = &self.request.header;
        let currency = self.issuer.currency.code;
        write_tax_totals(invoice, currency, &header.tax_totals);
        write_withholding_tax_totals(
            invoice,
            self.document_currency,
            &header.with_holding_tax_total,
        );
        write_monetary_total(
            invoice,
            "LegalMonetaryTotal",
            currency,
            &self.request.legal_monetary_totals,
        );
        let aiu = self.operation == InvoiceOperation::Aiu;
        let equivalent = self.template.equivalent();
        let customization = self.customization();
        let lines = LineContext {
            currency,
            numbering: if equivalent.is_some_and(|kind| kind.mandates(customization)) {
                LineNumbering::Mandate
            } else {
                self.operation.numbering()
            },
            charge_identification: if equivalent.is_some_and(Equivalent::classifies_charges) {
                ChargeIdentification::WithScheme
            } else {
                ChargeIdentification::Plain
            },
            equivalent_document: equivalent.is_some(),
            public_services: self.public_services(),
            support_document: self.document_type.id == document_types::SUPPORT_DOCUMENT,
            service_contract_note: self
                .request
                .note_aiu
                .as_ref()
                .map(Text::as_str)
                .filter(|_| aiu),
        };
        write_invoice_lines(invoice, lines, &self.request.invoice_lines);
    }
}

fn write_delivery_terms(writer: &mut XmlWriter, terms: &DeliveryTerms) {
    let text =
        |value: &Option<Text>| single_line(value.as_ref().map_or("", Text::as_str)).into_owned();
    writer.element("cac:DeliveryTerms", &[], |element| {
        element.leaf("cbc:SpecialTerms", &[], &text(&terms.special_terms));
        element.leaf(
            "cbc:LossRiskResponsibilityCode",
            &[],
            &text(&terms.loss_risk_responsibility_code),
        );
        element.leaf("cbc:LossRisk", &[], &text(&terms.loss_risk));
    });
}

fn write_delivery(writer: &mut XmlWriter, delivery: &Delivery, receiver: &Party, today: &str) {
    let place = Customer {
        address: delivery.address.clone(),
        municipality_id: delivery.municipality_id,
        country_id: delivery.country_id,
        language_id: delivery.language_id,
        ..Customer::default()
    }
    .party();
    writer.element("cac:Delivery", &[], |element| {
        element.leaf(
            "cbc:ActualDeliveryDate",
            &[],
            &single_line(
                delivery
                    .actual_delivery_date
                    .as_ref()
                    .map_or(today, Text::as_str),
            ),
        );
        element.element("cac:DeliveryAddress", &[], |address| {
            write_address_body(address, &place);
        });
        element.element("cac:DeliveryParty", &[], |party| {
            write_delivery_party(party, receiver);
        });
    });
}

fn write_address_body(writer: &mut XmlWriter, party: &Party) {
    writer.leaf(
        "cbc:ID",
        &[],
        &single_line(party.location.municipality.code),
    );
    writer.leaf(
        "cbc:CityName",
        &[],
        &single_line(party.location.municipality.name),
    );
    writer.leaf(
        "cbc:CountrySubentity",
        &[],
        &single_line(party.location.department.name),
    );
    writer.leaf(
        "cbc:CountrySubentityCode",
        &[],
        &single_line(party.location.department.code),
    );
    writer.element("cac:AddressLine", &[], |line| {
        line.leaf(
            "cbc:Line",
            &[],
            &single_line(party.address.as_deref().unwrap_or_default()),
        );
    });
    writer.element("cac:Country", &[], |country| {
        country.leaf(
            "cbc:IdentificationCode",
            &[],
            &single_line(party.country.code),
        );
        country.leaf(
            "cbc:Name",
            &[("languageID", party.language.code)],
            &single_line(party.country.name),
        );
    });
}

fn write_delivery_party(writer: &mut XmlWriter, party: &Party) {
    let dv = single_line(party.dv.as_deref().unwrap_or_default()).into_owned();
    let identification = [
        DIAN_AGENCY[0],
        DIAN_AGENCY[1],
        ("schemeID", dv.as_str()),
        ("schemeName", party.identification.code),
    ];
    let number = single_line(&party.identification_number).into_owned();
    if party.organization.code == "2" {
        writer.element("cac:PartyIdentification", &[], |element| {
            element.leaf("cbc:ID", &identification, &number);
        });
    }
    writer.element("cac:PartyName", &[], |element| {
        element.leaf("cbc:Name", &[], &single_line(&party.name));
    });
    writer.element("cac:PhysicalLocation", &[], |location| {
        location.element("cac:Address", &[], |address| {
            write_address_body(address, party);
        });
    });
    writer.element("cac:PartyTaxScheme", &[], |scheme| {
        scheme.leaf("cbc:RegistrationName", &[], &single_line(&party.name));
        scheme.leaf("cbc:CompanyID", &identification, &number);
        scheme.leaf(
            "cbc:TaxLevelCode",
            &[("listName", party.regime.code)],
            &single_line(&party.liability_code),
        );
        scheme.element("cac:RegistrationAddress", &[], |address| {
            write_address_body(address, party);
        });
        scheme.element("cac:TaxScheme", &[], |tax| {
            tax.leaf("cbc:ID", &[], &single_line(party.tax.code));
            tax.leaf("cbc:Name", &[], &single_line(party.tax.name));
        });
    });
    writer.element("cac:PartyLegalEntity", &[], |entity| {
        entity.leaf("cbc:RegistrationName", &[], &single_line(&party.name));
        entity.leaf("cbc:CompanyID", &identification, &number);
        entity.element("cac:CorporateRegistrationScheme", &[], |registration| {
            registration.leaf(
                "cbc:Name",
                &[],
                &single_line(party.merchant_registration.as_deref().unwrap_or_default()),
            );
        });
    });
    writer.element("cac:Contact", &[], |contact| {
        contact.leaf(
            "cbc:Telephone",
            &[],
            &single_line(party.phone.as_deref().unwrap_or_default()),
        );
        contact.leaf(
            "cbc:ElectronicMail",
            &[],
            &single_line(party.email.as_deref().unwrap_or_default()),
        );
    });
}
