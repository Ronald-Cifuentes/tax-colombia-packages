use std::collections::BTreeMap;

use roxmltree::{Document, Node};
use serde::Deserialize;

use crate::catalog::{self, Code, Tax};
use crate::extensions::{DianExtensions, Supplement, write_extensions};
use crate::fields::{Flag, Identifier, Text};
use crate::header::{DocumentError, Heading, Issuer, Moment, write_heading_with_operation_scheme};
use crate::parties::{Party, check_digit};
use crate::ubl::{Attribute, XmlWriter, single_line};

mod mandate;
mod participants;
mod radian;

pub use mandate::{Mandate, MandatePower};
pub use participants::{EventParty, EventPerson};
pub use radian::{Evidence, ReferencedDocument};

use participants::{Participant, write_party_tax_scheme};

const PROFILE: &str = "DIAN 2.1: ApplicationResponse de la Factura Electrónica de Venta";
const CUSTOMIZATION: &str = "1";
const APPLICATION_RESPONSE: u32 = 8;
const TACIT_ACCEPTANCE: u32 = 5;
const NIT_SCHEME: &str = "31";
const UNSPECIFIED_IDENTIFICATION: &str = "13";
const NOT_APPLICABLE_LIABILITY: u32 = 117;
const VALUE_ADDED_TAX: u32 = 1;
const VAT_RESPONSIBLE: u32 = 1;
const LEGAL_ENTITY: &str = "1";
const DIAN_LEGAL_NAME: &str =
    "Unidad Administrativa Especial Dirección de Impuestos y Aduanas Nacionales";
const DIAN_NIT: &str = "800197268";
const DIAN_CHECK_DIGIT: &str = "4";
const ADMINISTRATOR: &str = "ADMINISTRADOR";
const ADMINISTRATIVE: &str = "ADMINISTRATIVA";
const REFERENCED_ALGORITHM: &str = "CUFE-SHA384";
const ROOT_ATTRIBUTES: [Attribute; 9] = [
    ("xmlns:ds", crate::ubl::XMLDSIG),
    ("xmlns:xades", crate::ubl::XADES),
    ("xmlns:cbc", crate::ubl::BASIC_COMPONENTS),
    ("xmlns:ext", crate::ubl::EXTENSION_COMPONENTS),
    ("xmlns:xades141", crate::ubl::XADES141),
    ("xmlns:sts", crate::ubl::DIAN_STRUCTURES),
    ("xmlns:cac", crate::ubl::AGGREGATE_COMPONENTS),
    ("xmlns:xsi", crate::ubl::SCHEMA_INSTANCE),
    (
        "xmlns",
        "urn:oasis:names:specification:ubl:schema:xsd:ApplicationResponse-2",
    ),
];
const CAC: &str = crate::ubl::AGGREGATE_COMPONENTS;
const CBC: &str = crate::ubl::BASIC_COMPONENTS;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct IssuerParty {
    pub identification_number: Option<Text>,
    pub first_name: Option<Text>,
    pub last_name: Option<Text>,
    pub organization_department: Option<Text>,
    pub job_title: Option<Text>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EventRequest {
    pub event_id: Identifier,
    pub type_rejection_id: Option<Identifier>,
    pub issuer_party: Option<IssuerParty>,
    #[serde(default)]
    pub resend_consecutive: Flag,
    pub number: Option<Text>,
    pub event_operation_id: Option<Identifier>,
    pub operation_scheme_id: Option<Text>,
    pub response_list_id: Option<Text>,
    pub effective_date: Option<Text>,
    pub due_date: Option<Text>,
    #[serde(default)]
    pub notes: Vec<Text>,
    #[serde(default)]
    pub sender_legal_entities: Vec<EventParty>,
    #[serde(default)]
    pub sender_people: Vec<EventPerson>,
    pub receiver: Option<EventParty>,
    #[serde(default)]
    pub receiver_legal_entities: Vec<EventParty>,
    pub referenced_event: Option<ReferencedDocument>,
    pub attachment: Option<Text>,
    #[serde(default)]
    pub reference_issuers: Vec<EventParty>,
    #[serde(default)]
    pub issuer_legal_entities: Vec<EventParty>,
    #[serde(default)]
    pub evidences: Vec<Evidence>,
    pub mandate: Option<Mandate>,
    #[serde(default)]
    pub extension_values: BTreeMap<String, Text>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceivedInvoice {
    pub number: String,
    pub uuid: String,
    pub type_code: String,
    pub supplier_identification_number: String,
    pub supplier_name: String,
    pub supplier_organization: &'static str,
    pub supplier_regime: &'static str,
    pub customer_identification_number: String,
    pub customer_name: String,
}

impl ReceivedInvoice {
    pub fn from_attached_document(xml: &str) -> Result<Self, DocumentError> {
        let attached =
            Document::parse(xml).map_err(|error| DocumentError::Malformed(error.to_string()))?;
        if attached.root_element().tag_name().name() != "AttachedDocument" {
            return Err(DocumentError::Missing("AttachedDocument"));
        }
        let embedded = |root: &str| {
            let (opening, closing) = (format!("<{root}"), format!("</{root}>"));
            attached
                .descendants()
                .filter(Node::is_text)
                .filter_map(|node| node.text())
                .find(|text| text.contains(&opening) && text.contains(&closing))
        };
        embedded("ApplicationResponse").ok_or(DocumentError::Missing("ApplicationResponse"))?;
        let invoice = embedded("Invoice").ok_or(DocumentError::Missing("Invoice"))?;
        let document = Document::parse(invoice)
            .map_err(|error| DocumentError::Malformed(error.to_string()))?;
        Self::read(&document)
    }

    fn read(document: &Document) -> Result<Self, DocumentError> {
        let root = document.root_element();
        let prefix = first_text(document, "Prefix").unwrap_or_default();
        let number = if prefix.is_empty() {
            text_at(root, &[(CBC, "ID")])
        } else {
            document
                .descendants()
                .filter(|node| node.tag_name().name() == "ID")
                .filter_map(|node| node.text())
                .find(|id| id.contains(prefix))
        };
        let party_tax_scheme = |party, element| {
            [
                (CAC, party),
                (CAC, "Party"),
                (CAC, "PartyTaxScheme"),
                (CBC, element),
            ]
        };
        let account = first_text(document, "AdditionalAccountID").unwrap_or_default();
        let organization = catalog::type_organizations()
            .iter()
            .find(|organization| organization.code.starts_with(account))
            .ok_or(DocumentError::Missing("cbc:AdditionalAccountID"))?;
        let regime_name = document
            .descendants()
            .find(|node| node.tag_name().name() == "TaxLevelCode")
            .and_then(|node| node.attribute("listName"))
            .unwrap_or_default();
        let regime = catalog::type_regimes()
            .iter()
            .find(|regime| regime.code.starts_with(regime_name))
            .or_else(|| catalog::type_regimes().get(VAT_RESPONSIBLE))
            .map_or("", |regime| regime.code);
        let required = |value: Option<&str>, part| {
            value.map(str::to_owned).ok_or(DocumentError::Missing(part))
        };
        Ok(Self {
            number: required(number, "cbc:ID")?,
            uuid: required(first_text(document, "UUID"), "cbc:UUID")?,
            type_code: required(
                first_text(document, "InvoiceTypeCode"),
                "cbc:InvoiceTypeCode",
            )?,
            supplier_identification_number: required(
                text_at(
                    root,
                    &party_tax_scheme("AccountingSupplierParty", "CompanyID"),
                ),
                "supplier CompanyID",
            )?,
            supplier_name: required(
                first_text(document, "RegistrationName"),
                "cbc:RegistrationName",
            )?,
            supplier_organization: organization.code,
            supplier_regime: regime,
            customer_identification_number: required(
                text_at(
                    root,
                    &party_tax_scheme("AccountingCustomerParty", "CompanyID"),
                ),
                "customer CompanyID",
            )?,
            customer_name: required(
                text_at(
                    root,
                    &party_tax_scheme("AccountingCustomerParty", "RegistrationName"),
                ),
                "customer RegistrationName",
            )?,
        })
    }
}

fn first_text<'a>(document: &'a Document, name: &str) -> Option<&'a str> {
    document
        .descendants()
        .find(|node| node.tag_name().name() == name)
        .map(|node| node.text().unwrap_or_default())
}

fn text_at<'a>(root: Node<'a, 'a>, steps: &[(&str, &str)]) -> Option<&'a str> {
    steps
        .iter()
        .try_fold(root, |node, (namespace, name)| {
            node.children()
                .find(|child| child.has_tag_name((*namespace, *name)))
        })
        .map(|node| node.text().unwrap_or_default())
}

fn acceptance_receiver<'a>(
    invoice: &'a ReceivedInvoice,
    tacit: bool,
    check_digit: &'a str,
) -> Participant<'a> {
    if tacit {
        return Participant {
            name: DIAN_LEGAL_NAME,
            identification_number: DIAN_NIT,
            check_digit: DIAN_CHECK_DIGIT,
            identification: UNSPECIFIED_IDENTIFICATION,
            organization: LEGAL_ENTITY,
            tax_level: None,
            tax: value_added_tax(),
        };
    }
    let not_applicable = catalog::type_liabilities()
        .get(NOT_APPLICABLE_LIABILITY)
        .map_or("", |liability| liability.code);
    Participant {
        name: &invoice.supplier_name,
        identification_number: &invoice.supplier_identification_number,
        check_digit,
        identification: UNSPECIFIED_IDENTIFICATION,
        organization: invoice.supplier_organization,
        tax_level: Some((invoice.supplier_regime, not_applicable)),
        tax: value_added_tax(),
    }
}

fn tacit_acceptance_note(invoice: &ReceivedInvoice) -> String {
    format!(
        "Manifiesto bajo la gravedad de juramento que transcurridos 3 días hábiles contados desde la creación del Recibo de bienes y servicios, el adquirente {} identificado con NIT {} no manifestó expresamente la aceptación o rechazo de la referida factura, ni reclamó en contra de su contenido.",
        invoice.customer_name, invoice.customer_identification_number
    )
}

pub fn render_event(
    request: &EventRequest,
    invoice: &ReceivedInvoice,
    issuer: &Issuer,
    today: Moment,
) -> Result<String, DocumentError> {
    let event = catalog::events()
        .get(request.event_id.0)
        .ok_or(DocumentError::UnknownEvent(request.event_id.0))?;
    let rejection = request
        .type_rejection_id
        .map(|identifier| {
            catalog::type_rejections()
                .get(identifier.0)
                .ok_or(DocumentError::UnknownRejection(identifier.0))
        })
        .transpose()?;
    match radian::definition(event.code) {
        Some(definition) => radian::render(request, invoice, issuer, today, event, definition),
        None => Ok(render_acceptance(
            request, invoice, issuer, today, event, rejection,
        )),
    }
}

fn render_acceptance(
    request: &EventRequest,
    invoice: &ReceivedInvoice,
    issuer: &Issuer,
    today: Moment,
    event: &Code,
    rejection: Option<&Code>,
) -> String {
    let company = issuer.company.party();
    let sender = Participant {
        identification: NIT_SCHEME,
        tax_level: Some((company.regime.code, company.liability.code)),
        ..Participant::from(&company)
    };
    let tacit = event.id == TACIT_ACCEPTANCE;
    let receiver_digit = check_digit(&invoice.supplier_identification_number)
        .map(|digit| digit.to_string())
        .unwrap_or_default();
    let receiver = acceptance_receiver(invoice, tacit, &receiver_digit);
    let id = event_number(
        request,
        receiver.identification_number,
        invoice,
        event,
        today,
    );
    let tacit_note = tacit.then(|| tacit_acceptance_note(invoice));
    let notes: Vec<&str> = request
        .notes
        .iter()
        .map(Text::as_str)
        .chain(tacit_note.as_deref())
        .collect();
    let rejection_attributes =
        rejection.map(|rejection| [("listID", rejection.code), ("name", rejection.name)]);
    let attributes: &[Attribute] = rejection_attributes
        .as_ref()
        .map_or(&[], |attributes| attributes);
    let header = ResponseHeader {
        customization: CUSTOMIZATION,
        operation_scheme: None,
        id: &id,
        notes: &notes,
        supplement: None,
    };
    application_response(issuer, &company, today, &header, |response| {
        response.element("cac:SenderParty", &[], |party| {
            write_party_tax_scheme(party, &sender);
        });
        response.element("cac:ReceiverParty", &[], |party| {
            write_party_tax_scheme(party, &receiver);
        });
        response.element("cac:DocumentResponse", &[], |document| {
            write_response(document, event.code, attributes, event.name, None);
            write_document_reference(document, &invoice_key(invoice), |_| {});
            write_issuer_party(document, request.issuer_party.as_ref(), &sender);
        });
    })
}

#[derive(Debug, Clone, Copy)]
struct DocumentKey<'a> {
    number: &'a str,
    uuid: Option<(&'a str, &'a str)>,
    type_code: Option<&'a str>,
}

struct ResponseHeader<'a> {
    customization: &'a str,
    operation_scheme: Option<&'a str>,
    id: &'a str,
    notes: &'a [&'a str],
    supplement: Option<Supplement<'a>>,
}

fn application_response(
    issuer: &Issuer,
    provider: &Party,
    today: Moment,
    header: &ResponseHeader,
    body: impl FnOnce(&mut XmlWriter),
) -> String {
    let algorithm = catalog::type_documents()
        .get(APPLICATION_RESPONSE)
        .map_or("", |kind| kind.algorithm);
    let qr_code = issuer.qr_code();
    XmlWriter::document("ApplicationResponse", &ROOT_ATTRIBUTES, |response| {
        write_extensions(
            response,
            &DianExtensions {
                resolution: None,
                provider,
                software_id: issuer.software_id,
                qr_code: &qr_code,
                supplement: header.supplement,
            },
        );
        write_heading_with_operation_scheme(
            response,
            &Heading {
                customization: header.customization,
                profile: PROFILE,
                environment: issuer.environment.code,
                id: header.id,
                algorithm,
                date: today.date,
                time: today.time,
            },
            header.operation_scheme,
        );
        for note in header.notes {
            response.leaf("cbc:Note", &[], &single_line(note));
        }
        body(response);
    })
}

fn event_number(
    request: &EventRequest,
    receiver: &str,
    invoice: &ReceivedInvoice,
    event: &Code,
    today: Moment,
) -> String {
    let mut id = request.number.as_ref().map_or_else(
        || {
            [receiver, &invoice.number, event.code]
                .map(single_line)
                .concat()
        },
        |number| number.0.clone(),
    );
    if request.resend_consecutive.0 {
        id.push('-');
        id.extend(today.time.chars().last());
    }
    id
}

fn invoice_key(invoice: &ReceivedInvoice) -> DocumentKey<'_> {
    DocumentKey {
        number: &invoice.number,
        uuid: Some((REFERENCED_ALGORITHM, &invoice.uuid)),
        type_code: Some(&invoice.type_code),
    }
}

fn value_added_tax() -> &'static Tax {
    catalog::taxes()
        .get(VALUE_ADDED_TAX)
        .expect("the IVA tax is part of the embedded catalogs")
}

fn write_optional(writer: &mut XmlWriter, name: &str, value: Option<&str>) {
    if let Some(value) = value {
        writer.leaf(name, &[], &single_line(value));
    }
}

fn write_response(
    writer: &mut XmlWriter,
    code: &str,
    attributes: &[Attribute],
    description: &str,
    effective_date: Option<&str>,
) {
    writer.element("cac:Response", &[], |response| {
        response.leaf("cbc:ResponseCode", attributes, &single_line(code));
        response.leaf("cbc:Description", &[], &single_line(description));
        write_optional(response, "cbc:EffectiveDate", effective_date);
    });
}

fn write_document_reference(
    writer: &mut XmlWriter,
    key: &DocumentKey,
    details: impl FnOnce(&mut XmlWriter),
) {
    writer.element("cac:DocumentReference", &[], |reference| {
        reference.leaf("cbc:ID", &[], &single_line(key.number));
        if let Some((algorithm, uuid)) = key.uuid {
            reference.leaf("cbc:UUID", &[("schemeName", algorithm)], &single_line(uuid));
        }
        write_optional(reference, "cbc:DocumentTypeCode", key.type_code);
        details(reference);
    });
}

fn write_issuer_party(
    writer: &mut XmlWriter,
    issuer_party: Option<&IssuerParty>,
    sender: &Participant,
) {
    let text =
        |value: &Option<Text>| single_line(value.as_ref().map_or("", Text::as_str)).into_owned();
    writer.element("cac:IssuerParty", &[], |party| {
        party.element("cac:Person", &[], |person| {
            if let Some(issuer) = issuer_party {
                person.leaf(
                    "cbc:ID",
                    &[("schemeID", ""), ("schemeName", UNSPECIFIED_IDENTIFICATION)],
                    &text(&issuer.identification_number),
                );
                person.leaf("cbc:FirstName", &[], &text(&issuer.first_name));
                person.leaf("cbc:FamilyName", &[], &text(&issuer.last_name));
                person.leaf("cbc:JobTitle", &[], &text(&issuer.job_title));
                person.leaf(
                    "cbc:OrganizationDepartment",
                    &[],
                    &text(&issuer.organization_department),
                );
            } else {
                let attributes = [
                    ("schemeID", sender.check_digit),
                    ("schemeName", UNSPECIFIED_IDENTIFICATION),
                ];
                person.leaf(
                    "cbc:ID",
                    &attributes,
                    &single_line(sender.identification_number),
                );
                person.leaf("cbc:FirstName", &[], &single_line(sender.name));
                person.leaf("cbc:FamilyName", &[], &single_line(sender.name));
                person.leaf("cbc:JobTitle", &[], ADMINISTRATOR);
                person.leaf("cbc:OrganizationDepartment", &[], ADMINISTRATIVE);
            }
        });
    });
}
