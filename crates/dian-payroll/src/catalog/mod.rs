use std::sync::LazyLock;

use dian::catalog::{Catalog, Code, Row};
use dian::fields::Identifier;
use serde::de::Error;
use serde::{Deserialize, Deserializer};

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rate {
    pub id: u32,
    pub name: &'static str,
    pub code: &'static str,
    pub percentage: &'static str,
}

impl Row for Rate {
    fn id(&self) -> u32 {
        self.id
    }

    fn parse(fields: &[&'static str]) -> Option<Self> {
        match fields {
            [id, name, code, percentage] => Some(Self {
                id: id.parse().ok()?,
                name,
                code,
                percentage,
            }),
            _ => None,
        }
    }
}

fn unknown<E: Error>(catalog: &str, id: u32) -> E {
    E::custom(format!("'{id}' is not an id of {catalog}"))
}

pub(crate) fn listed<'de, D: Deserializer<'de>, T>(
    deserializer: D,
    catalog: &str,
    lookup: impl FnOnce(u32) -> Option<T>,
) -> Result<T, D::Error> {
    let Identifier(id) = Identifier::deserialize(deserializer)?;
    lookup(id).ok_or_else(|| unknown(catalog, id))
}

macro_rules! catalogs {
    ($($name:ident / $entry:ident: $row:ty = $file:literal;)+) => {
        $(
            #[must_use]
            pub fn $name() -> &'static Catalog<$row> {
                static CATALOG: LazyLock<Catalog<$row>> = LazyLock::new(|| Catalog::load(include_str!(concat!("data/", $file))));
                &CATALOG
            }

            pub(crate) fn $entry<'de, D: Deserializer<'de>>(deserializer: D) -> Result<&'static $row, D::Error> {
                listed(deserializer, stringify!($name), |id| $name().get(id))
            }
        )+
    };
}

catalogs! {
    payroll_periods / payroll_period: Code = "payroll_periods.tsv";
    payroll_type_document_identifications / payroll_type_document_identification: Code = "payroll_type_document_identifications.tsv";
    sub_type_workers / sub_type_worker: Code = "sub_type_workers.tsv";
    type_contracts / type_contract: Code = "type_contracts.tsv";
    type_disabilities / type_disability: Code = "type_disabilities.tsv";
    type_law_deductions / type_law_deduction: Rate = "type_law_deductions.tsv";
    type_overtime_surcharges / type_overtime_surcharge: Rate = "type_overtime_surcharges.tsv";
    type_workers / type_worker: Code = "type_workers.tsv";
}

pub(crate) fn optional_type_law_deduction<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<&'static Rate>, D::Error> {
    Option::<Identifier>::deserialize(deserializer)?
        .map(|Identifier(id)| {
            type_law_deductions()
                .get(id)
                .ok_or_else(|| unknown("type_law_deductions", id))
        })
        .transpose()
}
