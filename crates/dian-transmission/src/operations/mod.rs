use std::borrow::Cow;
use std::fmt::Write;

use dian_signature::{SignatureError, SoapSecurity, secure_soap_envelope};

use crate::document_info::DocumentInfoResponse;
use crate::environment::Environment;
use crate::responses::{
    AdquirienteResponse, DianResponse, EventResponse, ExchangeEmailResponse, FromSoapResponse,
    NumberRangeResponseList, ResponseError, UploadDocumentResponse,
};

#[cfg(test)]
mod tests;

const ENVELOPE_NAMESPACE: &str = "http://www.w3.org/2003/05/soap-envelope";
const SERVICE_NAMESPACE: &str = "http://wcf.dian.colombia";
const ADDRESSING_NAMESPACE: &str = "http://www.w3.org/2005/08/addressing";
const UTILITY_NAMESPACE: &str =
    "http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd";
const DESTINATION_ID: &str = "id-To";

pub trait Operation {
    const NAME: &'static str;
    type Response: FromSoapResponse;

    fn parameters(&self) -> Vec<(&'static str, &str)>;

    fn request(
        &self,
        environment: Environment,
        security: &SoapSecurity,
    ) -> Result<String, SignatureError> {
        secure_soap_envelope(
            &envelope(Self::NAME, &self.parameters(), environment),
            security,
        )
    }

    fn response(xml: &str) -> Result<Self::Response, ResponseError> {
        Self::Response::from_soap_response(xml)
    }
}

macro_rules! operations {
    ($($operation:ident($($field:ident => $element:literal),+) -> $response:ty;)+) => {
        $(
            pub struct $operation<'a> {
                $(pub $field: &'a str,)+
            }

            impl Operation for $operation<'_> {
                const NAME: &'static str = stringify!($operation);
                type Response = $response;

                fn parameters(&self) -> Vec<(&'static str, &str)> {
                    vec![$(($element, self.$field)),+]
                }
            }
        )+
    };
}

operations! {
    GetAcquirer(identification_type => "identificationType", identification_number => "identificationNumber") -> AdquirienteResponse;
    GetDocumentInfo(uuid => "uuid") -> DocumentInfoResponse;
    GetNumberingRange(account_code => "accountCode", account_code_t => "accountCodeT", software_code => "softwareCode") -> NumberRangeResponseList;
    GetReferenceNotes(track_id => "trackId") -> DianResponse;
    GetStatus(track_id => "trackId") -> DianResponse;
    GetStatusEvent(track_id => "trackId") -> DianResponse;
    GetStatusZip(track_id => "trackId") -> Vec<DianResponse>;
    GetXmlByDocumentKey(track_id => "trackId") -> EventResponse;
    SendBillAsync(file_name => "fileName", content_file => "contentFile") -> UploadDocumentResponse;
    SendBillAttachmentAsync(file_name => "fileName", content_file => "contentFile") -> UploadDocumentResponse;
    SendBillSync(file_name => "fileName", content_file => "contentFile") -> DianResponse;
    SendEventUpdateStatus(content_file => "contentFile") -> DianResponse;
    SendNominaSync(content_file => "contentFile") -> DianResponse;
    SendTestSetAsync(file_name => "fileName", content_file => "contentFile", test_set_id => "testSetId") -> UploadDocumentResponse;
}

pub struct GetExchangeEmails;

impl Operation for GetExchangeEmails {
    const NAME: &'static str = "GetExchangeEmails";
    type Response = ExchangeEmailResponse;

    fn parameters(&self) -> Vec<(&'static str, &str)> {
        Vec::new()
    }
}

fn envelope(operation: &str, parameters: &[(&str, &str)], environment: Environment) -> String {
    let body = parameters
        .iter()
        .fold(String::new(), |mut body, (element, value)| {
            let _ = write!(body, "<wcf:{element}>{}</wcf:{element}>", escape(value));
            body
        });
    let endpoint = environment.endpoint();
    format!(
        "<soap:Envelope xmlns:soap=\"{ENVELOPE_NAMESPACE}\" xmlns:wcf=\"{SERVICE_NAMESPACE}\">\
         <soap:Header xmlns:wsa=\"{ADDRESSING_NAMESPACE}\">\
         <wsa:Action>{SERVICE_NAMESPACE}/IWcfDianCustomerServices/{operation}</wsa:Action>\
         <wsa:To xmlns:wsu=\"{UTILITY_NAMESPACE}\" wsu:Id=\"{DESTINATION_ID}\">{endpoint}</wsa:To>\
         </soap:Header><soap:Body><wcf:{operation}>{body}</wcf:{operation}></soap:Body></soap:Envelope>"
    )
}

fn escape(value: &str) -> Cow<'_, str> {
    if value.contains(['&', '<', '>']) {
        Cow::Owned(
            value
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;"),
        )
    } else {
        Cow::Borrowed(value)
    }
}
