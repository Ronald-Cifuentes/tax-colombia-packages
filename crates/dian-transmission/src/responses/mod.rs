use std::fmt;
use std::str::FromStr;

use roxmltree::{Document, Node};

#[cfg(test)]
mod tests;

const ENVELOPE_NAMESPACE: &str = "http://www.w3.org/2003/05/soap-envelope";
const INSTANCE_NAMESPACE: &str = "http://www.w3.org/2001/XMLSchema-instance";

pub trait FromSoapResponse: Sized {
    fn from_soap_response(xml: &str) -> Result<Self, ResponseError>;
}

pub(crate) trait DataContract: Sized {
    fn read(element: Node) -> Result<Self, ResponseError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResponseError {
    MalformedXml(String),
    MissingElement(&'static str),
    Fault {
        code: String,
        subcode: Option<String>,
        reason: String,
    },
    InvalidValue {
        element: &'static str,
        value: String,
    },
}

impl fmt::Display for ResponseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MalformedXml(reason) => write!(formatter, "malformed SOAP response: {reason}"),
            Self::MissingElement(name) => write!(formatter, "SOAP response lacks {name}"),
            Self::Fault {
                code,
                subcode,
                reason,
            } => write!(
                formatter,
                "SOAP fault {code} {}: {reason}",
                subcode.as_deref().unwrap_or_default()
            ),
            Self::InvalidValue { element, value } => {
                write!(
                    formatter,
                    "element {element} has the invalid value \"{value}\""
                )
            }
        }
    }
}

impl std::error::Error for ResponseError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DianResponse {
    pub error_message: Vec<String>,
    pub is_valid: bool,
    pub status_code: Option<String>,
    pub status_description: Option<String>,
    pub status_message: Option<String>,
    pub xml_base64_bytes: Option<String>,
    pub xml_document_key: Option<String>,
    pub xml_file_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadDocumentResponse {
    pub error_message_list: Vec<XmlParamsResponseTrackId>,
    pub zip_key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlParamsResponseTrackId {
    pub document_key: Option<String>,
    pub processed_message: Option<String>,
    pub sender_code: Option<String>,
    pub success: bool,
    pub xml_file_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberRangeResponseList {
    pub operation_code: Option<String>,
    pub operation_description: Option<String>,
    pub response_list: Vec<NumberRangeResponse>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberRangeResponse {
    pub resolution_number: Option<String>,
    pub resolution_date: Option<String>,
    pub prefix: Option<String>,
    pub from_number: i64,
    pub to_number: i64,
    pub valid_date_from: Option<String>,
    pub valid_date_to: Option<String>,
    pub technical_key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventResponse {
    pub code: Option<String>,
    pub message: Option<String>,
    pub validation_date: Option<String>,
    pub xml_bytes_base64: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExchangeEmailResponse {
    pub csv_base64_bytes: Option<String>,
    pub message: Option<String>,
    pub status_code: Option<String>,
    pub success: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdquirienteResponse {
    pub message: Option<String>,
    pub receiver_email: Option<String>,
    pub receiver_name: Option<String>,
    pub status_code: Option<String>,
}

impl DataContract for DianResponse {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            error_message: strings(element, "ErrorMessage"),
            is_valid: boolean(element, "IsValid")?,
            status_code: text(element, "StatusCode"),
            status_description: text(element, "StatusDescription"),
            status_message: text(element, "StatusMessage"),
            xml_base64_bytes: text(element, "XmlBase64Bytes"),
            xml_document_key: text(element, "XmlDocumentKey"),
            xml_file_name: text(element, "XmlFileName"),
        })
    }
}

impl DataContract for Vec<DianResponse> {
    fn read(element: Node) -> Result<Self, ResponseError> {
        element
            .children()
            .filter(Node::is_element)
            .map(DianResponse::read)
            .collect()
    }
}

impl DataContract for UploadDocumentResponse {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            error_message_list: list(element, "ErrorMessageList")?,
            zip_key: text(element, "ZipKey"),
        })
    }
}

impl DataContract for XmlParamsResponseTrackId {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            document_key: text(element, "DocumentKey"),
            processed_message: text(element, "ProcessedMessage"),
            sender_code: text(element, "SenderCode"),
            success: boolean(element, "Success")?,
            xml_file_name: text(element, "XmlFileName"),
        })
    }
}

impl DataContract for NumberRangeResponseList {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            operation_code: text(element, "OperationCode"),
            operation_description: text(element, "OperationDescription"),
            response_list: list(element, "ResponseList")?,
        })
    }
}

impl DataContract for NumberRangeResponse {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            resolution_number: text(element, "ResolutionNumber"),
            resolution_date: text(element, "ResolutionDate"),
            prefix: text(element, "Prefix"),
            from_number: number(element, "FromNumber")?,
            to_number: number(element, "ToNumber")?,
            valid_date_from: text(element, "ValidDateFrom"),
            valid_date_to: text(element, "ValidDateTo"),
            technical_key: text(element, "TechnicalKey"),
        })
    }
}

impl DataContract for EventResponse {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            code: text(element, "Code"),
            message: text(element, "Message"),
            validation_date: text(element, "ValidationDate"),
            xml_bytes_base64: text(element, "XmlBytesBase64"),
        })
    }
}

impl DataContract for ExchangeEmailResponse {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            csv_base64_bytes: text(element, "CsvBase64Bytes"),
            message: text(element, "Message"),
            status_code: text(element, "StatusCode"),
            success: boolean(element, "Success")?,
        })
    }
}

impl DataContract for AdquirienteResponse {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            message: text(element, "Message"),
            receiver_email: text(element, "ReceiverEmail"),
            receiver_name: text(element, "ReceiverName"),
            status_code: text(element, "StatusCode"),
        })
    }
}

macro_rules! from_soap_response {
    ($($contract:ty),+) => {
        $(
            impl FromSoapResponse for $contract {
                fn from_soap_response(xml: &str) -> Result<Self, ResponseError> {
                    read_result(xml)
                }
            }
        )+
    };
}

from_soap_response!(
    DianResponse,
    Vec<DianResponse>,
    UploadDocumentResponse,
    NumberRangeResponseList,
    EventResponse,
    ExchangeEmailResponse,
    AdquirienteResponse,
    crate::document_info::DocumentInfoResponse
);

fn read_result<T: DataContract>(xml: &str) -> Result<T, ResponseError> {
    let document =
        Document::parse(xml).map_err(|error| ResponseError::MalformedXml(error.to_string()))?;
    let body =
        soap_child(document.root_element(), "Body").ok_or(ResponseError::MissingElement("Body"))?;
    let content = body
        .first_element_child()
        .ok_or(ResponseError::MissingElement("Body content"))?;
    if content.has_tag_name((ENVELOPE_NAMESPACE, "Fault")) {
        return Err(fault(content));
    }
    T::read(
        content
            .first_element_child()
            .ok_or(ResponseError::MissingElement("Result"))?,
    )
}

fn fault(element: Node) -> ResponseError {
    let code = soap_child(element, "Code");
    let value = |parent: Option<Node>| {
        parent
            .and_then(|node| soap_child(node, "Value"))
            .and_then(|node| node.text())
            .map(str::to_owned)
    };
    ResponseError::Fault {
        code: value(code).unwrap_or_default(),
        subcode: value(code.and_then(|node| soap_child(node, "Subcode"))),
        reason: soap_child(element, "Reason")
            .and_then(|reason| soap_child(reason, "Text"))
            .and_then(|text| text.text())
            .unwrap_or_default()
            .to_owned(),
    }
}

fn soap_child<'a, 'input>(parent: Node<'a, 'input>, name: &str) -> Option<Node<'a, 'input>> {
    parent
        .children()
        .find(|node| node.has_tag_name((ENVELOPE_NAMESPACE, name)))
}

fn element<'a, 'input>(parent: Node<'a, 'input>, name: &str) -> Option<Node<'a, 'input>> {
    parent
        .children()
        .find(|node| node.is_element() && node.tag_name().name() == name)
        .filter(|node| node.attribute((INSTANCE_NAMESPACE, "nil")) != Some("true"))
}

pub(crate) fn text(parent: Node, name: &str) -> Option<String> {
    element(parent, name).map(|node| node.text().unwrap_or_default().to_owned())
}

pub(crate) fn boolean(parent: Node, name: &'static str) -> Result<bool, ResponseError> {
    match text(parent, name).as_deref().map(str::trim) {
        None | Some("false" | "0") => Ok(false),
        Some("true" | "1") => Ok(true),
        Some(other) => Err(ResponseError::InvalidValue {
            element: name,
            value: other.to_owned(),
        }),
    }
}

pub(crate) fn number<T: FromStr + Default>(
    parent: Node,
    name: &'static str,
) -> Result<T, ResponseError> {
    text(parent, name).map_or(Ok(T::default()), |value| {
        value
            .trim()
            .parse()
            .map_err(|_| ResponseError::InvalidValue {
                element: name,
                value,
            })
    })
}

fn strings(parent: Node, name: &str) -> Vec<String> {
    element(parent, name).map_or_else(Vec::new, |array| {
        array
            .children()
            .filter(Node::is_element)
            .map(|item| item.text().unwrap_or_default().to_owned())
            .collect()
    })
}

pub(crate) fn list<T: DataContract>(parent: Node, name: &str) -> Result<Vec<T>, ResponseError> {
    element(parent, name).map_or_else(
        || Ok(Vec::new()),
        |array| {
            array
                .children()
                .filter(Node::is_element)
                .map(T::read)
                .collect()
        },
    )
}

pub(crate) fn nested<T: DataContract>(
    parent: Node,
    name: &str,
) -> Result<Option<T>, ResponseError> {
    element(parent, name).map(T::read).transpose()
}
