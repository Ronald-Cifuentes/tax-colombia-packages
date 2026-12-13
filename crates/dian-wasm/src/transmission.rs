use std::collections::HashMap;

use dian_signature::{Credentials, SoapSecurity};
use dian_transmission::{
    AdquirienteResponse, ConceptoCorreccion, DianResponse, DocumentInfoResponse, Documento,
    Entidad, Environment, EventResponse, Evento, ExchangeEmailResponse, GetAcquirer,
    GetDocumentInfo, GetExchangeEmails, GetNumberingRange, GetReferenceNotes, GetStatus,
    GetStatusEvent, GetStatusZip, GetXmlByDocumentKey, LegitimoTenedor, Nota, NumberRangeResponse,
    NumberRangeResponseList, NumeroDocumento, Operation, ReferenciaDocumento, SOAP_CONTENT_TYPE,
    SendBillAsync, SendBillAttachmentAsync, SendBillSync, SendEventUpdateStatus, SendNominaSync,
    SendTestSetAsync, TotalEImpuestos, UploadDocumentResponse, ValidacionDoc,
    XmlParamsResponseTrackId, package,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::Failure;
use crate::json::{Json, objects};

#[derive(Deserialize)]
#[serde(remote = "Environment", rename_all = "snake_case")]
enum EnvironmentName {
    Habilitation,
    Production,
}

#[derive(Deserialize)]
struct SoapRequest {
    operation: String,
    #[serde(default)]
    parameters: HashMap<String, String>,
    #[serde(with = "EnvironmentName")]
    environment: Environment,
    password: String,
    created: String,
    expires: String,
}

#[derive(Deserialize)]
struct SoapReply {
    operation: String,
    xml: String,
}

#[derive(Deserialize)]
struct Archive {
    file_name: String,
    xml: String,
}

objects! {
    DianResponse { error_message, is_valid, status_code, status_description, status_message, xml_base64_bytes, xml_document_key, xml_file_name }
    UploadDocumentResponse { error_message_list, zip_key }
    XmlParamsResponseTrackId { document_key, processed_message, sender_code, success, xml_file_name }
    NumberRangeResponseList { operation_code, operation_description, response_list }
    NumberRangeResponse { resolution_number, resolution_date, prefix, from_number, to_number, valid_date_from, valid_date_to, technical_key }
    EventResponse { code, message, validation_date, xml_bytes_base64 }
    ExchangeEmailResponse { csv_base64_bytes, message, status_code, success }
    AdquirienteResponse { message, receiver_email, receiver_name, status_code }
    DocumentInfoResponse { compressed_document_info, document_info, status_code, status_description }
    Documento {
        document_code, document_description, document_tags, document_type_id, document_type_name, emisor, estado, eventos,
        legitimo_tenedor, numero_documento, receptor, referencias, total_e_impuestos, uuid, validaciones_doc
    }
    Nota {
        concepto_correccion, emisor, legitimo_tenedor, nombre_tipo_documento, numero_documento, receptor, total_e_impuestos, uuid,
        validaciones_doc
    }
    ConceptoCorreccion { codigo, descripcion, nombre }
    Entidad { nombre, numero_doc, procedencia, tipo_doc }
    LegitimoTenedor { fecha_inscripcion_como_titulo_valor, nombre }
    NumeroDocumento { fecha_emision, fecha_firma, folio, serie }
    TotalEImpuestos { iva, total }
    ValidacionDoc { is_notification, is_valida, mensaje_error, nombre, status }
    Evento { codigo, descripcion, emisor, numero_documento, receptor, referencias_documento, uuid, validaciones_doc }
    ReferenciaDocumento { descripcion, document_type_id, document_type_name, emisor, fecha, receptor, uuid }
}

macro_rules! operations {
    ($($operation:ident { $($field:ident),* })+) => {
        fn envelope(request: &SoapRequest, security: &SoapSecurity) -> Result<String, Failure> {
            let parameter = |name: &str| request.parameters.get(name).map(String::as_str).ok_or_else(|| format!("missing parameter {name}"));
            match request.operation.as_str() {
                $(stringify!($operation) => Ok($operation { $($field: parameter(stringify!($field))?),* }.request(request.environment, security)?),)+
                unknown => Err(Failure(format!("unknown operation {unknown}"))),
            }
        }

        fn parsed(operation: &str, xml: &str) -> Result<Value, Failure> {
            match operation {
                $(stringify!($operation) => Ok($operation::response(xml)?.json()),)+
                unknown => Err(Failure(format!("unknown operation {unknown}"))),
            }
        }
    };
}

operations! {
    GetAcquirer { identification_type, identification_number }
    GetDocumentInfo { uuid }
    GetExchangeEmails {}
    GetNumberingRange { account_code, account_code_t, software_code }
    GetReferenceNotes { track_id }
    GetStatus { track_id }
    GetStatusEvent { track_id }
    GetStatusZip { track_id }
    GetXmlByDocumentKey { track_id }
    SendBillAsync { file_name, content_file }
    SendBillAttachmentAsync { file_name, content_file }
    SendBillSync { file_name, content_file }
    SendEventUpdateStatus { content_file }
    SendNominaSync { content_file }
    SendTestSetAsync { file_name, content_file, test_set_id }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = soapRequest))]
pub fn soap_request(request: &str, pkcs12: &[u8]) -> Result<String, Failure> {
    let request: SoapRequest = serde_json::from_str(request)?;
    let credentials = Credentials::from_pkcs12(pkcs12, &request.password)?;
    let security = SoapSecurity {
        credentials: &credentials,
        created: &request.created,
        expires: &request.expires,
    };
    let body = envelope(&request, &security)?;
    Ok(json!({
        "url": request.environment.endpoint(),
        "method": "POST",
        "headers": { "content-type": SOAP_CONTENT_TYPE },
        "body": body,
    })
    .to_string())
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = soapResponse))]
pub fn soap_response(reply: &str) -> Result<String, Failure> {
    let soap: SoapReply = serde_json::from_str(reply)?;
    Ok(parsed(&soap.operation, &soap.xml)?.to_string())
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = zipDocument))]
pub fn zip_document(archive: &str) -> Result<String, Failure> {
    let archive: Archive = serde_json::from_str(archive)?;
    Ok(package(&archive.file_name, &archive.xml)?)
}
