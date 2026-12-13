use roxmltree::Document;

use crate::header::{DocumentError, Issuer, Moment, colombian_time};
use crate::parties::{DIAN_AGENCY, Party};
use crate::ubl::{Attribute, XmlWriter, single_line};

const CBC: &str = crate::ubl::BASIC_COMPONENTS;
const UBL_VERSION: &str = "UBL 2.1";
const CUSTOMIZATION: &str = "Documentos adjuntos";
const PROFILE: &str = "Factura Electrónica de Venta";
const CONTAINER: &str = "Contenedor de Factura Electrónica";
const RESPONSE_TYPE: &str = "ApplicationResponse";
const VALIDATOR: &str = "Unidad Especial Dirección de Impuestos Y Aduanas Nacionales";
const VALIDATED: &str = "02";
const ALGORITHM: &str = "CUFE-SHA384";
const ROOT_ATTRIBUTES: [Attribute; 8] = [
    (
        "xmlns",
        "urn:oasis:names:specification:ubl:schema:xsd:AttachedDocument-2",
    ),
    ("xmlns:cac", crate::ubl::AGGREGATE_COMPONENTS),
    ("xmlns:cbc", crate::ubl::BASIC_COMPONENTS),
    ("xmlns:ccts", crate::ubl::CORE_COMPONENT_TYPES),
    ("xmlns:ds", crate::ubl::XMLDSIG),
    ("xmlns:ext", crate::ubl::EXTENSION_COMPONENTS),
    ("xmlns:xades", crate::ubl::XADES),
    ("xmlns:xades141", crate::ubl::XADES141),
];

#[derive(Debug, Clone, Copy)]
pub struct Container<'a> {
    pub document: &'a str,
    pub application_response: &'a str,
    pub code: &'a str,
}

pub fn render_attached_document(
    container: &Container,
    issuer: &Issuer,
    receiver: Option<&Party>,
    today: Moment,
) -> Result<String, DocumentError> {
    let document = Document::parse(container.document)
        .map_err(|error| DocumentError::Malformed(error.to_string()))?;
    let number = document
        .root_element()
        .children()
        .find(|node| node.has_tag_name((CBC, "ID")))
        .and_then(|node| node.text())
        .ok_or(DocumentError::Missing("cbc:ID"))?;
    let response = Document::parse(container.application_response)
        .map_err(|error| DocumentError::Malformed(error.to_string()))?;
    let validation = |name: &str| {
        response
            .descendants()
            .find(|node| node.tag_name().name() == name)
            .and_then(|node| node.text())
            .unwrap_or_default()
            .to_owned()
    };
    let (validation_date, validation_time) = (validation("IssueDate"), validation("IssueTime"));
    let sender = issuer.company.party();
    Ok(XmlWriter::document(
        "AttachedDocument",
        &ROOT_ATTRIBUTES,
        |attached| {
            attached.element("ext:UBLExtensions", &[], |extensions| {
                extensions.element("ext:UBLExtension", &[], |extension| {
                    extension.leaf("ext:ExtensionContent", &[], "");
                });
            });
            attached.leaf("cbc:UBLVersionID", &[], UBL_VERSION);
            attached.leaf("cbc:CustomizationID", &[], CUSTOMIZATION);
            attached.leaf("cbc:ProfileID", &[], PROFILE);
            attached.leaf(
                "cbc:ProfileExecutionID",
                &[],
                &single_line(issuer.environment.code),
            );
            attached.leaf("cbc:ID", &[], container.code);
            attached.leaf("cbc:IssueDate", &[], &single_line(today.date));
            attached.leaf("cbc:IssueTime", &[], &colombian_time(today.time));
            attached.leaf("cbc:DocumentType", &[], CONTAINER);
            attached.leaf("cbc:ParentDocumentID", &[], &single_line(number));
            attached.element("cac:SenderParty", &[], |party| {
                write_party_tax_scheme(party, &sender, None);
            });
            if let Some(receiver) = receiver {
                attached.element("cac:ReceiverParty", &[], |party| {
                    write_party_tax_scheme(party, receiver, Some(receiver.organization.code));
                });
            }
            attached.element("cac:Attachment", &[], |attachment| {
                write_external_reference(attachment, container.document);
            });
            attached.element("cac:ParentDocumentLineReference", &[], |line| {
                line.leaf("cbc:LineID", &[], "1");
                line.element("cac:DocumentReference", &[], |reference| {
                    reference.leaf("cbc:ID", &[], &single_line(number));
                    reference.leaf("cbc:UUID", &[("schemeName", ALGORITHM)], container.code);
                    reference.leaf("cbc:IssueDate", &[], &single_line(today.date));
                    reference.leaf("cbc:DocumentType", &[], RESPONSE_TYPE);
                    reference.element("cac:Attachment", &[], |attachment| {
                        write_external_reference(attachment, container.application_response);
                    });
                    reference.element("cac:ResultOfVerification", &[], |verification| {
                        verification.leaf("cbc:ValidatorID", &[], VALIDATOR);
                        verification.leaf("cbc:ValidationResultCode", &[], VALIDATED);
                        verification.leaf("cbc:ValidationDate", &[], &validation_date);
                        verification.leaf("cbc:ValidationTime", &[], &validation_time);
                    });
                });
            });
        },
    ))
}

fn write_party_tax_scheme(writer: &mut XmlWriter, party: &Party, organization: Option<&str>) {
    writer.element("cac:PartyTaxScheme", &[], |scheme| {
        scheme.leaf("cbc:RegistrationName", &[], &single_line(&party.name));
        let dv = single_line(party.dv.as_deref().unwrap_or_default()).into_owned();
        let mut attributes = vec![
            DIAN_AGENCY[0],
            DIAN_AGENCY[1],
            ("schemeID", dv.as_str()),
            ("schemeName", party.identification.code),
        ];
        attributes.extend(organization.map(|code| ("schemeVersionID", code)));
        scheme.leaf(
            "cbc:CompanyID",
            &attributes,
            &single_line(&party.identification_number),
        );
        scheme.leaf(
            "cbc:TaxLevelCode",
            &[("listName", party.regime.code)],
            &single_line(party.liability.code),
        );
        scheme.element("cac:TaxScheme", &[], |tax| {
            tax.leaf("cbc:ID", &[], &single_line(party.tax.code));
            tax.leaf("cbc:Name", &[], &single_line(party.tax.name));
        });
    });
}

fn write_external_reference(writer: &mut XmlWriter, content: &str) {
    writer.element("cac:ExternalReference", &[], |reference| {
        reference.leaf("cbc:MimeCode", &[], "text/xml");
        reference.leaf("cbc:EncodingCode", &[], "UTF-8");
        reference.cdata("cbc:Description", content);
    });
}
