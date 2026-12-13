use std::borrow::Cow;

use dian::fields::Text;
use dian::ubl::{Amount, Attribute, XmlWriter, single_line};

#[cfg(test)]
mod tests;

pub const SIGNATURE_EXTENSION_CONTENT: usize = 0;
pub(crate) const CENTS: u32 = 2;
const NAMESPACE_PREFIX: &str = "dian:gov:co:facturaelectronica:";
const SCHEMA_INSTANCE: &str = "http://www.w3.org/2001/XMLSchema-instance";

pub(crate) type Field<'a> = (&'static str, Option<Cow<'a, str>>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Kind {
    pub(crate) root: &'static str,
    pub(crate) schema: &'static str,
    pub(crate) version: &'static str,
    pub(crate) xml_type: &'static str,
}

pub(crate) const INDIVIDUAL: Kind = Kind {
    root: "NominaIndividual",
    schema: "NominaIndividualElectronicaXSD.xsd",
    version: "V1.0: Documento Soporte de Pago de Nómina Electrónica",
    xml_type: "102",
};

pub(crate) const ADJUSTMENT: Kind = Kind {
    root: "NominaIndividualDeAjuste",
    schema: "NominaIndividualDeAjusteElectronicaXSD.xsd",
    version: "V1.0: Nota de Ajuste de Documento Soporte de Pago de Nómina Electrónica",
    xml_type: "103",
};

pub(crate) trait Concept {
    fn fields(&self) -> Vec<Field<'_>>;
}

pub(crate) trait Valued {
    fn amounts(&self) -> Vec<Amount>;
}

pub(crate) fn write_document(kind: Kind, body: impl FnOnce(&mut XmlWriter)) -> String {
    let namespace = [NAMESPACE_PREFIX, kind.root].concat();
    let schema_location = format!("{namespace} {}", kind.schema);
    let attributes = [
        ("xmlns", namespace.as_str()),
        ("xmlns:xs", SCHEMA_INSTANCE),
        ("xmlns:ds", "http://www.w3.org/2000/09/xmldsig#"),
        (
            "xmlns:ext",
            "urn:oasis:names:specification:ubl:schema:xsd:CommonExtensionComponents-2",
        ),
        ("xmlns:xades", "http://uri.etsi.org/01903/v1.3.2#"),
        ("xmlns:xades141", "http://uri.etsi.org/01903/v1.4.1#"),
        ("xmlns:xsi", SCHEMA_INSTANCE),
        ("SchemaLocation", ""),
        ("xsi:schemaLocation", schema_location.as_str()),
    ];
    XmlWriter::document(kind.root, &attributes, |root| {
        root.element("ext:UBLExtensions", &[], |extensions| {
            extensions.element("ext:UBLExtension", &[], |extension| {
                extension.empty("ext:ExtensionContent", &[]);
            });
        });
        body(root);
    })
}

pub(crate) fn text(value: &Text) -> Cow<'_, str> {
    single_line(value.as_str())
}

pub(crate) fn amount(value: Amount) -> Cow<'static, str> {
    Cow::Owned(value.fixed(CENTS))
}

pub(crate) fn write_fields(writer: &mut XmlWriter, name: &str, fields: &[Field]) {
    let attributes: Vec<Attribute> = fields
        .iter()
        .filter_map(|(key, value)| Some((*key, value.as_deref()?)))
        .collect();
    writer.empty(name, &attributes);
}

pub(crate) fn write_if_any(writer: &mut XmlWriter, name: &str, fields: &[Field]) {
    if fields.iter().any(|(_, value)| value.is_some()) {
        write_fields(writer, name, fields);
    }
}

pub(crate) fn write_concepts<T: Concept>(writer: &mut XmlWriter, name: &str, concepts: &[T]) {
    for concept in concepts {
        write_fields(writer, name, &concept.fields());
    }
}

pub(crate) fn write_group<T: Concept>(
    writer: &mut XmlWriter,
    group: &str,
    name: &str,
    concepts: &[T],
) {
    if !concepts.is_empty() {
        writer.element(group, &[], |element| {
            write_concepts(element, name, concepts);
        });
    }
}

pub(crate) fn write_values(writer: &mut XmlWriter, group: &str, name: &str, values: &[Amount]) {
    if !values.is_empty() {
        writer.element(group, &[], |element| {
            for value in values {
                element.leaf(name, &[], &amount(*value));
            }
        });
    }
}

pub(crate) fn write_amounts(writer: &mut XmlWriter, amounts: &[(&str, Option<Amount>)]) {
    for (name, value) in amounts {
        if let Some(value) = value {
            writer.leaf(name, &[], &amount(*value));
        }
    }
}

pub(crate) fn subtotal<T: Valued>(items: &[T]) -> Amount {
    items.iter().flat_map(Valued::amounts).sum()
}
