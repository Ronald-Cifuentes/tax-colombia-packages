use serde::Deserialize;

use super::mandate::{self, MandateTerms};
use super::participants::{
    EventParty, EventPerson, Participant, write_event_party_tax_scheme, write_legal_entity,
    write_party_tax_scheme, write_person,
};
use super::{
    APPLICATION_RESPONSE, DIAN_CHECK_DIGIT, DIAN_NIT, DocumentKey, EventRequest, LEGAL_ENTITY,
    NIT_SCHEME, ReceivedInvoice, ResponseHeader, application_response, event_number, invoice_key,
    value_added_tax, write_document_reference, write_optional, write_response,
};
use crate::catalog::{self, Code, EventOperation};
use crate::extensions::{EventSupplement, Supplement};
use crate::fields::Text;
use crate::header::{DocumentError, Issuer, Moment};
use crate::ubl::{Attribute, XmlWriter, single_line};

const DIAN_NAME: &str = "Dirección de Impuestos y Aduanas Nacionales";
const EVENT_DOCUMENT: u32 = 14;
const PDF_FORMAT: &str = "Archivo. PDF";
const PDF_MIME: &str = "PDF";
const UTF_8: &str = "UTF-8";
const BASE64_UTF_8: &str = "base64, UTF-8";
const COURT_ORDER: &str = "Mandamiento de pago emitido por un Juez PDF";

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ReferencedDocument {
    pub number: Text,
    pub uuid: Text,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Evidence {
    pub number: Text,
    pub content: Text,
    #[serde(default)]
    pub notaries: Vec<EventPerson>,
    pub effective_date: Option<Text>,
}

#[derive(Debug, Clone, Copy)]
enum Recipient {
    Dian,
    Party,
}

#[derive(Debug, Clone, Copy)]
enum Reference {
    Invoice,
    Event,
    Mandate,
}

#[derive(Debug)]
struct Extension {
    group: &'static str,
    names: &'static [&'static str],
}

#[derive(Debug)]
struct EvidenceKind {
    description: &'static str,
    filename: &'static str,
    encoding: &'static str,
    statement: &'static str,
}

#[derive(Debug)]
pub(super) struct Radian {
    code: &'static str,
    recipient: Recipient,
    reference: Reference,
    extension: Option<&'static Extension>,
    evidences: &'static [EvidenceKind],
}

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Validity<'a> {
    pub start: Option<&'a str>,
    pub end: Option<&'a str>,
    pub code: Option<&'a str>,
    pub description: Option<&'a str>,
}

const AVAL: Extension = Extension {
    group: "InformacionAvalar",
    names: &["ValorFEVavala"],
};
const REGISTRATION: Extension = Extension {
    group: "ConstanciadePagos",
    names: &["ValorFEV-TV", "ValorPagado", "NuevoValorTV"],
};
const NEGOTIATION: Extension = Extension {
    group: "InformacionNegociacion",
    names: &[
        "ValorTotalEndoso",
        "PrecioPagarseFEV",
        "TasaDescuento",
        "MedioPago",
    ],
};
const ENDORSEMENT_TOTAL: Extension = Extension {
    group: "InformacionNegociacion",
    names: &["ValorTotalEndoso"],
};
const LIMITATION: Extension = Extension {
    group: "InformacionMedidaCautelar",
    names: &["MontoMedidaCautelar"],
};
const LIMITATION_TERMINATION: Extension = Extension {
    group: "InformacionMedidaCautelar",
    names: &["ValorDeuda", "ValorLimitación"],
};
const PAYMENT: Extension = Extension {
    group: "InformacionPagos",
    names: &["ValorActualTituloValor", "ValorPendienteTituloValor"],
};
const PAYMENT_REPORT: Extension = Extension {
    group: "InformacionParaelPago",
    names: &["ValorFEV-TV"],
};
const PROTEST: Extension = Extension {
    group: "InformacionProtesto",
    names: &["ValorFEV-TV", "ValorAceptado", "ValorPendiente"],
};
const TRANSFER: Extension = Extension {
    group: "InformacionTransferenciaDerechos",
    names: &[
        "ValorTransferenciaDerechos",
        "PrecioPagarseFEV",
        "FactordeDescuento",
        "MedioPago",
    ],
};
const DEBTOR_NOTICE: Extension = Extension {
    group: "NotificacionPagoDeudor",
    names: &["ValorFEV-TV"],
};
const TRANSFER_PAYMENT: Extension = Extension {
    group: "InformacionPagoTransferencia",
    names: &["ValorActualTituloValor", "ValorPendienteTituloValor"],
};

const MANDATE_EVIDENCES: [EvidenceKind; 2] = [
    EvidenceKind {
        description: "Evidencia del Contrato de Mandato",
        filename: "Contrato de Mandato, PDF",
        encoding: BASE64_UTF_8,
        statement: "Este documento corresponde al contrato de mandato firmado por las partes",
    },
    EvidenceKind {
        description: "Evidencia de la nota de Vigencia",
        filename: "Nota de Vigencia, PDF",
        encoding: BASE64_UTF_8,
        statement: "Este documento corresponde a la nota de vigencia del contrato de mandato",
    },
];
const PROTEST_EVIDENCES: [EvidenceKind; 1] = [EvidenceKind {
    description: "Acta de Protesto",
    filename: "Acta de protesto, PDF",
    encoding: "base 64, UTF-8",
    statement: "Este documento corresponde al Acta de Protesto",
}];

const RECEIVED_BY_DIAN: Radian = Radian {
    code: "",
    recipient: Recipient::Dian,
    reference: Reference::Invoice,
    extension: None,
    evidences: &[],
};
const RECEIVED_BY_PARTY: Radian = Radian {
    recipient: Recipient::Party,
    ..RECEIVED_BY_DIAN
};

static EVENTS: [Radian; 17] = [
    Radian {
        code: "035",
        extension: Some(&AVAL),
        ..RECEIVED_BY_DIAN
    },
    Radian {
        code: "036",
        extension: Some(&REGISTRATION),
        ..RECEIVED_BY_DIAN
    },
    Radian {
        code: "037",
        extension: Some(&NEGOTIATION),
        ..RECEIVED_BY_PARTY
    },
    Radian {
        code: "038",
        extension: Some(&ENDORSEMENT_TOTAL),
        ..RECEIVED_BY_PARTY
    },
    Radian {
        code: "039",
        extension: Some(&ENDORSEMENT_TOTAL),
        ..RECEIVED_BY_PARTY
    },
    Radian {
        code: "040",
        reference: Reference::Event,
        ..RECEIVED_BY_PARTY
    },
    Radian {
        code: "041",
        extension: Some(&LIMITATION),
        ..RECEIVED_BY_DIAN
    },
    Radian {
        code: "042",
        reference: Reference::Event,
        extension: Some(&LIMITATION_TERMINATION),
        ..RECEIVED_BY_DIAN
    },
    Radian {
        code: "043",
        reference: Reference::Mandate,
        evidences: &MANDATE_EVIDENCES,
        ..RECEIVED_BY_DIAN
    },
    Radian {
        code: "044",
        reference: Reference::Event,
        ..RECEIVED_BY_DIAN
    },
    Radian {
        code: "045",
        extension: Some(&PAYMENT),
        ..RECEIVED_BY_DIAN
    },
    Radian {
        code: "046",
        extension: Some(&PAYMENT_REPORT),
        ..RECEIVED_BY_PARTY
    },
    Radian {
        code: "047",
        extension: Some(&NEGOTIATION),
        ..RECEIVED_BY_PARTY
    },
    Radian {
        code: "048",
        extension: Some(&PROTEST),
        evidences: &PROTEST_EVIDENCES,
        ..RECEIVED_BY_PARTY
    },
    Radian {
        code: "049",
        extension: Some(&TRANSFER),
        ..RECEIVED_BY_PARTY
    },
    Radian {
        code: "050",
        extension: Some(&DEBTOR_NOTICE),
        ..RECEIVED_BY_PARTY
    },
    Radian {
        code: "051",
        extension: Some(&TRANSFER_PAYMENT),
        ..RECEIVED_BY_DIAN
    },
];

pub(super) fn definition(code: &str) -> Option<&'static Radian> {
    EVENTS.iter().find(|event| event.code == code)
}

fn dian() -> Participant<'static> {
    Participant {
        name: DIAN_NAME,
        identification_number: DIAN_NIT,
        check_digit: DIAN_CHECK_DIGIT,
        identification: NIT_SCHEME,
        organization: LEGAL_ENTITY,
        tax_level: None,
        tax: value_added_tax(),
    }
}

fn operation(
    request: &EventRequest,
    event: &Code,
) -> Result<&'static EventOperation, DocumentError> {
    let id = request
        .event_operation_id
        .ok_or(DocumentError::Missing("event operation"))?;
    catalog::event_operations()
        .get(id.0)
        .filter(|operation| operation.event_id == event.id)
        .ok_or(DocumentError::UnknownEntry("event operation", id.0))
}

pub(super) fn render(
    request: &EventRequest,
    invoice: &ReceivedInvoice,
    issuer: &Issuer,
    today: Moment,
    event: &Code,
    radian: &Radian,
) -> Result<String, DocumentError> {
    let operation = operation(request, event)?;
    let list_id = request.response_list_id.as_ref().map(Text::as_str);
    let receiver_party = match radian.recipient {
        Recipient::Dian => None,
        Recipient::Party => Some(receiver(request)?.identity.party()),
    };
    let (references, mandate) = match radian.reference {
        Reference::Invoice => (vec![invoice_key(invoice)], None),
        Reference::Event => (vec![event_key(request)?], None),
        Reference::Mandate => {
            let terms = mandate::terms(request.mandate.as_ref(), operation, list_id)?;
            (terms.references(invoice), Some(terms))
        }
    };
    let validity = match &mandate {
        Some(terms) => Some(terms.validity()),
        None => request.due_date.as_ref().map(|date| Validity {
            end: Some(date.as_str()),
            ..Validity::default()
        }),
    };
    let company = issuer.company.party();
    let rendering = Rendering {
        request,
        event,
        radian,
        sender: Participant::from(&company),
        receiver: match &receiver_party {
            Some(party) => Participant::from(party),
            None => dian(),
        },
        list: list_id.map(|id| ("listID", id)),
        references,
        mandate,
        validity,
        currency: issuer.currency.code,
    };
    let values: Vec<(&str, &str)> = radian
        .extension
        .map_or(&[][..], |extension| extension.names)
        .iter()
        .filter_map(|name| {
            request
                .extension_values
                .get(*name)
                .map(|value| (*name, value.as_str()))
        })
        .collect();
    let notes: Vec<&str> = request.notes.iter().map(Text::as_str).collect();
    let id = event_number(
        request,
        rendering.receiver.identification_number,
        invoice,
        event,
        today,
    );
    let header = ResponseHeader {
        customization: operation.code,
        operation_scheme: request.operation_scheme_id.as_ref().map(Text::as_str),
        id: &id,
        notes: &notes,
        supplement: radian.extension.map(|extension| {
            Supplement::Event(EventSupplement {
                group: extension.group,
                values: &values,
            })
        }),
    };
    Ok(application_response(
        issuer,
        &company,
        today,
        &header,
        |response| {
            rendering.write_sender(response);
            rendering.write_receiver(response);
            rendering.write_document_response(response);
            if let Some(terms) = &rendering.mandate {
                terms.write_powers(response, &rendering.references);
            }
        },
    ))
}

fn receiver(request: &EventRequest) -> Result<&EventParty, DocumentError> {
    request
        .receiver
        .as_ref()
        .ok_or(DocumentError::Missing("receiver"))
}

struct Rendering<'a> {
    request: &'a EventRequest,
    event: &'a Code,
    radian: &'a Radian,
    sender: Participant<'a>,
    receiver: Participant<'a>,
    list: Option<Attribute<'a>>,
    references: Vec<DocumentKey<'a>>,
    mandate: Option<MandateTerms<'a>>,
    validity: Option<Validity<'a>>,
    currency: &'a str,
}

impl Rendering<'_> {
    fn write_sender(&self, writer: &mut XmlWriter) {
        writer.element("cac:SenderParty", &[], |party| {
            write_party_tax_scheme(party, &self.sender);
            for entity in &self.request.sender_legal_entities {
                write_legal_entity(party, entity, self.currency);
            }
            for person in &self.request.sender_people {
                write_person(party, person);
            }
            if let Some(terms) = &self.mandate {
                terms.write_mandator(party, &self.sender);
            }
        });
    }

    fn write_receiver(&self, writer: &mut XmlWriter) {
        writer.element("cac:ReceiverParty", &[], |party| {
            write_party_tax_scheme(party, &self.receiver);
            for entity in &self.request.receiver_legal_entities {
                write_legal_entity(party, entity, self.currency);
            }
        });
    }

    fn write_document_response(&self, writer: &mut XmlWriter) {
        let request = self.request;
        writer.element("cac:DocumentResponse", &[], |document| {
            write_response(
                document,
                self.event.code,
                self.list.as_slice(),
                self.event.name,
                request.effective_date.as_ref().map(Text::as_str),
            );
            for key in &self.references {
                write_document_reference(document, key, |reference| {
                    write_reference_details(reference, request, self.validity.as_ref());
                });
            }
            self.write_issuer(document);
            let evidences = self.radian.evidences.iter().zip(&request.evidences);
            for (line, (kind, evidence)) in (1..).zip(evidences) {
                write_evidence(document, line, kind, evidence);
            }
        });
    }

    fn write_issuer(&self, writer: &mut XmlWriter) {
        let entities = &self.request.issuer_legal_entities;
        if entities.is_empty() && self.mandate.is_none() {
            return;
        }
        writer.element("cac:IssuerParty", &[], |issuer| {
            for entity in entities {
                write_legal_entity(issuer, entity, self.currency);
            }
            if let Some(terms) = &self.mandate {
                terms.write_mandatary(issuer);
            }
        });
    }
}

fn event_key(request: &EventRequest) -> Result<DocumentKey<'_>, DocumentError> {
    let event = request
        .referenced_event
        .as_ref()
        .ok_or(DocumentError::Missing("referenced event"))?;
    let algorithm = catalog::type_documents()
        .get(APPLICATION_RESPONSE)
        .map_or("", |kind| kind.algorithm);
    let type_code = catalog::type_documents()
        .get(EVENT_DOCUMENT)
        .map(|kind| kind.code);
    Ok(DocumentKey {
        number: event.number.as_str(),
        uuid: Some((algorithm, event.uuid.as_str())),
        type_code,
    })
}

fn write_reference_details(
    writer: &mut XmlWriter,
    request: &EventRequest,
    validity: Option<&Validity>,
) {
    if let Some(content) = &request.attachment {
        write_attachment(writer, content.as_str(), COURT_ORDER, BASE64_UTF_8);
    }
    if let Some(validity) = validity {
        writer.element("cac:ValidityPeriod", &[], |period| {
            write_optional(period, "cbc:StartDate", validity.start);
            write_optional(period, "cbc:EndDate", validity.end);
            write_optional(period, "cbc:DescriptionCode", validity.code);
            write_optional(period, "cbc:Description", validity.description);
        });
    }
    if !request.reference_issuers.is_empty() {
        writer.element("cac:IssuerParty", &[], |issuer| {
            for party in &request.reference_issuers {
                write_event_party_tax_scheme(issuer, party);
            }
        });
    }
}

fn write_attachment(writer: &mut XmlWriter, content: &str, filename: &str, encoding: &str) {
    writer.element("cac:Attachment", &[], |attachment| {
        let attributes = [
            ("format", PDF_FORMAT),
            ("mimeCode", PDF_MIME),
            ("encodingCode", encoding),
            ("characterSetCode", UTF_8),
            ("filename", filename),
        ];
        attachment.leaf(
            "cbc:EmbeddedDocumentBinaryObject",
            &attributes,
            &single_line(content),
        );
    });
}

fn write_evidence(writer: &mut XmlWriter, line: usize, kind: &EvidenceKind, evidence: &Evidence) {
    writer.element("cac:LineResponse", &[], |line_response| {
        line_response.element("cac:LineReference", &[], |reference| {
            reference.leaf("cbc:LineID", &[], &line.to_string());
            let key = DocumentKey {
                number: evidence.number.as_str(),
                uuid: None,
                type_code: None,
            };
            write_document_reference(reference, &key, |document| {
                document.leaf("cbc:DocumentDescription", &[], kind.description);
                write_attachment(
                    document,
                    evidence.content.as_str(),
                    kind.filename,
                    kind.encoding,
                );
                if !evidence.notaries.is_empty() {
                    document.element("cac:IssuerParty", &[], |issuer| {
                        for notary in &evidence.notaries {
                            write_person(issuer, notary);
                        }
                    });
                }
            });
        });
        line_response.element("cac:Response", &[], |response| {
            response.leaf("cbc:Description", &[], kind.statement);
            write_optional(
                response,
                "cbc:EffectiveDate",
                evidence.effective_date.as_ref().map(Text::as_str),
            );
        });
    });
}
