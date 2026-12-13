use serde::Deserialize;

use super::write_optional;
use crate::catalog::{Code, Tax};
use crate::fields::{Identifier, Text};
use crate::parties::{Customer, DIAN_AGENCY, Party, identification_type};
use crate::ubl::{XmlWriter, single_line};

#[derive(Debug, Clone, Default, Deserialize)]
pub struct EventParty {
    #[serde(flatten)]
    pub identity: Customer,
    pub legal_form_code: Option<Text>,
    pub amount: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct EventPerson {
    pub identification_number: Option<Text>,
    pub dv: Option<Text>,
    pub type_document_identification_id: Option<Identifier>,
    pub first_name: Text,
    pub last_name: Text,
    pub job_title: Option<Text>,
    pub nationality: Option<Text>,
    pub organization_department: Option<Text>,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Participant<'a> {
    pub name: &'a str,
    pub identification_number: &'a str,
    pub check_digit: &'a str,
    pub identification: &'a str,
    pub organization: &'a str,
    pub tax_level: Option<(&'a str, &'a str)>,
    pub tax: &'static Tax,
}

impl<'a> From<&'a Party> for Participant<'a> {
    fn from(party: &'a Party) -> Self {
        Self {
            name: &party.name,
            identification_number: &party.identification_number,
            check_digit: party.dv.as_deref().unwrap_or_default(),
            identification: party.identification.code,
            organization: party.organization.code,
            tax_level: None,
            tax: party.tax,
        }
    }
}

pub(super) fn write_party_tax_scheme(writer: &mut XmlWriter, participant: &Participant) {
    writer.element("cac:PartyTaxScheme", &[], |scheme| {
        scheme.leaf("cbc:RegistrationName", &[], &single_line(participant.name));
        write_company_id(scheme, participant);
        if let Some((regime, liability)) = participant.tax_level {
            scheme.leaf("cbc:TaxLevelCode", &[("listName", regime)], liability);
        }
        scheme.element("cac:TaxScheme", &[], |tax| {
            tax.leaf("cbc:ID", &[], &single_line(participant.tax.code));
            tax.leaf("cbc:Name", &[], &single_line(participant.tax.name));
        });
    });
}

pub(super) fn write_event_party_tax_scheme(writer: &mut XmlWriter, party: &EventParty) {
    write_party_tax_scheme(writer, &Participant::from(&party.identity.party()));
}

pub(super) fn write_legal_entity(writer: &mut XmlWriter, party: &EventParty, currency: &str) {
    let identity = party.identity.party();
    let participant = Participant::from(&identity);
    writer.element("cac:PartyLegalEntity", &[], |entity| {
        entity.leaf("cbc:RegistrationName", &[], &single_line(participant.name));
        write_company_id(entity, &participant);
        write_optional(
            entity,
            "cbc:CompanyLegalFormCode",
            party.legal_form_code.as_ref().map(Text::as_str),
        );
        if let Some(amount) = &party.amount {
            entity.leaf(
                "cbc:CorporateStockAmount",
                &[("currencyID", currency)],
                &single_line(amount.as_str()),
            );
        }
    });
}

fn write_company_id(writer: &mut XmlWriter, participant: &Participant) {
    let attributes = [
        DIAN_AGENCY[0],
        DIAN_AGENCY[1],
        ("schemeID", participant.check_digit),
        ("schemeName", participant.identification),
        ("schemeVersionID", participant.organization),
    ];
    writer.leaf(
        "cbc:CompanyID",
        &attributes,
        &single_line(participant.identification_number),
    );
}

pub(super) fn write_person(writer: &mut XmlWriter, person: &EventPerson) {
    writer.element("cac:Person", &[], |node| {
        if let Some(number) = &person.identification_number {
            let identification =
                identification_type(person.type_document_identification_id.map(|id| id.0));
            let attributes = [
                ("schemeID", person.dv.as_ref().map_or("", Text::as_str)),
                ("schemeName", identification.code),
            ];
            node.leaf("cbc:ID", &attributes, &single_line(number.as_str()));
        }
        node.leaf(
            "cbc:FirstName",
            &[],
            &single_line(person.first_name.as_str()),
        );
        node.leaf(
            "cbc:FamilyName",
            &[],
            &single_line(person.last_name.as_str()),
        );
        write_optional(
            node,
            "cbc:JobTitle",
            person.job_title.as_ref().map(Text::as_str),
        );
        write_optional(
            node,
            "cbc:NationalityID",
            person.nationality.as_ref().map(Text::as_str),
        );
        write_optional(
            node,
            "cbc:OrganizationDepartment",
            person.organization_department.as_ref().map(Text::as_str),
        );
    });
}

pub(super) fn write_power_of_attorney(
    writer: &mut XmlWriter,
    principal: &Participant,
    kind: &Code,
    people: &[EventPerson],
) {
    writer.element("cac:PowerOfAttorney", &[], |power| {
        let attributes = [
            ("schemeID", principal.check_digit),
            ("schemeName", principal.identification),
        ];
        power.leaf(
            "cbc:ID",
            &attributes,
            &single_line(principal.identification_number),
        );
        power.leaf("cbc:Description", &[], kind.name);
        power.element("cac:AgentParty", &[], |agent| {
            agent.element("cac:PartyIdentification", &[], |identification| {
                identification.leaf("cbc:ID", &[], kind.code);
            });
            for person in people {
                write_person(agent, person);
            }
        });
    });
}
