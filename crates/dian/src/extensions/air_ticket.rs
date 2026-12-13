use serde::Deserialize;

use super::{text, write_extension};
use crate::fields::Text;
use crate::health::write_information;
use crate::ubl::{XmlWriter, single_line};

const GROUP_SCHEME: &str = "Tiquete o billete de transporte aéreo de pasajeros";

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Interoperability {
    #[serde(default)]
    pub collections: Vec<InformationCollection>,
    #[serde(default)]
    pub travelers: Vec<InformationCollection>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct InformationCollection {
    pub scheme_name: Option<Text>,
    #[serde(default)]
    pub information: Vec<NamedValue>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct NamedValue {
    pub name: Option<Text>,
    pub value: Option<Text>,
}

pub(super) fn write_interoperability(writer: &mut XmlWriter, interoperability: &Interoperability) {
    write_extension(writer, |content| {
        content.element("Interoperabilidad", &[], |root| {
            root.element("Group", &[("SchemeName", GROUP_SCHEME)], |group| {
                write_collections(
                    group,
                    ("Collection", "SchemeName"),
                    &interoperability.collections,
                );
                write_collections(
                    group,
                    ("Collectiontraveler", "schemeName"),
                    &interoperability.travelers,
                );
            });
        });
    });
}

fn write_collections(
    writer: &mut XmlWriter,
    (element, scheme_attribute): (&str, &str),
    collections: &[InformationCollection],
) {
    for collection in collections {
        let scheme = single_line(text(collection.scheme_name.as_ref())).into_owned();
        writer.element(element, &[(scheme_attribute, &scheme)], |entries| {
            for entry in &collection.information {
                write_information(
                    entries,
                    &single_line(text(entry.name.as_ref())),
                    &[],
                    text(entry.value.as_ref()),
                );
            }
        });
    }
}
