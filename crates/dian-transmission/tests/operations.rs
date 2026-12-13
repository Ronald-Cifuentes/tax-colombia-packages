use dian_signature::{Credentials, SoapSecurity};
use dian_transmission::{
    Environment, GetAcquirer, GetDocumentInfo, GetExchangeEmails, GetNumberingRange,
    GetReferenceNotes, GetStatus, GetStatusEvent, GetStatusZip, GetXmlByDocumentKey, Operation,
    SOAP_CONTENT_TYPE, SendBillAsync, SendBillAttachmentAsync, SendBillSync, SendEventUpdateStatus,
    SendNominaSync, SendTestSetAsync,
};
use roxmltree::{Document, Node};

const SERVICE: &str = "http://wcf.dian.colombia";
const SECURITY: &str =
    "http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-secext-1.0.xsd";

#[derive(Debug, PartialEq)]
struct Request {
    action: String,
    destination: String,
    body: Vec<(String, String)>,
}

fn credentials() -> Credentials {
    let keystore = dian_test_credentials::modern();
    Credentials::from_pkcs12(&keystore.pkcs12, &keystore.password).expect("modern keystore opens")
}

fn text(node: Node) -> String {
    node.text().unwrap_or_default().to_owned()
}

fn request<O: Operation>(operation: &O, environment: Environment) -> Request {
    let credentials = credentials();
    let security = SoapSecurity {
        credentials: &credentials,
        created: "2026-12-11T15:20:30.123Z",
        expires: "2026-12-11T15:21:30.123Z",
    };
    let xml = operation
        .request(environment, &security)
        .expect("secured request");
    let document = Document::parse(&xml).expect("well-formed request");
    let element = |name: &str| {
        document
            .descendants()
            .find(|node| node.tag_name().name() == name)
            .expect("request element")
    };
    assert_eq!(
        text(element("BinarySecurityToken")),
        credentials.certificate_base64()
    );
    let operation_element = element(O::NAME);
    assert_eq!(operation_element.tag_name().namespace(), Some(SERVICE));
    Request {
        action: text(element("Action")),
        destination: text(element("To")),
        body: operation_element
            .children()
            .filter(Node::is_element)
            .map(|parameter| (parameter.tag_name().name().to_owned(), text(parameter)))
            .collect(),
    }
}

fn expected(operation: &str, environment: Environment, body: &[(&str, &str)]) -> Request {
    Request {
        action: format!("http://wcf.dian.colombia/IWcfDianCustomerServices/{operation}"),
        destination: environment.endpoint().to_owned(),
        body: body
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect(),
    }
}

#[test]
fn endpoints_and_content_type_match_the_dian_service() {
    assert_eq!(
        Environment::Habilitation.endpoint(),
        "https://vpfe-hab.dian.gov.co/WcfDianCustomerServices.svc"
    );
    assert_eq!(
        Environment::Production.endpoint(),
        "https://vpfe.dian.gov.co/WcfDianCustomerServices.svc"
    );
    assert_eq!(SOAP_CONTENT_TYPE, "application/soap+xml;charset=utf-8");
}

#[test]
fn query_operations_send_their_identifiers() {
    let environment = Environment::Habilitation;
    let track_id = "8bb918b1";
    assert_eq!(
        request(&GetStatus { track_id }, environment),
        expected("GetStatus", environment, &[("trackId", track_id)])
    );
    assert_eq!(
        request(&GetStatusZip { track_id }, environment),
        expected("GetStatusZip", environment, &[("trackId", track_id)])
    );
    assert_eq!(
        request(&GetStatusEvent { track_id }, environment),
        expected("GetStatusEvent", environment, &[("trackId", track_id)])
    );
    assert_eq!(
        request(&GetReferenceNotes { track_id }, environment),
        expected("GetReferenceNotes", environment, &[("trackId", track_id)])
    );
    assert_eq!(
        request(&GetXmlByDocumentKey { track_id }, environment),
        expected("GetXmlByDocumentKey", environment, &[("trackId", track_id)])
    );
    assert_eq!(
        request(&GetDocumentInfo { uuid: track_id }, environment),
        expected("GetDocumentInfo", environment, &[("uuid", track_id)])
    );
    assert_eq!(
        request(&GetExchangeEmails, environment),
        expected("GetExchangeEmails", environment, &[])
    );
}

#[test]
fn registry_operations_send_their_parameters_in_schema_order() {
    let environment = Environment::Production;
    assert_eq!(
        request(
            &GetNumberingRange {
                account_code: "900765432",
                account_code_t: "900765432",
                software_code: "56f2ae4e-9812-4fad-9255-08fcfcd5ccb0",
            },
            environment
        ),
        expected(
            "GetNumberingRange",
            environment,
            &[
                ("accountCode", "900765432"),
                ("accountCodeT", "900765432"),
                ("softwareCode", "56f2ae4e-9812-4fad-9255-08fcfcd5ccb0"),
            ]
        )
    );
    assert_eq!(
        request(
            &GetAcquirer {
                identification_type: "31",
                identification_number: "1020304050",
            },
            environment
        ),
        expected(
            "GetAcquirer",
            environment,
            &[
                ("identificationType", "31"),
                ("identificationNumber", "1020304050"),
            ]
        )
    );
}

#[test]
fn submission_operations_send_zipped_content() {
    let environment = Environment::Habilitation;
    let file_name = "z09007654320002600000002.zip";
    let content_file = "UEsDBBQAAAAIAA==";
    let zipped = [("fileName", file_name), ("contentFile", content_file)];
    assert_eq!(
        request(
            &SendBillSync {
                file_name,
                content_file
            },
            environment
        ),
        expected("SendBillSync", environment, &zipped)
    );
    assert_eq!(
        request(
            &SendBillAsync {
                file_name,
                content_file
            },
            environment
        ),
        expected("SendBillAsync", environment, &zipped)
    );
    assert_eq!(
        request(
            &SendBillAttachmentAsync {
                file_name,
                content_file
            },
            environment
        ),
        expected("SendBillAttachmentAsync", environment, &zipped)
    );
    assert_eq!(
        request(
            &SendTestSetAsync {
                file_name,
                content_file,
                test_set_id: "4de36cb4-9973-4ea4-a156-34e909aa24dc",
            },
            environment
        ),
        expected(
            "SendTestSetAsync",
            environment,
            &[
                ("fileName", file_name),
                ("contentFile", content_file),
                ("testSetId", "4de36cb4-9973-4ea4-a156-34e909aa24dc"),
            ]
        )
    );
    assert_eq!(
        request(&SendEventUpdateStatus { content_file }, environment),
        expected(
            "SendEventUpdateStatus",
            environment,
            &[("contentFile", content_file)]
        )
    );
    assert_eq!(
        request(&SendNominaSync { content_file }, environment),
        expected(
            "SendNominaSync",
            environment,
            &[("contentFile", content_file)]
        )
    );
}

#[test]
fn requests_carry_a_must_understand_security_header() {
    let credentials = credentials();
    let security = SoapSecurity {
        credentials: &credentials,
        created: "2026-12-11T15:20:30.123Z",
        expires: "2026-12-11T15:21:30.123Z",
    };
    let xml = GetStatus {
        track_id: "8bb918b1",
    }
    .request(Environment::Habilitation, &security)
    .expect("secured request");
    let document = Document::parse(&xml).expect("well-formed request");
    let header = document
        .descendants()
        .find(|node| node.has_tag_name((SECURITY, "Security")))
        .expect("security header");
    assert_eq!(
        header.attribute(("http://www.w3.org/2003/05/soap-envelope", "mustUnderstand")),
        Some("true")
    );
    assert!(xml.contains("<ds:Reference URI=\"#id-To\">"));
}
