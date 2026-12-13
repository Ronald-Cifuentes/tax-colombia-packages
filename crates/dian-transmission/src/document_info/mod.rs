use roxmltree::Node;

use crate::responses::{DataContract, ResponseError, boolean, list, nested, number, text};

#[derive(Debug, Clone, PartialEq)]
pub struct DocumentInfoResponse {
    pub compressed_document_info: Option<String>,
    pub document_info: Vec<Documento>,
    pub status_code: Option<String>,
    pub status_description: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Documento {
    pub document_code: Option<String>,
    pub document_description: Option<String>,
    pub document_tags: Vec<Nota>,
    pub document_type_id: Option<String>,
    pub document_type_name: Option<String>,
    pub emisor: Option<Entidad>,
    pub estado: Vec<(i32, Option<String>)>,
    pub eventos: Vec<Evento>,
    pub legitimo_tenedor: Option<LegitimoTenedor>,
    pub numero_documento: Option<NumeroDocumento>,
    pub receptor: Option<Entidad>,
    pub referencias: Vec<ReferenciaDocumento>,
    pub total_e_impuestos: Option<TotalEImpuestos>,
    pub uuid: Option<String>,
    pub validaciones_doc: Vec<ValidacionDoc>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Nota {
    pub concepto_correccion: Option<ConceptoCorreccion>,
    pub emisor: Option<Entidad>,
    pub legitimo_tenedor: Option<LegitimoTenedor>,
    pub nombre_tipo_documento: Option<String>,
    pub numero_documento: Option<NumeroDocumento>,
    pub receptor: Option<Entidad>,
    pub total_e_impuestos: Option<TotalEImpuestos>,
    pub uuid: Option<String>,
    pub validaciones_doc: Vec<ValidacionDoc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConceptoCorreccion {
    pub codigo: Option<String>,
    pub descripcion: Option<String>,
    pub nombre: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entidad {
    pub nombre: Option<String>,
    pub numero_doc: Option<String>,
    pub procedencia: Option<String>,
    pub tipo_doc: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegitimoTenedor {
    pub fecha_inscripcion_como_titulo_valor: Option<String>,
    pub nombre: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumeroDocumento {
    pub fecha_emision: Option<String>,
    pub fecha_firma: Option<String>,
    pub folio: Option<String>,
    pub serie: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TotalEImpuestos {
    pub iva: f64,
    pub total: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidacionDoc {
    pub is_notification: bool,
    pub is_valida: bool,
    pub mensaje_error: Option<String>,
    pub nombre: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evento {
    pub codigo: Option<String>,
    pub descripcion: Option<String>,
    pub emisor: Option<Entidad>,
    pub numero_documento: Option<NumeroDocumento>,
    pub receptor: Option<Entidad>,
    pub referencias_documento: Vec<ReferenciaDocumento>,
    pub uuid: Option<String>,
    pub validaciones_doc: Vec<ValidacionDoc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenciaDocumento {
    pub descripcion: Option<String>,
    pub document_type_id: Option<String>,
    pub document_type_name: Option<String>,
    pub emisor: Option<Entidad>,
    pub fecha: Option<String>,
    pub receptor: Option<Entidad>,
    pub uuid: Option<String>,
}

impl DataContract for DocumentInfoResponse {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            compressed_document_info: text(element, "CompressedDocumentInfo"),
            document_info: list(element, "DocumentInfo")?,
            status_code: text(element, "StatusCode"),
            status_description: text(element, "StatusDescription"),
        })
    }
}

impl DataContract for Documento {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            document_code: text(element, "DocumentCode"),
            document_description: text(element, "DocumentDescription"),
            document_tags: list(element, "DocumentTags")?,
            document_type_id: text(element, "DocumentTypeId"),
            document_type_name: text(element, "DocumentTypeName"),
            emisor: nested(element, "Emisor")?,
            estado: list(element, "Estado")?,
            eventos: list(element, "Eventos")?,
            legitimo_tenedor: nested(element, "LegitimoTenedor")?,
            numero_documento: nested(element, "NumeroDocumento")?,
            receptor: nested(element, "Receptor")?,
            referencias: list(element, "Referencias")?,
            total_e_impuestos: nested(element, "TotalEImpuestos")?,
            uuid: text(element, "UUID"),
            validaciones_doc: list(element, "ValidacionesDoc")?,
        })
    }
}

impl DataContract for Nota {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            concepto_correccion: nested(element, "ConceptoCorreccion")?,
            emisor: nested(element, "Emisor")?,
            legitimo_tenedor: nested(element, "LegitimoTenedor")?,
            nombre_tipo_documento: text(element, "NombreTipoDocumento"),
            numero_documento: nested(element, "NumeroDocumento")?,
            receptor: nested(element, "Receptor")?,
            total_e_impuestos: nested(element, "TotalEImpuestos")?,
            uuid: text(element, "UUID"),
            validaciones_doc: list(element, "ValidacionesDoc")?,
        })
    }
}

impl DataContract for ConceptoCorreccion {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            codigo: text(element, "Codigo"),
            descripcion: text(element, "Descripcion"),
            nombre: text(element, "Nombre"),
        })
    }
}

impl DataContract for Entidad {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            nombre: text(element, "Nombre"),
            numero_doc: text(element, "NumeroDoc"),
            procedencia: text(element, "Procedencia"),
            tipo_doc: text(element, "TipoDoc"),
        })
    }
}

impl DataContract for LegitimoTenedor {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            fecha_inscripcion_como_titulo_valor: text(element, "FechaInscripcionComoTituloValor"),
            nombre: text(element, "Nombre"),
        })
    }
}

impl DataContract for NumeroDocumento {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            fecha_emision: text(element, "FechaEmision"),
            fecha_firma: text(element, "FechaFirma"),
            folio: text(element, "Folio"),
            serie: text(element, "Serie"),
        })
    }
}

impl DataContract for TotalEImpuestos {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            iva: number(element, "Iva")?,
            total: number(element, "Total")?,
        })
    }
}

impl DataContract for ValidacionDoc {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            is_notification: boolean(element, "IsNotification")?,
            is_valida: boolean(element, "IsValida")?,
            mensaje_error: text(element, "MensajeError"),
            nombre: text(element, "Nombre"),
            status: text(element, "Status"),
        })
    }
}

impl DataContract for Evento {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            codigo: text(element, "Codigo"),
            descripcion: text(element, "Descripcion"),
            emisor: nested(element, "Emisor")?,
            numero_documento: nested(element, "NumeroDocumento")?,
            receptor: nested(element, "Receptor")?,
            referencias_documento: list(element, "ReferenciasDocumento")?,
            uuid: text(element, "UUID"),
            validaciones_doc: list(element, "ValidacionesDoc")?,
        })
    }
}

impl DataContract for ReferenciaDocumento {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok(Self {
            descripcion: text(element, "Descripcion"),
            document_type_id: text(element, "DocumentTypeId"),
            document_type_name: text(element, "DocumentTypeName"),
            emisor: nested(element, "Emisor")?,
            fecha: text(element, "Fecha"),
            receptor: nested(element, "Receptor")?,
            uuid: text(element, "UUID"),
        })
    }
}

impl DataContract for (i32, Option<String>) {
    fn read(element: Node) -> Result<Self, ResponseError> {
        Ok((number(element, "Key")?, text(element, "Value")))
    }
}
