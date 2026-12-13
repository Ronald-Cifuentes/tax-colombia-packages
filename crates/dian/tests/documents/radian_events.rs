use dian::events::{EventRequest, ReceivedInvoice, render_event};
use dian::header::DocumentError;
use dian::unique_code::{Stamp, sha384_hex, stamp};
use serde_json::{Value, json};

use crate::support::{SOFTWARE_ID, SOFTWARE_PIN, TESTING_CATALOG, issuer, moment, oracle_company};

const DATE: &str = "2026-12-11";
const TIME: &str = "10:00:00-05:00";
const INVOICE: &str = "SETP990000001";
const INVOICE_CUFE: &str = "cufe-of-the-invoice";
const SALES_INVOICE: &str = "01";
const AGENCY: &str = r#"schemeAgencyID="195" schemeAgencyName="CO, DIAN (Dirección de Impuestos y Aduanas Nacionales)""#;
const PDF: &str = r#"format="Archivo. PDF" mimeCode="PDF""#;
const SIGNATURE_SLOT: &str = "<ext:UBLExtension><ext:ExtensionContent/></ext:UBLExtension>";

#[derive(Clone, Copy)]
struct Subject {
    name: &'static str,
    number: &'static str,
    dv: &'static str,
    identification: (u32, &'static str),
    organization: (u32, &'static str),
}

const ORACLE: Subject = Subject {
    name: "ORACLE TEST SAS",
    number: "900123456",
    dv: "8",
    identification: (6, "31"),
    organization: (1, "1"),
};
const DIAN: Subject = Subject {
    name: "Dirección de Impuestos y Aduanas Nacionales",
    number: "800197268",
    dv: "4",
    identification: (6, "31"),
    organization: (1, "1"),
};
const DEBTOR: Subject = Subject {
    name: "CLIENTE DEMO S.A.S.",
    number: "900765432",
    dv: "1",
    identification: (6, "31"),
    organization: (1, "1"),
};
const FACTOR: Subject = Subject {
    name: "FACTOR CAPITAL S.A.S.",
    number: "901234567",
    dv: "2",
    identification: (6, "31"),
    organization: (1, "1"),
};
const JUDGE: Subject = Subject {
    name: "PABLO HERNANDEZ",
    number: "79907759",
    dv: "",
    identification: (3, "13"),
    organization: (2, "2"),
};

impl Subject {
    fn request(self, details: &[(&str, &str)]) -> Value {
        let mut request = json!({
            "name": self.name,
            "identification_number": self.number,
            "dv": self.dv,
            "type_document_identification_id": self.identification.0,
            "type_organization_id": self.organization.0,
        });
        for (key, value) in details {
            request[*key] = json!(value);
        }
        request
    }

    fn company_id(self) -> String {
        format!(
            r#"<cbc:CompanyID {AGENCY} schemeID="{}" schemeName="{}" schemeVersionID="{}">{}</cbc:CompanyID>"#,
            self.dv, self.identification.1, self.organization.1, self.number
        )
    }

    fn tax_scheme(self) -> String {
        format!(
            "<cac:PartyTaxScheme><cbc:RegistrationName>{}</cbc:RegistrationName>{}<cac:TaxScheme><cbc:ID>01</cbc:ID><cbc:Name>IVA</cbc:Name></cac:TaxScheme></cac:PartyTaxScheme>",
            self.name,
            self.company_id()
        )
    }

    fn legal_entity(self, details: &str) -> String {
        format!(
            "<cac:PartyLegalEntity><cbc:RegistrationName>{}</cbc:RegistrationName>{}{details}</cac:PartyLegalEntity>",
            self.name,
            self.company_id()
        )
    }
}

fn amount(value: &str) -> String {
    format!(r#"<cbc:CorporateStockAmount currencyID="COP">{value}</cbc:CorporateStockAmount>"#)
}

fn sender(details: &str) -> String {
    format!(
        "<cac:SenderParty>{}{details}</cac:SenderParty>",
        ORACLE.tax_scheme()
    )
}

fn receiver(subject: Subject, details: &str) -> String {
    format!(
        "<cac:ReceiverParty>{}{details}</cac:ReceiverParty>",
        subject.tax_scheme()
    )
}

fn response(code: &str, attributes: &str, description: &str, details: &str) -> String {
    format!(
        "<cac:Response><cbc:ResponseCode{attributes}>{code}</cbc:ResponseCode><cbc:Description>{description}</cbc:Description>{details}</cac:Response>"
    )
}

fn invoice_reference(details: &str) -> String {
    format!(
        r#"<cac:DocumentReference><cbc:ID>{INVOICE}</cbc:ID><cbc:UUID schemeName="CUFE-SHA384">{INVOICE_CUFE}</cbc:UUID><cbc:DocumentTypeCode>{SALES_INVOICE}</cbc:DocumentTypeCode>{details}</cac:DocumentReference>"#
    )
}

fn event_reference(number: &str, cude: &str) -> String {
    format!(
        r#"<cac:DocumentReference><cbc:ID>{number}</cbc:ID><cbc:UUID schemeName="CUDE-SHA384">{cude}</cbc:UUID><cbc:DocumentTypeCode>96</cbc:DocumentTypeCode>"#
    )
}

fn due(date: &str) -> String {
    format!("<cac:ValidityPeriod><cbc:EndDate>{date}</cbc:EndDate></cac:ValidityPeriod>")
}

fn custom_tags(group: &str, values: &[(&str, &str)]) -> String {
    let pairs: String = values
        .iter()
        .map(|(name, value)| ["<Name>", name, "</Name><Value>", value, "</Value>"].concat())
        .collect();
    format!(
        "<ext:UBLExtension><ext:ExtensionContent><CustomTagGeneral><{group}>{pairs}</{group}></CustomTagGeneral></ext:ExtensionContent></ext:UBLExtension>{SIGNATURE_SLOT}"
    )
}

fn body(notes: &[&str], parties: &str, responses: &str) -> String {
    let notes: String = notes
        .iter()
        .map(|note| ["<cbc:Note>", note, "</cbc:Note>"].concat())
        .collect();
    format!(
        "<cbc:IssueTime>{TIME}</cbc:IssueTime>{notes}{parties}{responses}</ApplicationResponse>"
    )
}

fn cude(number: &str, parties: [&str; 2], code: &str, reference: [&str; 2]) -> String {
    sha384_hex(
        &[
            number,
            DATE,
            TIME,
            parties[0],
            parties[1],
            code,
            reference[0],
            reference[1],
            SOFTWARE_PIN,
        ]
        .concat(),
    )
}

fn qr(key: &str) -> String {
    format!("{TESTING_CATALOG}/document/searchqr?documentkey={key}")
}

fn invoice() -> ReceivedInvoice {
    ReceivedInvoice {
        number: INVOICE.into(),
        uuid: INVOICE_CUFE.into(),
        type_code: SALES_INVOICE.into(),
        supplier_identification_number: ORACLE.number.into(),
        supplier_name: ORACLE.name.into(),
        supplier_organization: "1",
        supplier_regime: "48",
        customer_identification_number: DEBTOR.number.into(),
        customer_name: DEBTOR.name.into(),
    }
}

struct Rendered {
    xml: String,
    cude: String,
    qr: String,
}

fn render(request: &Value) -> Result<Rendered, DocumentError> {
    let request: EventRequest =
        serde_json::from_value(request.clone()).expect("RADIAN event request");
    let company = oracle_company();
    let xml = render_event(
        &request,
        &invoice(),
        &issuer(&company, SOFTWARE_ID, TESTING_CATALOG),
        moment("10:00:00"),
    )?;
    let stamped = stamp(
        &xml,
        &Stamp {
            software_id: SOFTWARE_ID,
            software_pin: SOFTWARE_PIN,
            technical_key: None,
        },
    )
    .expect("stamped event");
    Ok(Rendered {
        xml: stamped.xml,
        cude: stamped.code,
        qr: stamped.qr,
    })
}

fn rendered(request: &Value) -> Rendered {
    render(request).expect("RADIAN event")
}

fn heading(operation: &str, number: &str) -> String {
    format!(
        "<cbc:CustomizationID>{operation}</cbc:CustomizationID><cbc:ProfileID>DIAN 2.1: ApplicationResponse de la Factura Electrónica de Venta</cbc:ProfileID><cbc:ProfileExecutionID>2</cbc:ProfileExecutionID><cbc:ID>{number}</cbc:ID>"
    )
}

#[test]
fn aval_reports_the_guarantor_participation_and_the_guaranteed_parties_to_the_dian() {
    let note = "ORACLE TEST SAS, identificado con NIT No. 900123456, manifiesto expresamente que actúo por aval de CLIENTE DEMO S.A.S., de forma total";
    let event = rendered(&json!({
        "event_id": 8,
        "event_operation_id": 1,
        "number": "AVAL-1",
        "notes": [note],
        "sender_legal_entities": [ORACLE.request(&[("amount", "0.00")])],
        "issuer_legal_entities": [DEBTOR.request(&[("amount", "1190000.00")])],
        "extension_values": {"ValorFEVavala": "1190000.00", "ValorPagado": "1.00"},
    }));
    assert!(event.xml.contains(&custom_tags(
        "InformacionAvalar",
        &[("ValorFEVavala", "1190000.00")]
    )));
    assert!(event.xml.contains(&heading("035", "AVAL-1")));
    let parties = [
        sender(&ORACLE.legal_entity(&amount("0.00"))),
        receiver(DIAN, ""),
    ]
    .concat();
    let issuer = format!(
        "<cac:IssuerParty>{}</cac:IssuerParty>",
        DEBTOR.legal_entity(&amount("1190000.00"))
    );
    let responses = format!(
        "<cac:DocumentResponse>{}{}{issuer}</cac:DocumentResponse>",
        response("035", "", "Aval", ""),
        invoice_reference("")
    );
    assert!(event.xml.contains(&body(&[note], &parties, &responses)));
    assert_eq!(
        event.cude,
        cude(
            "AVAL-1",
            [ORACLE.number, DIAN.number],
            "035",
            [INVOICE, SALES_INVOICE]
        )
    );
    assert_eq!(event.qr, qr(INVOICE_CUFE));
}

#[test]
fn registration_as_title_value_carries_the_due_date_the_direct_buyer_and_the_payment_record() {
    let event = rendered(&json!({
        "event_id": 9,
        "event_operation_id": 3,
        "number": "TV-1",
        "due_date": "2027-01-10",
        "issuer_legal_entities": [FACTOR.request(&[])],
        "extension_values": {"NuevoValorTV": "1190000.00", "ValorFEV-TV": "1190000.00", "ValorPagado": "0.00"},
    }));
    assert!(event.xml.contains(&custom_tags(
        "ConstanciadePagos",
        &[
            ("ValorFEV-TV", "1190000.00"),
            ("ValorPagado", "0.00"),
            ("NuevoValorTV", "1190000.00")
        ]
    )));
    assert!(event.xml.contains(&heading("362", "TV-1")));
    let responses = format!(
        "<cac:DocumentResponse>{}{}<cac:IssuerParty>{}</cac:IssuerParty></cac:DocumentResponse>",
        response(
            "036",
            "",
            "Inscripción de la factura electrónica de venta como título valor - RADIAN",
            ""
        ),
        invoice_reference(&due("2027-01-10")),
        FACTOR.legal_entity("")
    );
    assert!(event.xml.contains(&body(
        &[],
        &[sender(""), receiver(DIAN, "")].concat(),
        &responses
    )));
    assert_eq!(
        event.cude,
        cude(
            "TV-1",
            [ORACLE.number, DIAN.number],
            "036",
            [INVOICE, SALES_INVOICE]
        )
    );
}

fn endorsement(event_id: u32, operation: u32, list: &str, notes: &[&str]) -> Value {
    json!({
        "event_id": event_id,
        "event_operation_id": operation,
        "number": "END-1",
        "response_list_id": list,
        "due_date": "2027-01-10",
        "notes": notes,
        "sender_legal_entities": [ORACLE.request(&[("amount", "1190000.00")])],
        "receiver": FACTOR.request(&[]),
        "receiver_legal_entities": [FACTOR.request(&[("legal_form_code", "1"), ("amount", "1190000.00")])],
        "reference_issuers": [DEBTOR.request(&[])],
        "extension_values": {
            "ValorTotalEndoso": "1190000.00",
            "PrecioPagarseFEV": "1130500.00",
            "TasaDescuento": "5",
            "MedioPago": "10",
        },
    })
}

fn endorsement_body(notes: &[&str], code: &str, list: &str, description: &str) -> String {
    let parties = [
        sender(&ORACLE.legal_entity(&amount("1190000.00"))),
        receiver(
            FACTOR,
            &FACTOR.legal_entity(&format!(
                "<cbc:CompanyLegalFormCode>1</cbc:CompanyLegalFormCode>{}",
                amount("1190000.00")
            )),
        ),
    ]
    .concat();
    let reference = invoice_reference(&format!(
        "{}<cac:IssuerParty>{}</cac:IssuerParty>",
        due("2027-01-10"),
        DEBTOR.tax_scheme()
    ));
    let responses = format!(
        "<cac:DocumentResponse>{}{reference}</cac:DocumentResponse>",
        response(code, &format!(r#" listID="{list}""#), description, "")
    );
    body(notes, &parties, &responses)
}

const NEGOTIATION: [(&str, &str); 4] = [
    ("ValorTotalEndoso", "1190000.00"),
    ("PrecioPagarseFEV", "1130500.00"),
    ("TasaDescuento", "5"),
    ("MedioPago", "10"),
];

#[test]
fn complete_property_endorsement_identifies_endorser_endorsee_and_debtor() {
    let event = rendered(&endorsement(10, 6, "1", &[]));
    assert!(event.xml.contains(&heading("371", "END-1")));
    assert!(
        event
            .xml
            .contains(&custom_tags("InformacionNegociacion", &NEGOTIATION))
    );
    assert!(
        event
            .xml
            .contains(&endorsement_body(&[], "037", "1", "Endoso en propiedad"))
    );
    assert_eq!(
        event.cude,
        cude(
            "END-1",
            [ORACLE.number, FACTOR.number],
            "037",
            [INVOICE, SALES_INVOICE]
        )
    );
}

#[test]
fn blank_endorsements_compute_the_cude_without_the_endorser_and_with_the_endorsement_type() {
    let note = "sin mi responsabilidad";
    let property = rendered(&endorsement(10, 7, "2", &[note]));
    assert!(property.xml.contains(&heading("372", "END-1")));
    assert!(property.xml.contains(&endorsement_body(
        &[note],
        "037",
        "2",
        "Endoso en propiedad"
    )));
    let blank = |code: &str| {
        sha384_hex(
            &[
                "END-1",
                DATE,
                TIME,
                FACTOR.number,
                code,
                "2",
                INVOICE,
                SALES_INVOICE,
                SOFTWARE_PIN,
            ]
            .concat(),
        )
    };
    assert_eq!(property.cude, blank("037"));
    let guarantee = rendered(&endorsement(11, 8, "2", &["en garantía"]));
    assert!(guarantee.xml.contains(&heading("038", "END-1")));
    assert!(guarantee.xml.contains(&custom_tags(
        "InformacionNegociacion",
        &[("ValorTotalEndoso", "1190000.00")]
    )));
    assert!(guarantee.xml.contains(&endorsement_body(
        &["en garantía"],
        "038",
        "2",
        "Endoso en garantía"
    )));
    assert_eq!(guarantee.cude, blank("038"));
    let procuration = rendered(&endorsement(12, 9, "2", &["en procuración"]));
    assert!(procuration.xml.contains(&heading("039", "END-1")));
    assert!(procuration.xml.contains(&endorsement_body(
        &["en procuración"],
        "039",
        "2",
        "Endoso en procuración"
    )));
    assert_eq!(procuration.cude, blank("039"));
}

#[test]
fn endorsement_with_ordinary_assignment_effects_keeps_the_standard_cude_even_in_blank() {
    let event = rendered(&endorsement(20, 27, "2", &[]));
    assert!(event.xml.contains(&heading("047", "END-1")));
    assert!(
        event
            .xml
            .contains(&custom_tags("InformacionNegociacion", &NEGOTIATION))
    );
    assert!(event.xml.contains(&endorsement_body(
        &[],
        "047",
        "2",
        "Endoso con efectos de cesión ordinaria"
    )));
    assert_eq!(
        event.cude,
        cude(
            "END-1",
            [ORACLE.number, FACTOR.number],
            "047",
            [INVOICE, SALES_INVOICE]
        )
    );
}

#[test]
fn endorsement_cancellation_references_the_cancelled_endorsement_event() {
    let note = "Revoco la procuración conferida en el endoso END-1";
    let endorsement_cude = "cude-of-the-endorsement";
    let event = rendered(&json!({
        "event_id": 13,
        "event_operation_id": 11,
        "number": "CAN-1",
        "notes": [note],
        "receiver": FACTOR.request(&[]),
        "referenced_event": {"number": "END-1", "uuid": endorsement_cude},
        "extension_values": {"ValorTotalEndoso": "1.00"},
    }));
    assert!(event.xml.contains(&heading("402", "CAN-1")));
    assert!(!event.xml.contains("CustomTagGeneral"));
    let responses = format!(
        "<cac:DocumentResponse>{}{}</cac:DocumentReference></cac:DocumentResponse>",
        response("040", "", "Cancelación de endoso", ""),
        event_reference("END-1", endorsement_cude)
    );
    assert!(event.xml.contains(&body(
        &[note],
        &[sender(""), receiver(FACTOR, "")].concat(),
        &responses
    )));
    assert_eq!(
        event.cude,
        cude(
            "CAN-1",
            [ORACLE.number, FACTOR.number],
            "040",
            ["END-1", "96"]
        )
    );
    assert_eq!(event.qr, qr(endorsement_cude));
}

fn court_order(content: &str) -> String {
    format!(
        r#"<cac:Attachment><cbc:EmbeddedDocumentBinaryObject {PDF} encodingCode="base64, UTF-8" characterSetCode="UTF-8" filename="Mandamiento de pago emitido por un Juez PDF">{content}</cbc:EmbeddedDocumentBinaryObject></cac:Attachment>"#
    )
}

#[test]
fn circulation_limitation_embeds_the_court_order_and_identifies_the_official() {
    let event = rendered(&json!({
        "event_id": 14,
        "event_operation_id": 13,
        "number": "LIM-1",
        "attachment": "JVBERi0xLjQK\nJSVFT0YK",
        "reference_issuers": [JUDGE.request(&[])],
        "extension_values": {"MontoMedidaCautelar": "500000.00"},
    }));
    assert!(event.xml.contains(&heading("411", "LIM-1")));
    assert!(event.xml.contains(&custom_tags(
        "InformacionMedidaCautelar",
        &[("MontoMedidaCautelar", "500000.00")]
    )));
    let reference = invoice_reference(&format!(
        "{}<cac:IssuerParty>{}</cac:IssuerParty>",
        court_order("JVBERi0xLjQKJSVFT0YK"),
        JUDGE.tax_scheme()
    ));
    let responses = format!(
        "<cac:DocumentResponse>{}{reference}</cac:DocumentResponse>",
        response(
            "041",
            "",
            "Limitaciones a la circulación de la factura electrónica de venta como título",
            ""
        )
    );
    assert!(event.xml.contains(&body(
        &[],
        &[sender(""), receiver(DIAN, "")].concat(),
        &responses
    )));
    assert_eq!(
        event.cude,
        cude(
            "LIM-1",
            [ORACLE.number, DIAN.number],
            "041",
            [INVOICE, SALES_INVOICE]
        )
    );
}

#[test]
fn limitation_termination_references_the_limitation_event() {
    let limitation_cude = "cude-of-the-limitation";
    let event = rendered(&json!({
        "event_id": 15,
        "event_operation_id": 15,
        "number": "TLM-1",
        "attachment": "JVBERi0xLjQK",
        "referenced_event": {"number": "LIM-1", "uuid": limitation_cude},
        "reference_issuers": [JUDGE.request(&[])],
        "extension_values": {"ValorLimitación": "500000.00", "ValorDeuda": "1190000.00"},
    }));
    assert!(event.xml.contains(&heading("421", "TLM-1")));
    assert!(event.xml.contains(&custom_tags(
        "InformacionMedidaCautelar",
        &[
            ("ValorDeuda", "1190000.00"),
            ("ValorLimitación", "500000.00")
        ]
    )));
    let responses = format!(
        "<cac:DocumentResponse>{}{}{}<cac:IssuerParty>{}</cac:IssuerParty></cac:DocumentReference></cac:DocumentResponse>",
        response(
            "042",
            "",
            "Terminación de las limitaciones a la circulación de la factura electrónica de venta como título",
            ""
        ),
        event_reference("LIM-1", limitation_cude),
        court_order("JVBERi0xLjQK"),
        JUDGE.tax_scheme()
    );
    assert!(event.xml.contains(&body(
        &[],
        &[sender(""), receiver(DIAN, "")].concat(),
        &responses
    )));
    assert_eq!(
        event.cude,
        cude(
            "TLM-1",
            [ORACLE.number, DIAN.number],
            "042",
            ["LIM-1", "96"]
        )
    );
    assert_eq!(event.qr, qr(limitation_cude));
}

fn representative() -> Value {
    json!({
        "identification_number": "91286735",
        "type_document_identification_id": 3,
        "first_name": "Ana",
        "last_name": "Gómez",
        "job_title": "Representante Legal",
        "nationality": "CO",
        "organization_department": "Gerencia",
    })
}

const REPRESENTATIVE: &str = r#"<cac:Person><cbc:ID schemeID="" schemeName="13">91286735</cbc:ID><cbc:FirstName>Ana</cbc:FirstName><cbc:FamilyName>Gómez</cbc:FamilyName><cbc:JobTitle>Representante Legal</cbc:JobTitle><cbc:NationalityID>CO</cbc:NationalityID><cbc:OrganizationDepartment>Gerencia</cbc:OrganizationDepartment></cac:Person>"#;

fn mandate(operation: u32, scheme: &str, list: &str, details: &Value) -> Value {
    let mut request = json!({
        "event_id": 16,
        "event_operation_id": operation,
        "operation_scheme_id": scheme,
        "response_list_id": list,
        "number": "MAN-1",
        "effective_date": "2026-12-12",
        "notes": ["Ana Gómez, identificada con la cédula de ciudadanía No. 91286735, en mi calidad de representante legal de la sociedad ORACLE TEST SAS, expresamente manifiesto que obro en nombre y representación de ORACLE TEST SAS"],
        "sender_people": [representative()],
        "mandate": {
            "mandator_type_id": 1,
            "mandatary": FACTOR.request(&[]),
            "mandatary_type_id": 3,
            "mandatary_people": [representative()],
        },
    });
    for (key, value) in details.as_object().expect("mandate details") {
        request["mandate"][key] = value.clone();
    }
    request
}

const MANDATOR: &str = r#"<cac:PowerOfAttorney><cbc:ID schemeID="8" schemeName="31">900123456</cbc:ID><cbc:Description>Mandante Facturador Electrónico</cbc:Description><cac:AgentParty><cac:PartyIdentification><cbc:ID>Mandante-FE</cbc:ID></cac:PartyIdentification></cac:AgentParty></cac:PowerOfAttorney>"#;

fn mandate_parties() -> String {
    [
        sender(&[REPRESENTATIVE, MANDATOR].concat()),
        receiver(DIAN, ""),
    ]
    .concat()
}

fn mandatary() -> String {
    format!(
        r#"<cac:IssuerParty><cac:PowerOfAttorney><cbc:ID schemeID="2" schemeName="31">901234567</cbc:ID><cbc:Description>Mandatario Proveedor Tecnológico</cbc:Description><cac:AgentParty><cac:PartyIdentification><cbc:ID>M-PT</cbc:ID></cac:PartyIdentification>{REPRESENTATIVE}</cac:AgentParty></cac:PowerOfAttorney></cac:IssuerParty>"#
    )
}

fn acceptance() -> String {
    format!(
        "<cac:LineResponse><cac:LineReference><cbc:LineID>1</cbc:LineID></cac:LineReference>{}</cac:LineResponse>",
        response(
            "ACEPTA",
            "",
            "Aceptación del Mandato por parte del Mandatario",
            ""
        )
    )
}

#[test]
fn mandate_over_some_invoices_grants_powers_with_contract_evidence() {
    let notary = json!({
        "identification_number": "3456789",
        "type_document_identification_id": 3,
        "first_name": "Luis",
        "last_name": "Pérez",
        "job_title": "Notario",
        "organization_department": "Notaría 14",
    });
    let mut request = mandate(
        19,
        "2",
        "2",
        &json!({
            "start_date": "2026-12-12",
            "end_date": "2027-12-11",
            "documents": [{"number": "SETP990000002", "uuid": "cufe-2"}],
            "powers": [
                {"code": "MR91-PT;R06-PT;R07-PT"},
                {"code": "MR91-PT;R16-PT", "documents": [{"number": "SETP990000002", "uuid": "cufe-2"}]},
            ],
        }),
    );
    request["evidences"] = json!([
        {"number": "CM-7", "content": "JVBERi0xLjQK", "notaries": [notary], "effective_date": "2026-12-01"},
        {"number": "NV-7", "content": "JVBERi0xLjUK"},
    ]);
    let event = rendered(&request);
    assert!(
        event
            .xml
            .contains(r#"<cbc:CustomizationID schemeID="2">433</cbc:CustomizationID>"#)
    );
    assert!(!event.xml.contains("CustomTagGeneral"));
    let period = "<cac:ValidityPeriod><cbc:StartDate>2026-12-12</cbc:StartDate><cbc:EndDate>2027-12-11</cbc:EndDate><cbc:DescriptionCode>1</cbc:DescriptionCode><cbc:Description>Lapso de vigencia del Mandato-Limitado</cbc:Description></cac:ValidityPeriod>";
    let second =
        r#"<cbc:ID>SETP990000002</cbc:ID><cbc:UUID schemeName="CUFE-SHA384">cufe-2</cbc:UUID>"#;
    let contract = r#"<cac:LineResponse><cac:LineReference><cbc:LineID>1</cbc:LineID><cac:DocumentReference><cbc:ID>CM-7</cbc:ID><cbc:DocumentDescription>Evidencia del Contrato de Mandato</cbc:DocumentDescription><cac:Attachment><cbc:EmbeddedDocumentBinaryObject format="Archivo. PDF" mimeCode="PDF" encodingCode="base64, UTF-8" characterSetCode="UTF-8" filename="Contrato de Mandato, PDF">JVBERi0xLjQK</cbc:EmbeddedDocumentBinaryObject></cac:Attachment><cac:IssuerParty><cac:Person><cbc:ID schemeID="" schemeName="13">3456789</cbc:ID><cbc:FirstName>Luis</cbc:FirstName><cbc:FamilyName>Pérez</cbc:FamilyName><cbc:JobTitle>Notario</cbc:JobTitle><cbc:OrganizationDepartment>Notaría 14</cbc:OrganizationDepartment></cac:Person></cac:IssuerParty></cac:DocumentReference></cac:LineReference><cac:Response><cbc:Description>Este documento corresponde al contrato de mandato firmado por las partes</cbc:Description><cbc:EffectiveDate>2026-12-01</cbc:EffectiveDate></cac:Response></cac:LineResponse>"#;
    let validity_note = r#"<cac:LineResponse><cac:LineReference><cbc:LineID>2</cbc:LineID><cac:DocumentReference><cbc:ID>NV-7</cbc:ID><cbc:DocumentDescription>Evidencia de la nota de Vigencia</cbc:DocumentDescription><cac:Attachment><cbc:EmbeddedDocumentBinaryObject format="Archivo. PDF" mimeCode="PDF" encodingCode="base64, UTF-8" characterSetCode="UTF-8" filename="Nota de Vigencia, PDF">JVBERi0xLjUK</cbc:EmbeddedDocumentBinaryObject></cac:Attachment></cac:DocumentReference></cac:LineReference><cac:Response><cbc:Description>Este documento corresponde a la nota de vigencia del contrato de mandato</cbc:Description></cac:Response></cac:LineResponse>"#;
    let main = format!(
        "<cac:DocumentResponse>{}{}<cac:DocumentReference>{second}<cbc:DocumentTypeCode>01</cbc:DocumentTypeCode>{period}</cac:DocumentReference>{}{contract}{validity_note}</cac:DocumentResponse>",
        response(
            "043",
            r#" listID="2""#,
            "Mandato",
            "<cbc:EffectiveDate>2026-12-12</cbc:EffectiveDate>"
        ),
        invoice_reference(period),
        mandatary()
    );
    let first_power = format!(
        r#"<cac:DocumentResponse>{}<cac:DocumentReference><cbc:ID>{INVOICE}</cbc:ID><cbc:UUID schemeName="CUFE-SHA384">{INVOICE_CUFE}</cbc:UUID></cac:DocumentReference><cac:DocumentReference>{second}</cac:DocumentReference>{}</cac:DocumentResponse>"#,
        response(
            "MR91-PT;R06-PT;R07-PT",
            "",
            "Mandato por documento Limitado",
            ""
        ),
        acceptance()
    );
    let second_power = format!(
        "<cac:DocumentResponse>{}<cac:DocumentReference>{second}</cac:DocumentReference>{}</cac:DocumentResponse>",
        response("MR91-PT;R16-PT", "", "Mandato por documento Limitado", ""),
        acceptance()
    );
    let note = "Ana Gómez, identificada con la cédula de ciudadanía No. 91286735, en mi calidad de representante legal de la sociedad ORACLE TEST SAS, expresamente manifiesto que obro en nombre y representación de ORACLE TEST SAS";
    assert!(event.xml.contains(&body(
        &[note],
        &mandate_parties(),
        &[main, first_power, second_power].concat()
    )));
    assert_eq!(
        event.cude,
        cude(
            "MAN-1",
            [ORACLE.number, DIAN.number],
            "043",
            [INVOICE, SALES_INVOICE]
        )
    );
    assert_eq!(event.qr, qr(INVOICE_CUFE));
}

#[test]
fn mandate_over_every_invoice_uses_the_constant_reference_and_its_own_cude_as_qr_key() {
    let event = rendered(&mandate(
        18,
        "1",
        "3",
        &json!({"powers": [{"code": "ALL17-PT"}]}),
    ));
    assert!(
        event
            .xml
            .contains(r#"<cbc:CustomizationID schemeID="1">432</cbc:CustomizationID>"#)
    );
    let main = format!(
        "<cac:DocumentResponse>{}<cac:DocumentReference><cbc:ID>1</cbc:ID><cbc:DocumentTypeCode>01</cbc:DocumentTypeCode><cac:ValidityPeriod><cbc:DescriptionCode>2</cbc:DescriptionCode><cbc:Description>Lapso de vigencia del Mandato-Ilimitado</cbc:Description></cac:ValidityPeriod></cac:DocumentReference>{}</cac:DocumentResponse>",
        response(
            "043",
            r#" listID="3""#,
            "Mandato",
            "<cbc:EffectiveDate>2026-12-12</cbc:EffectiveDate>"
        ),
        mandatary()
    );
    let power = format!(
        "<cac:DocumentResponse>{}<cac:DocumentReference><cbc:ID>1</cbc:ID></cac:DocumentReference>{}</cac:DocumentResponse>",
        response("ALL17-PT", "", "Mandato por documento General", ""),
        acceptance()
    );
    assert!(event.xml.contains(&format!(
        "{}{main}{power}</ApplicationResponse>",
        mandate_parties()
    )));
    assert_eq!(
        event.cude,
        cude("MAN-1", [ORACLE.number, DIAN.number], "043", ["1", "01"])
    );
    assert_eq!(event.qr, qr(&event.cude));
}

#[test]
fn mandate_termination_references_the_mandate_and_identifies_the_representatives() {
    let mandate_cude = "cude-of-the-mandate";
    let event = rendered(&json!({
        "event_id": 17,
        "event_operation_id": 21,
        "number": "TMA-1",
        "notes": ["Ratifico los actos realizados por el mandatario"],
        "sender_people": [representative()],
        "referenced_event": {"number": "MAN-1", "uuid": mandate_cude},
    }));
    assert!(event.xml.contains(&heading("441", "TMA-1")));
    let responses = format!(
        "<cac:DocumentResponse>{}{}</cac:DocumentReference></cac:DocumentResponse>",
        response("044", "", "Terminacion del Mandato", ""),
        event_reference("MAN-1", mandate_cude)
    );
    assert!(event.xml.contains(&body(
        &["Ratifico los actos realizados por el mandatario"],
        &[sender(REPRESENTATIVE), receiver(DIAN, "")].concat(),
        &responses
    )));
    assert_eq!(
        event.cude,
        cude(
            "TMA-1",
            [ORACLE.number, DIAN.number],
            "044",
            ["MAN-1", "96"]
        )
    );
}

#[test]
fn title_value_payment_reports_the_paid_amount_its_date_and_the_balance() {
    let event = rendered(&json!({
        "event_id": 18,
        "event_operation_id": 24,
        "number": "PAG-1",
        "response_list_id": "1",
        "effective_date": "2027-01-05",
        "due_date": "2027-01-10",
        "sender_legal_entities": [ORACLE.request(&[("amount", "190000.00")])],
        "extension_values": {"ValorActualTituloValor": "1190000.00", "ValorPendienteTituloValor": "1000000.00"},
    }));
    assert!(event.xml.contains(&heading("451", "PAG-1")));
    assert!(event.xml.contains(&custom_tags(
        "InformacionPagos",
        &[
            ("ValorActualTituloValor", "1190000.00"),
            ("ValorPendienteTituloValor", "1000000.00")
        ]
    )));
    let responses = format!(
        "<cac:DocumentResponse>{}{}</cac:DocumentResponse>",
        response(
            "045",
            r#" listID="1""#,
            "Pago de la factura electrónica de venta como título valor",
            "<cbc:EffectiveDate>2027-01-05</cbc:EffectiveDate>"
        ),
        invoice_reference(&due("2027-01-10"))
    );
    assert!(
        event.xml.contains(&body(
            &[],
            &[
                sender(&ORACLE.legal_entity(&amount("190000.00"))),
                receiver(DIAN, "")
            ]
            .concat(),
            &responses
        ))
    );
    assert_eq!(
        event.cude,
        cude(
            "PAG-1",
            [ORACLE.number, DIAN.number],
            "045",
            [INVOICE, SALES_INVOICE]
        )
    );
}

#[test]
fn payment_report_and_debtor_notice_are_received_by_the_debtor() {
    for (event_id, operation, code, description, group) in [
        (
            19,
            26,
            "046",
            "Informe para el pago",
            "InformacionParaelPago",
        ),
        (
            23,
            34,
            "050",
            "Notificación al deudor sobre la transferencia de los derechos económicos",
            "NotificacionPagoDeudor",
        ),
    ] {
        let event = rendered(&json!({
            "event_id": event_id,
            "event_operation_id": operation,
            "number": "AVI-1",
            "due_date": "2027-01-10",
            "receiver": DEBTOR.request(&[]),
            "extension_values": {"ValorFEV-TV": "1190000.00"},
        }));
        assert!(event.xml.contains(&heading(code, "AVI-1")));
        assert!(
            event
                .xml
                .contains(&custom_tags(group, &[("ValorFEV-TV", "1190000.00")]))
        );
        let responses = format!(
            "<cac:DocumentResponse>{}{}</cac:DocumentResponse>",
            response(code, "", description, ""),
            invoice_reference(&due("2027-01-10"))
        );
        assert!(event.xml.contains(&body(
            &[],
            &[sender(""), receiver(DEBTOR, "")].concat(),
            &responses
        )));
        assert_eq!(
            event.cude,
            cude(
                "AVI-1",
                [ORACLE.number, DEBTOR.number],
                code,
                [INVOICE, SALES_INVOICE]
            )
        );
    }
}

#[test]
fn protest_for_partial_non_acceptance_embeds_the_protest_record() {
    let event = rendered(&json!({
        "event_id": 21,
        "event_operation_id": 28,
        "operation_scheme_id": "1",
        "number": "PRO-1",
        "notes": ["Con protesto"],
        "due_date": "2027-01-10",
        "receiver": DEBTOR.request(&[]),
        "evidences": [{
            "number": "14",
            "content": "JVBERi0xLjQK",
            "notaries": [{"first_name": "Luis", "last_name": "Pérez", "job_title": "Notario"}],
            "effective_date": "2027-01-02",
        }],
        "extension_values": {"ValorFEV-TV": "1190000.00", "ValorAceptado": "190000.00", "ValorPendiente": "1000000.00"},
    }));
    assert!(
        event
            .xml
            .contains(r#"<cbc:CustomizationID schemeID="1">481</cbc:CustomizationID>"#)
    );
    assert!(event.xml.contains(&custom_tags(
        "InformacionProtesto",
        &[
            ("ValorFEV-TV", "1190000.00"),
            ("ValorAceptado", "190000.00"),
            ("ValorPendiente", "1000000.00")
        ]
    )));
    let record = r#"<cac:LineResponse><cac:LineReference><cbc:LineID>1</cbc:LineID><cac:DocumentReference><cbc:ID>14</cbc:ID><cbc:DocumentDescription>Acta de Protesto</cbc:DocumentDescription><cac:Attachment><cbc:EmbeddedDocumentBinaryObject format="Archivo. PDF" mimeCode="PDF" encodingCode="base 64, UTF-8" characterSetCode="UTF-8" filename="Acta de protesto, PDF">JVBERi0xLjQK</cbc:EmbeddedDocumentBinaryObject></cac:Attachment><cac:IssuerParty><cac:Person><cbc:FirstName>Luis</cbc:FirstName><cbc:FamilyName>Pérez</cbc:FamilyName><cbc:JobTitle>Notario</cbc:JobTitle></cac:Person></cac:IssuerParty></cac:DocumentReference></cac:LineReference><cac:Response><cbc:Description>Este documento corresponde al Acta de Protesto</cbc:Description><cbc:EffectiveDate>2027-01-02</cbc:EffectiveDate></cac:Response></cac:LineResponse>"#;
    let responses = format!(
        "<cac:DocumentResponse>{}{}{record}</cac:DocumentResponse>",
        response("048", "", "Protesto", ""),
        invoice_reference(&due("2027-01-10"))
    );
    assert!(event.xml.contains(&body(
        &["Con protesto"],
        &[sender(""), receiver(DEBTOR, "")].concat(),
        &responses
    )));
    assert_eq!(
        event.cude,
        cude(
            "PRO-1",
            [ORACLE.number, DEBTOR.number],
            "048",
            [INVOICE, SALES_INVOICE]
        )
    );
}

#[test]
fn economic_rights_transfer_identifies_assignor_assignee_and_debtor() {
    let event = rendered(&json!({
        "event_id": 22,
        "event_operation_id": 30,
        "number": "TDE-1",
        "due_date": "2027-01-10",
        "sender_legal_entities": [ORACLE.request(&[("amount", "1190000.00")])],
        "receiver": FACTOR.request(&[]),
        "receiver_legal_entities": [FACTOR.request(&[("amount", "1190000.00")])],
        "reference_issuers": [DEBTOR.request(&[])],
        "extension_values": {
            "MedioPago": "10",
            "FactordeDescuento": "5",
            "PrecioPagarseFEV": "1130500.00",
            "ValorTransferenciaDerechos": "1190000.00",
        },
    }));
    assert!(event.xml.contains(&heading("491", "TDE-1")));
    assert!(event.xml.contains(&custom_tags(
        "InformacionTransferenciaDerechos",
        &[
            ("ValorTransferenciaDerechos", "1190000.00"),
            ("PrecioPagarseFEV", "1130500.00"),
            ("FactordeDescuento", "5"),
            ("MedioPago", "10")
        ]
    )));
    let reference = invoice_reference(&format!(
        "{}<cac:IssuerParty>{}</cac:IssuerParty>",
        due("2027-01-10"),
        DEBTOR.tax_scheme()
    ));
    let responses = format!(
        "<cac:DocumentResponse>{}{reference}</cac:DocumentResponse>",
        response("049", "", "Transferencia de los derechos económicos", "")
    );
    let parties = [
        sender(&ORACLE.legal_entity(&amount("1190000.00"))),
        receiver(FACTOR, &FACTOR.legal_entity(&amount("1190000.00"))),
    ]
    .concat();
    assert!(event.xml.contains(&body(&[], &parties, &responses)));
    assert_eq!(
        event.cude,
        cude(
            "TDE-1",
            [ORACLE.number, FACTOR.number],
            "049",
            [INVOICE, SALES_INVOICE]
        )
    );
}

#[test]
fn economic_rights_transfer_payment_is_reported_to_the_dian() {
    let event = rendered(&json!({
        "event_id": 24,
        "event_operation_id": 36,
        "number": "PTR-1",
        "response_list_id": "2",
        "effective_date": "2027-01-09",
        "due_date": "2027-01-10",
        "sender_legal_entities": [ORACLE.request(&[("amount", "1190000.00")])],
        "extension_values": {"ValorActualTituloValor": "1190000.00", "ValorPendienteTituloValor": "0.00"},
    }));
    assert!(event.xml.contains(&heading("512", "PTR-1")));
    assert!(event.xml.contains(&custom_tags(
        "InformacionPagoTransferencia",
        &[
            ("ValorActualTituloValor", "1190000.00"),
            ("ValorPendienteTituloValor", "0.00")
        ]
    )));
    let responses = format!(
        "<cac:DocumentResponse>{}{}</cac:DocumentResponse>",
        response(
            "051",
            r#" listID="2""#,
            "Pago de la transferencia de derechos económicos",
            "<cbc:EffectiveDate>2027-01-09</cbc:EffectiveDate>"
        ),
        invoice_reference(&due("2027-01-10"))
    );
    assert!(
        event.xml.contains(&body(
            &[],
            &[
                sender(&ORACLE.legal_entity(&amount("1190000.00"))),
                receiver(DIAN, "")
            ]
            .concat(),
            &responses
        ))
    );
    assert_eq!(
        event.cude,
        cude(
            "PTR-1",
            [ORACLE.number, DIAN.number],
            "051",
            [INVOICE, SALES_INVOICE]
        )
    );
}

#[test]
fn radian_events_require_the_data_their_structure_depends_on() {
    let error = |request: Value| render(&request).err();
    assert_eq!(
        error(json!({"event_id": 8})),
        Some(DocumentError::Missing("event operation"))
    );
    assert_eq!(
        error(json!({"event_id": 8, "event_operation_id": 6})),
        Some(DocumentError::UnknownEntry("event operation", 6))
    );
    assert_eq!(
        error(json!({"event_id": 8, "event_operation_id": 99})),
        Some(DocumentError::UnknownEntry("event operation", 99))
    );
    assert_eq!(
        error(json!({"event_id": 10, "event_operation_id": 6})),
        Some(DocumentError::Missing("receiver"))
    );
    assert_eq!(
        error(json!({"event_id": 17, "event_operation_id": 21})),
        Some(DocumentError::Missing("referenced event"))
    );
    assert_eq!(
        error(json!({"event_id": 16, "event_operation_id": 17})),
        Some(DocumentError::Missing("mandate"))
    );
    let mut unknown_mandator = mandate(17, "1", "1", &json!({}));
    unknown_mandator["mandate"]["mandator_type_id"] = json!(9);
    assert_eq!(
        error(unknown_mandator),
        Some(DocumentError::UnknownEntry("mandator type", 9))
    );
    let mut unknown_mandatary = mandate(17, "1", "1", &json!({}));
    unknown_mandatary["mandate"]["mandatary_type_id"] = json!(9);
    assert_eq!(
        error(unknown_mandatary),
        Some(DocumentError::UnknownEntry("mandatary type", 9))
    );
}

#[test]
fn acceptance_events_take_a_given_number_and_put_requested_notes_before_the_tacit_note() {
    let event = rendered(&json!({
        "event_id": 5,
        "number": "ACT-1",
        "notes": ["ORACLE TEST SAS OBRANDO EN NOMBRE Y REPRESENTACION DE ORACLE TEST SAS"],
    }));
    assert!(event.xml.contains(&heading("1", "ACT-1")));
    assert!(event.xml.contains("<cbc:Note>ORACLE TEST SAS OBRANDO EN NOMBRE Y REPRESENTACION DE ORACLE TEST SAS</cbc:Note><cbc:Note>Manifiesto bajo la gravedad de juramento"));
}
