use std::borrow::Cow;

use dian::catalog::Code;
use dian::parties::{Company, Party};
use dian::ubl::{XmlWriter, single_line};

use crate::document::{Field, write_fields};

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy)]
pub struct Issuer<'a> {
    pub company: &'a Company,
    pub software_id: &'a str,
    pub software_pin: &'a str,
    pub environment: &'a Code,
    pub currency: &'a Code,
    pub catalog_url: &'a str,
}

pub(crate) fn write_generation_place(writer: &mut XmlWriter, party: &Party) {
    let mut fields = location(party);
    fields.push(("Idioma", Some(party.language.code.into())));
    write_fields(writer, "LugarGeneracionXML", &fields);
}

pub(crate) fn write_provider(
    writer: &mut XmlWriter,
    party: &Party,
    software_id: &str,
    security_code: &str,
) {
    let mut fields = identity(party);
    fields.extend([
        ("SoftwareID", Some(single_line(software_id))),
        ("SoftwareSC", Some(security_code.into())),
    ]);
    write_fields(writer, "ProveedorXML", &fields);
}

pub(crate) fn write_employer(writer: &mut XmlWriter, party: &Party) {
    let mut fields = identity(party);
    fields.extend(location(party));
    fields.push((
        "Direccion",
        Some(single_line(party.address.as_deref().unwrap_or_default())),
    ));
    write_fields(writer, "Empleador", &fields);
}

fn location(party: &Party) -> Vec<Field<'static>> {
    vec![
        ("Pais", Some(party.country.code.into())),
        (
            "DepartamentoEstado",
            Some(party.location.department.code.into()),
        ),
        (
            "MunicipioCiudad",
            Some(party.location.municipality.code.into()),
        ),
    ]
}

fn identity(party: &Party) -> Vec<Field<'_>> {
    let mut fields = vec![("RazonSocial", Some(single_line(&party.name)))];
    fields.extend(names(&party.name));
    fields.extend([
        ("NIT", Some(single_line(&party.identification_number))),
        (
            "DV",
            Some(single_line(party.dv.as_deref().unwrap_or_default())),
        ),
    ]);
    fields
}

fn names(name: &str) -> Vec<Field<'static>> {
    let joined = single_line(name)
        .to_ascii_uppercase()
        .replace(" DE LA ", " DE_LA_")
        .replace(" DE ", " DE_");
    let words: Vec<&str> = joined.split(' ').collect();
    let word = |index: usize| Some(Cow::Owned(words[index].to_owned()));
    match words.len() {
        1 => Vec::new(),
        2 => vec![("PrimerApellido", word(1)), ("PrimerNombre", word(0))],
        3 => vec![
            ("PrimerApellido", word(1)),
            ("SegundoApellido", word(2)),
            ("PrimerNombre", word(0)),
        ],
        _ => vec![
            ("PrimerApellido", word(2)),
            ("SegundoApellido", word(3)),
            ("PrimerNombre", word(0)),
            ("OtrosNombres", word(1)),
        ],
    }
}
