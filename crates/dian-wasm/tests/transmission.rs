use dian_wasm::Failure;
use dian_wasm::transmission::{soap_request, soap_response, zip_document};
use serde_json::{Value, json};

const OPERATIONS: [(&str, &[&str]); 15] = [
    (
        "GetAcquirer",
        &["identification_type", "identification_number"],
    ),
    ("GetDocumentInfo", &["uuid"]),
    ("GetExchangeEmails", &[]),
    (
        "GetNumberingRange",
        &["account_code", "account_code_t", "software_code"],
    ),
    ("GetReferenceNotes", &["track_id"]),
    ("GetStatus", &["track_id"]),
    ("GetStatusEvent", &["track_id"]),
    ("GetStatusZip", &["track_id"]),
    ("GetXmlByDocumentKey", &["track_id"]),
    ("SendBillAsync", &["file_name", "content_file"]),
    ("SendBillAttachmentAsync", &["file_name", "content_file"]),
    ("SendBillSync", &["file_name", "content_file"]),
    ("SendEventUpdateStatus", &["content_file"]),
    ("SendNominaSync", &["content_file"]),
    (
        "SendTestSetAsync",
        &["file_name", "content_file", "test_set_id"],
    ),
];

fn request(operation: &str, parameters: &Value, environment: &str) -> Value {
    json!({
        "operation": operation,
        "parameters": parameters,
        "environment": environment,
        "password": dian_test_credentials::modern().password,
        "created": "2026-12-11T15:15:30.000Z",
        "expires": "2026-12-11T15:16:30.000Z",
    })
}

fn pkcs12() -> &'static [u8] {
    &dian_test_credentials::modern().pkcs12
}

macro_rules! response {
    ($name:literal) => {
        include_str!(concat!(
            "../../dian-transmission/tests/fixtures/responses/",
            $name,
            ".xml"
        ))
    };
}

fn described(operation: &str, xml: &str) -> Value {
    let reply = json!({ "operation": operation, "xml": xml });
    serde_json::from_str(&soap_response(&reply.to_string()).expect("parsed response"))
        .expect("response JSON")
}

#[test]
fn every_operation_becomes_a_signed_post_to_its_environment() {
    for (operation, fields) in OPERATIONS {
        let parameters: Value = fields
            .iter()
            .map(|field| ((*field).to_owned(), json!("value")))
            .collect::<serde_json::Map<_, _>>()
            .into();
        let output: Value = serde_json::from_str(
            &soap_request(
                &request(operation, &parameters, "habilitation").to_string(),
                pkcs12(),
            )
            .expect("request"),
        )
        .expect("request JSON");
        assert_eq!(
            output["url"],
            "https://vpfe-hab.dian.gov.co/WcfDianCustomerServices.svc"
        );
        assert_eq!(output["method"], "POST");
        assert_eq!(
            output["headers"]["content-type"],
            "application/soap+xml;charset=utf-8"
        );
        let body = output["body"].as_str().expect("body");
        assert!(body.contains(&format!("<wcf:{operation}>")), "{operation}");
        assert!(body.contains("<ds:SignatureValue>"), "{operation}");
    }
}

#[test]
fn production_requests_go_to_the_production_endpoint() {
    let output = soap_request(
        &request("GetStatus", &json!({ "track_id": "abc" }), "production").to_string(),
        pkcs12(),
    )
    .expect("request");
    assert!(output.contains("https://vpfe.dian.gov.co/WcfDianCustomerServices.svc"));
}

#[test]
fn request_errors_are_reported() {
    for (operation, fields) in OPERATIONS {
        for (given, missing) in fields.iter().enumerate() {
            let parameters: Value = fields[..given]
                .iter()
                .map(|field| ((*field).to_owned(), json!("value")))
                .collect::<serde_json::Map<_, _>>()
                .into();
            let incomplete = request(operation, &parameters, "habilitation");
            assert_eq!(
                soap_request(&incomplete.to_string(), pkcs12()),
                Err(Failure(format!("missing parameter {missing}")))
            );
        }
    }
    let unknown = request("GetWeather", &json!({}), "habilitation");
    assert_eq!(
        soap_request(&unknown.to_string(), pkcs12()),
        Err(Failure("unknown operation GetWeather".to_owned()))
    );
    assert_eq!(
        soap_request(&unknown.to_string(), b"not a keystore")
            .map_err(|failure| failure.0.starts_with("PKCS#12")),
        Err(true)
    );
    assert_eq!(
        soap_request("{}", pkcs12()),
        Err(Failure(
            "missing field `operation` at line 1 column 2".to_owned()
        ))
    );
}

#[test]
fn responses_of_every_contract_become_json() {
    let sync = described("SendBillSync", response!("send-bill-sync"));
    assert_eq!(sync["is_valid"], false);
    assert!(
        sync["error_message"]
            .as_array()
            .is_some_and(|messages| !messages.is_empty())
    );
    assert!(
        described("GetStatusZip", response!("get-status-zip"))
            .as_array()
            .is_some_and(|responses| responses.len() > 1)
    );
    assert!(described("SendTestSetAsync", response!("send-test-set-async"))["zip_key"].is_string());
    assert!(described("GetNumberingRange", response!("get-numbering-range"))["response_list"][0]["from_number"].is_i64());
    assert!(
        described("GetXmlByDocumentKey", response!("get-xml-by-document-key"))
            .get("xml_bytes_base64")
            .is_some()
    );
    assert!(
        described("GetExchangeEmails", response!("get-exchange-emails"))["success"].is_boolean()
    );
    assert!(
        described("GetAcquirer", response!("get-acquirer"))
            .get("receiver_email")
            .is_some()
    );
    let information = described("GetDocumentInfo", response!("get-document-info"));
    let document = &information["document_info"][0];
    assert_eq!(document["estado"], json!([[2, "Aprobado"], [7, null]]));
    assert_eq!(
        document["document_tags"][0]["total_e_impuestos"],
        json!({ "iva": 19_000.0, "total": 119_000.5 })
    );
    assert_eq!(
        document["document_tags"][0]["concepto_correccion"]["codigo"],
        "2"
    );
    assert!(document["eventos"][0]["referencias_documento"].is_array());
    assert!(document["legitimo_tenedor"].is_object());
}

#[test]
fn response_errors_are_reported() {
    for (operation, _) in OPERATIONS {
        let reply = json!({ "operation": operation, "xml": response!("invalid-security-fault") });
        assert!(
            soap_response(&reply.to_string())
                .expect_err("fault")
                .0
                .starts_with("SOAP fault"),
            "{operation}"
        );
    }
    let unknown = json!({ "operation": "GetWeather", "xml": "" });
    assert_eq!(
        soap_response(&unknown.to_string()),
        Err(Failure("unknown operation GetWeather".to_owned()))
    );
    assert_eq!(
        soap_response("{}"),
        Err(Failure(
            "missing field `operation` at line 1 column 2".to_owned()
        ))
    );
}

#[test]
fn documents_are_zipped_and_base64_encoded() {
    let archive = json!({ "file_name": "fv09001234560002600000001.xml", "xml": "<Invoice/>" });
    assert!(
        zip_document(&archive.to_string())
            .expect("zip")
            .starts_with("UEsDB")
    );
    assert_eq!(
        zip_document("{}"),
        Err(Failure(
            "missing field `file_name` at line 1 column 2".to_owned()
        ))
    );
}
