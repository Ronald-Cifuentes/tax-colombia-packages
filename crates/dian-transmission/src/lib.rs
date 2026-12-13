mod document_info;
mod environment;
mod operations;
mod packaging;
mod responses;

pub use document_info::{
    ConceptoCorreccion, DocumentInfoResponse, Documento, Entidad, Evento, LegitimoTenedor, Nota,
    NumeroDocumento, ReferenciaDocumento, TotalEImpuestos, ValidacionDoc,
};
pub use environment::{Environment, SOAP_CONTENT_TYPE};
pub use operations::{
    GetAcquirer, GetDocumentInfo, GetExchangeEmails, GetNumberingRange, GetReferenceNotes,
    GetStatus, GetStatusEvent, GetStatusZip, GetXmlByDocumentKey, Operation, SendBillAsync,
    SendBillAttachmentAsync, SendBillSync, SendEventUpdateStatus, SendNominaSync, SendTestSetAsync,
};
pub use packaging::{PackagingError, package};
pub use responses::{
    AdquirienteResponse, DianResponse, EventResponse, ExchangeEmailResponse, FromSoapResponse,
    NumberRangeResponse, NumberRangeResponseList, ResponseError, UploadDocumentResponse,
    XmlParamsResponseTrackId,
};
