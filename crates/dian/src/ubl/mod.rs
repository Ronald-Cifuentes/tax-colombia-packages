use std::borrow::Cow;

mod amount;
mod writer;

#[cfg(test)]
mod tests;

pub use amount::{Amount, AmountError};
pub use writer::{Attribute, XmlWriter};

pub const AGGREGATE_COMPONENTS: &str =
    "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2";
pub const BASIC_COMPONENTS: &str =
    "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2";
pub const EXTENSION_COMPONENTS: &str =
    "urn:oasis:names:specification:ubl:schema:xsd:CommonExtensionComponents-2";
pub const XMLDSIG: &str = "http://www.w3.org/2000/09/xmldsig#";
pub const XADES: &str = "http://uri.etsi.org/01903/v1.3.2#";
pub const XADES141: &str = "http://uri.etsi.org/01903/v1.4.1#";
pub const DIAN_STRUCTURES: &str = "urn:dian:gov:co:facturaelectronica:Structures-2-1";
pub const SCHEMA_INSTANCE: &str = "http://www.w3.org/2001/XMLSchema-instance";
pub const CORE_COMPONENT_TYPES: &str =
    "urn:un:unece:uncefact:data:specification:CoreComponentTypeSchemaModule:2";

macro_rules! ubl_root {
    ($document:literal, $separator:literal) => {
        [
            (
                "xmlns",
                concat!(
                    "urn:oasis:names:specification:ubl:schema:xsd:",
                    $document,
                    "-2"
                ),
            ),
            ("xmlns:cac", $crate::ubl::AGGREGATE_COMPONENTS),
            ("xmlns:cbc", $crate::ubl::BASIC_COMPONENTS),
            ("xmlns:ds", $crate::ubl::XMLDSIG),
            ("xmlns:ext", $crate::ubl::EXTENSION_COMPONENTS),
            ("xmlns:sts", $crate::ubl::DIAN_STRUCTURES),
            ("xmlns:xades", $crate::ubl::XADES),
            ("xmlns:xades141", $crate::ubl::XADES141),
            ("xmlns:xsi", $crate::ubl::SCHEMA_INSTANCE),
            (
                "xsi:schemaLocation",
                concat!(
                    "urn:oasis:names:specification:ubl:schema:xsd:",
                    $document,
                    "-2",
                    $separator,
                    "http://docs.oasis-open.org/ubl/os-UBL-2.1/xsd/maindoc/UBL-",
                    $document,
                    "-2.1.xsd"
                ),
            ),
        ]
    };
}

pub(crate) use ubl_root;

const LINE_BREAK_CHARACTERS: [char; 3] = ['\r', '\n', '|'];

#[must_use]
pub fn single_line(value: &str) -> Cow<'_, str> {
    if value.contains(LINE_BREAK_CHARACTERS) {
        Cow::Owned(value.replace(LINE_BREAK_CHARACTERS, ""))
    } else {
        Cow::Borrowed(value)
    }
}
