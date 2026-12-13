use serde::Deserialize;

use crate::catalog::{self, Code, Department, IdentificationType, Municipality, Tax};
use crate::fields::{Identifier, Text};

mod accounting;

#[cfg(test)]
mod tests;

pub use accounting::{
    BuyerDetail, Counterparty, DIAN_AGENCY, DocumentParties, Establishment, document_types,
    write_document_parties,
};
pub(crate) use accounting::{DIAN_IDENTIFICATION, DIAN_NIT};

const COLOMBIA: u32 = 46;
const SPANISH: u32 = 79;
const VALUE_ADDED_TAX: u32 = 1;
const CITIZENSHIP_CARD: u32 = 3;
const NATURAL_PERSON: u32 = 2;
const NOT_VAT_RESPONSIBLE: u32 = 2;
const NOT_APPLICABLE_LIABILITY: u32 = 117;
const CALI: u32 = 1006;

const CHECK_DIGIT_WEIGHTS: [u32; 15] = [3, 7, 13, 17, 19, 23, 29, 37, 41, 43, 47, 53, 59, 67, 71];

#[must_use]
pub fn check_digit(identification_number: &str) -> Option<u32> {
    let digits = identification_number.trim();
    let valid = !digits.is_empty()
        && digits.len() <= CHECK_DIGIT_WEIGHTS.len()
        && digits.bytes().all(|byte| byte.is_ascii_digit());
    if !valid {
        return None;
    }
    let sum: u32 = digits
        .bytes()
        .rev()
        .zip(CHECK_DIGIT_WEIGHTS)
        .map(|(digit, weight)| u32::from(digit - b'0') * weight)
        .sum();
    let remainder = sum % 11;
    Some(if remainder > 1 {
        11 - remainder
    } else {
        remainder
    })
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Customer {
    pub identification_number: Text,
    pub dv: Option<Text>,
    pub name: Text,
    pub phone: Option<Text>,
    pub address: Option<Text>,
    pub email: Option<Text>,
    pub merchant_registration: Option<Text>,
    pub postal_zone_code: Option<Text>,
    pub type_document_identification_id: Option<Identifier>,
    pub type_organization_id: Option<Identifier>,
    pub language_id: Option<Identifier>,
    pub country_id: Option<Identifier>,
    pub municipality_id: Option<Identifier>,
    pub municipality_id_fact: Option<Text>,
    pub country_name: Option<Text>,
    pub municipality_name: Option<Text>,
    pub state_name: Option<Text>,
    pub type_regime_id: Option<Identifier>,
    pub tax_id: Option<Identifier>,
    pub type_liability_id: Option<Identifier>,
    pub type_liability_ids: Option<Vec<Identifier>>,
}

#[derive(Debug, Clone, Default)]
pub struct Company {
    pub name: String,
    pub email: String,
    pub identification_number: String,
    pub dv: Option<String>,
    pub type_document_identification_id: u32,
    pub type_organization_id: u32,
    pub type_regime_id: u32,
    pub type_liability_id: u32,
    pub type_liability_ids: Vec<u32>,
    pub municipality_id: u32,
    pub country_id: u32,
    pub language_id: u32,
    pub tax_id: u32,
    pub merchant_registration: String,
    pub address: String,
    pub phone: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Location {
    pub municipality: &'static Municipality,
    pub department: &'static Department,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Party {
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub identification_number: String,
    pub dv: Option<String>,
    pub merchant_registration: Option<String>,
    pub postal_zone_code: Option<String>,
    pub foreign_municipality_name: Option<String>,
    pub foreign_state_name: Option<String>,
    pub identification: &'static IdentificationType,
    pub organization: &'static Code,
    pub regime: &'static Code,
    pub liability: &'static Code,
    pub liability_code: String,
    pub tax: &'static Tax,
    pub country: &'static Code,
    pub language: &'static Code,
    pub location: Location,
}

impl Party {
    #[must_use]
    pub fn is_colombian(&self) -> bool {
        self.country.id == COLOMBIA
    }

    #[must_use]
    pub fn final_consumer(&self) -> bool {
        self.identification_number == "222222222222"
    }
}

fn found<T: catalog::Row + 'static>(
    catalog: &'static catalog::Catalog<T>,
    id: Option<u32>,
    default: u32,
) -> &'static T {
    id.and_then(|id| catalog.get(id))
        .or_else(|| catalog.get(default))
        .expect("apidian default rows are part of the embedded catalogs")
}

#[must_use]
pub fn identification_type(id: Option<u32>) -> &'static IdentificationType {
    found(
        catalog::type_document_identifications(),
        id,
        CITIZENSHIP_CARD,
    )
}

fn location(municipality_id: Option<u32>) -> Location {
    let municipality = found(catalog::municipalities(), municipality_id, CALI);
    let department = found(
        catalog::departments(),
        Some(municipality.department_id),
        municipality.department_id,
    );
    Location {
        municipality,
        department,
    }
}

fn folded(text: &str) -> String {
    text.trim()
        .to_lowercase()
        .chars()
        .map(|character| match character {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

fn liability_code(primary: Option<u32>, additional: &[u32]) -> String {
    if additional.is_empty() {
        return found(
            catalog::type_liabilities(),
            primary,
            NOT_APPLICABLE_LIABILITY,
        )
        .code
        .to_owned();
    }
    let mut ids: Vec<u32> = primary
        .into_iter()
        .chain(additional.iter().copied())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids.iter()
        .filter_map(|id| catalog::type_liabilities().get(*id))
        .map(|liability| liability.code)
        .collect::<Vec<_>>()
        .join(";")
}

fn owned(value: Option<&Text>) -> Option<String> {
    value.map(|text| text.0.clone())
}

impl Company {
    #[must_use]
    pub fn party(&self) -> Party {
        Party {
            name: self.name.clone(),
            email: Some(self.email.clone()),
            phone: Some(self.phone.clone()),
            address: Some(self.address.clone()),
            identification_number: self.identification_number.clone(),
            dv: self.dv.clone(),
            merchant_registration: Some(self.merchant_registration.clone()),
            postal_zone_code: None,
            foreign_municipality_name: None,
            foreign_state_name: None,
            identification: identification_type(Some(self.type_document_identification_id)),
            organization: found(
                catalog::type_organizations(),
                Some(self.type_organization_id),
                NATURAL_PERSON,
            ),
            regime: found(
                catalog::type_regimes(),
                Some(self.type_regime_id),
                NOT_VAT_RESPONSIBLE,
            ),
            liability: found(
                catalog::type_liabilities(),
                Some(self.type_liability_id),
                NOT_APPLICABLE_LIABILITY,
            ),
            liability_code: liability_code(Some(self.type_liability_id), &self.type_liability_ids),
            tax: found(catalog::taxes(), Some(self.tax_id), VALUE_ADDED_TAX),
            country: found(catalog::countries(), Some(self.country_id), COLOMBIA),
            language: found(catalog::languages(), Some(self.language_id), SPANISH),
            location: location(Some(self.municipality_id)),
        }
    }
}

impl Customer {
    #[must_use]
    pub fn party(&self) -> Party {
        let id = |field: Option<Identifier>| field.map(|identifier| identifier.0);
        let country_id = id(self.country_id).or_else(|| self.country_named());
        let additional: Vec<u32> = self
            .type_liability_ids
            .iter()
            .flatten()
            .map(|identifier| identifier.0)
            .collect();
        Party {
            name: self.name.0.clone(),
            email: owned(self.email.as_ref()),
            phone: owned(self.phone.as_ref()),
            address: owned(self.address.as_ref()),
            identification_number: self.identification_number.0.clone(),
            dv: owned(self.dv.as_ref()),
            merchant_registration: owned(self.merchant_registration.as_ref()),
            postal_zone_code: owned(self.postal_zone_code.as_ref()),
            foreign_municipality_name: owned(self.municipality_name.as_ref()),
            foreign_state_name: owned(self.state_name.as_ref()),
            identification: identification_type(id(self.type_document_identification_id)),
            organization: found(
                catalog::type_organizations(),
                id(self.type_organization_id),
                NATURAL_PERSON,
            ),
            regime: found(
                catalog::type_regimes(),
                id(self.type_regime_id),
                NOT_VAT_RESPONSIBLE,
            ),
            liability: found(
                catalog::type_liabilities(),
                id(self.type_liability_id),
                NOT_APPLICABLE_LIABILITY,
            ),
            liability_code: liability_code(id(self.type_liability_id), &additional),
            tax: found(catalog::taxes(), id(self.tax_id), VALUE_ADDED_TAX),
            country: found(catalog::countries(), country_id, COLOMBIA),
            language: found(catalog::languages(), id(self.language_id), SPANISH),
            location: location(self.municipality(country_id)),
        }
    }

    fn country_named(&self) -> Option<u32> {
        let wanted = folded(&self.country_name.as_ref()?.0);
        catalog::countries()
            .iter()
            .find(|country| folded(country.name).contains(&wanted))
            .map(|country| country.id)
    }

    fn municipality(&self, country_id: Option<u32>) -> Option<u32> {
        let explicit = match &self.municipality_id_fact {
            Some(code) => catalog::municipalities()
                .iter()
                .find(|municipality| municipality.facturador_code == code.0)
                .map(|municipality| municipality.id),
            None => self.municipality_id.map(|identifier| identifier.0),
        };
        explicit.or_else(|| self.municipality_named(country_id))
    }

    fn municipality_named(&self, country_id: Option<u32>) -> Option<u32> {
        let wanted = folded(&self.municipality_name.as_ref()?.0);
        let colombian = country_id == Some(COLOMBIA)
            || self
                .country_name
                .as_ref()
                .is_some_and(|name| folded(&name.0).contains("colombia"));
        if !colombian {
            return None;
        }
        let state = self.state_name.as_ref().map(|name| folded(&name.0));
        catalog::municipalities()
            .iter()
            .filter(|municipality| folded(municipality.name).contains(&wanted))
            .filter(|municipality| {
                state.as_ref().is_none_or(|state| {
                    folded(location(Some(municipality.id)).department.name).contains(state)
                })
            })
            .min_by_key(|municipality| (folded(municipality.name), municipality.id))
            .map(|municipality| municipality.id)
    }
}
