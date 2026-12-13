use super::{Location, Party, location};
use crate::ubl::{XmlWriter, single_line};

pub const DIAN_AGENCY: [(&str, &str); 2] = [
    ("schemeAgencyID", "195"),
    (
        "schemeAgencyName",
        "CO, DIAN (Dirección de Impuestos y Aduanas Nacionales)",
    ),
];
pub(crate) const DIAN_NIT: &str = "800197268";
pub(crate) const DIAN_IDENTIFICATION: [(&str, &str); 4] = [
    DIAN_AGENCY[0],
    DIAN_AGENCY[1],
    ("schemeID", "4"),
    ("schemeName", NIT_SCHEME),
];

const DIAN_REGISTRATION_NAME: &str =
    "Unidad Administrativa Especial Dirección de Impuestos y Aduanas Nacionales";
const NIT_SCHEME: &str = "31";
const NOT_APPLICABLE_TAX: (&str, &str) = ("ZZ", "No aplica");
const NATURAL_PERSON_CODE: &str = "2";
const FOREIGN_CITY_CODE: &str = "00001";
const FOREIGN_STATE_CODE: &str = "01";
const RESIDENTIAL_USE: &str = "01";
const POINT_OF_SALE_BUYER: BuyerDetail = BuyerDetail {
    fiscal: false,
    contact: true,
};

pub mod document_types {
    pub const SUPPORT_DOCUMENT: u32 = 11;
    pub const SUPPORT_DOCUMENT_ADJUSTMENT: u32 = 13;
    pub const POINT_OF_SALE: u32 = 15;
    pub const CINEMA_TICKET: u32 = 16;
    pub const LAND_PASSENGER_TICKET: u32 = 19;
    pub const PUBLIC_SERVICES: u32 = 24;
    pub const EQUIVALENT_DEBIT_NOTE: u32 = 25;
    pub const EQUIVALENT_CREDIT_NOTE: u32 = 26;
}

use document_types::{
    CINEMA_TICKET, EQUIVALENT_CREDIT_NOTE, LAND_PASSENGER_TICKET, POINT_OF_SALE, PUBLIC_SERVICES,
    SUPPORT_DOCUMENT, SUPPORT_DOCUMENT_ADJUSTMENT,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Establishment {
    pub name: Option<String>,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub municipality_id: Option<u32>,
    pub postal_zone_code: Option<String>,
}

#[derive(Debug, Clone, Copy)]
enum PartyRole<'a> {
    Supplier(&'a Establishment),
    Customer,
    Seller,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuyerDetail {
    pub fiscal: bool,
    pub contact: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Counterparty {
    Customer,
    Seller,
    PointOfSaleBuyer,
    EquivalentBuyer(BuyerDetail),
    TaxAuthority,
}

#[derive(Debug, Clone, Copy)]
pub struct DocumentParties<'a> {
    pub company: &'a Party,
    pub establishment: &'a Establishment,
    pub counterparty: &'a Party,
    pub role: Counterparty,
    pub document_type: u32,
    pub prefix: &'a str,
    pub economic_activity: Option<&'a str>,
    pub stratum: Option<&'a str>,
    pub use_type: Option<&'a str>,
    pub customer_account: Option<&'a str>,
}

#[derive(Debug, Clone, Copy)]
struct AccountingParty<'a> {
    node: &'a str,
    party: &'a Party,
    role: PartyRole<'a>,
    document_type: u32,
    prefix: &'a str,
    economic_activity: Option<&'a str>,
    stratum: Option<&'a str>,
    use_type: Option<&'a str>,
    customer_account: Option<&'a str>,
}

impl AccountingParty<'_> {
    fn establishment(&self) -> Option<&Establishment> {
        match self.role {
            PartyRole::Supplier(establishment) => Some(establishment),
            PartyRole::Customer | PartyRole::Seller => None,
        }
    }

    fn has_address(&self) -> bool {
        self.establishment().is_some()
            || self
                .party
                .address
                .as_deref()
                .is_some_and(|address| !address.is_empty())
    }

    fn subscriber(&self) -> bool {
        self.establishment().is_none() && self.document_type == PUBLIC_SERVICES
    }
}

pub fn write_document_parties(writer: &mut XmlWriter, parties: &DocumentParties) {
    let accounting = |node, party, role| AccountingParty {
        node,
        party,
        role,
        document_type: parties.document_type,
        prefix: parties.prefix,
        economic_activity: parties.economic_activity,
        stratum: parties.stratum,
        use_type: parties.use_type,
        customer_account: parties.customer_account,
    };
    let supplier = PartyRole::Supplier(parties.establishment);
    match parties.role {
        Counterparty::Seller => {
            write_accounting_party(
                writer,
                &accounting(
                    "AccountingSupplierParty",
                    parties.counterparty,
                    PartyRole::Seller,
                ),
            );
            write_accounting_party(
                writer,
                &accounting("AccountingCustomerParty", parties.company, supplier),
            );
        }
        buyer => {
            write_accounting_party(
                writer,
                &accounting("AccountingSupplierParty", parties.company, supplier),
            );
            write_buyer(
                writer,
                &accounting(
                    "AccountingCustomerParty",
                    parties.counterparty,
                    PartyRole::Customer,
                ),
                buyer,
            );
        }
    }
}

fn write_buyer(writer: &mut XmlWriter, customer: &AccountingParty, role: Counterparty) {
    match role {
        Counterparty::PointOfSaleBuyer => {
            write_equivalent_buyer(writer, customer, POINT_OF_SALE_BUYER);
        }
        Counterparty::EquivalentBuyer(detail) => write_equivalent_buyer(writer, customer, detail),
        Counterparty::TaxAuthority => write_tax_authority(writer),
        Counterparty::Customer | Counterparty::Seller => write_accounting_party(writer, customer),
    }
}

fn write_equivalent_buyer(
    writer: &mut XmlWriter,
    accounting: &AccountingParty,
    detail: BuyerDetail,
) {
    let buyer = EquivalentBuyer::new(accounting, detail);
    writer.element("cac:AccountingCustomerParty", &[], |node| {
        node.leaf(
            "cbc:AdditionalAccountID",
            &[],
            &single_line(buyer.party().organization.code),
        );
        node.element("cac:Party", &[], |body| buyer.write_party(body));
    });
}

struct EquivalentBuyer<'a> {
    accounting: &'a AccountingParty<'a>,
    detail: BuyerDetail,
    dv: String,
    number: String,
    name: String,
}

impl<'a> EquivalentBuyer<'a> {
    fn new(accounting: &'a AccountingParty<'a>, detail: BuyerDetail) -> Self {
        let party = accounting.party;
        Self {
            accounting,
            detail,
            dv: party
                .dv
                .as_deref()
                .map(single_line)
                .unwrap_or_default()
                .into_owned(),
            number: single_line(&party.identification_number).into_owned(),
            name: single_line(&party.name).into_owned(),
        }
    }

    fn party(&self) -> &Party {
        self.accounting.party
    }

    fn tax(&self) -> (&str, &str) {
        if self.detail.fiscal && !self.party().final_consumer() {
            (self.party().tax.code, self.party().tax.name)
        } else {
            NOT_APPLICABLE_TAX
        }
    }

    fn write_party(&self, body: &mut XmlWriter) {
        body.element("cac:PartyIdentification", &[], |identification| {
            self.write_identification(identification);
        });
        body.element("cac:PartyName", &[], |element| {
            element.leaf("cbc:Name", &[], &self.name);
        });
        if self.detail.fiscal && self.accounting.has_address() {
            write_physical_location(body, self.accounting);
        }
        body.element("cac:PartyTaxScheme", &[], |scheme| {
            self.write_tax_scheme(scheme);
        });
        if self.detail.contact {
            body.element("cac:Contact", &[], |contact| self.write_contact(contact));
        }
    }

    fn write_identification(&self, writer: &mut XmlWriter) {
        let code = self.party().identification.code;
        let mut attributes = vec![("schemeName", code)];
        if code == NIT_SCHEME {
            attributes.push(("schemeID", &self.dv));
        }
        writer.leaf("cbc:ID", &attributes, &self.number);
    }

    fn write_tax_scheme(&self, writer: &mut XmlWriter) {
        writer.leaf("cbc:RegistrationName", &[], &self.name);
        writer.leaf(
            "cbc:CompanyID",
            &scheme(&self.dv, self.party().identification.code),
            &self.number,
        );
        if self.detail.fiscal {
            writer.leaf(
                "cbc:TaxLevelCode",
                &[],
                &single_line(&self.party().liability_code),
            );
        }
        write_tax(writer, self.tax());
    }

    fn write_contact(&self, writer: &mut XmlWriter) {
        if let Some(phone) = self.party().phone.as_deref() {
            writer.leaf("cbc:Telephone", &[], &single_line(phone));
        }
        if let Some(email) = self.party().email.as_deref() {
            writer.leaf("cbc:ElectronicMail", &[], &single_line(email));
        }
    }
}

fn write_tax_authority(writer: &mut XmlWriter) {
    writer.element("cac:AccountingCustomerParty", &[], |node| {
        node.element("cac:Party", &[], |body| {
            body.element("cac:PartyTaxScheme", &[], |scheme| {
                scheme.leaf("cbc:RegistrationName", &[], DIAN_REGISTRATION_NAME);
                scheme.leaf("cbc:CompanyID", &DIAN_IDENTIFICATION, DIAN_NIT);
                write_tax(scheme, NOT_APPLICABLE_TAX);
            });
        });
    });
}

fn write_tax(writer: &mut XmlWriter, (code, name): (&str, &str)) {
    writer.element("cac:TaxScheme", &[], |tax| {
        tax.leaf("cbc:ID", &[], &single_line(code));
        tax.leaf("cbc:Name", &[], &single_line(name));
    });
}

fn write_accounting_party(writer: &mut XmlWriter, accounting: &AccountingParty) {
    let party = accounting.party;
    writer.element(&format!("cac:{}", accounting.node), &[], |node| {
        if let Some(account) = accounting
            .customer_account
            .filter(|_| accounting.subscriber())
        {
            node.leaf("cbc:CustomerAssignedAccountID", &[], &single_line(account));
        }
        node.leaf(
            "cbc:AdditionalAccountID",
            &[],
            &single_line(party.organization.code),
        );
        node.element("cac:Party", &[], |body| write_party(body, accounting));
    });
}

fn write_party(writer: &mut XmlWriter, accounting: &AccountingParty) {
    let party = accounting.party;
    let dv = party.dv.as_deref().map(single_line).unwrap_or_default();
    if let Some(activity) = accounting.economic_activity {
        writer.leaf(
            "cbc:IndustryClassificationCode",
            &[],
            &single_line(activity),
        );
    }
    if party.organization.code == NATURAL_PERSON_CODE {
        writer.element("cac:PartyIdentification", &[], |identification| {
            let attributes = scheme(&dv, party.identification.code);
            identification.leaf(
                "cbc:ID",
                &attributes,
                &single_line(&party.identification_number),
            );
        });
    }
    writer.element("cac:PartyName", &[], |name| {
        let establishment_name = accounting
            .establishment()
            .and_then(|establishment| establishment.name.as_deref());
        name.leaf(
            "cbc:Name",
            &[],
            &single_line(establishment_name.unwrap_or(&party.name)),
        );
    });
    if accounting.has_address() {
        write_physical_location(writer, accounting);
    }
    write_tax_scheme(writer, accounting, &dv);
    write_legal_entity(writer, accounting, &dv);
    if !party.final_consumer() {
        write_contact(writer, accounting);
    }
}

fn scheme<'a>(dv: &'a str, name: &'a str) -> [(&'a str, &'a str); 4] {
    [
        DIAN_AGENCY[0],
        DIAN_AGENCY[1],
        ("schemeID", dv),
        ("schemeName", name),
    ]
}

fn write_physical_location(writer: &mut XmlWriter, accounting: &AccountingParty) {
    writer.element("cac:PhysicalLocation", &[], |physical| {
        if accounting.subscriber() {
            physical.leaf(
                "cbc:LocationTypeCode",
                &[("listID", accounting.use_type.unwrap_or(RESIDENTIAL_USE))],
                &single_line(accounting.stratum.unwrap_or_default()),
            );
        }
        physical.element("cac:Address", &[], |address| {
            match accounting.establishment() {
                Some(establishment) => write_supplier_address(address, accounting, establishment),
                None => write_city(
                    address,
                    accounting.party,
                    matches!(accounting.role, PartyRole::Seller),
                ),
            }
            let line = match accounting.establishment() {
                Some(establishment) => establishment
                    .address
                    .as_deref()
                    .or(accounting.party.address.as_deref()),
                None => accounting.party.address.as_deref(),
            };
            write_line_and_country(address, accounting.party, line.unwrap_or_default());
        });
    });
}

fn write_supplier_address(
    writer: &mut XmlWriter,
    accounting: &AccountingParty,
    establishment: &Establishment,
) {
    let place = establishment
        .municipality_id
        .map_or(accounting.party.location, |id| location(Some(id)));
    let postal_zone = (accounting.document_type == POINT_OF_SALE).then(|| {
        establishment
            .postal_zone_code
            .as_deref()
            .unwrap_or_default()
    });
    write_municipality(writer, place, postal_zone);
}

fn write_municipality(writer: &mut XmlWriter, place: Location, postal_zone: Option<&str>) {
    writer.leaf("cbc:ID", &[], &single_line(place.municipality.code));
    writer.leaf(
        "cbc:CityName",
        &[],
        &single_line(place.municipality.name.trim()),
    );
    if let Some(postal_zone) = postal_zone {
        writer.leaf("cbc:PostalZone", &[], &single_line(postal_zone));
    }
    write_subentity(writer, place);
}

fn write_subentity(writer: &mut XmlWriter, place: Location) {
    writer.leaf(
        "cbc:CountrySubentity",
        &[],
        &single_line(place.department.name.trim()),
    );
    writer.leaf(
        "cbc:CountrySubentityCode",
        &[],
        &single_line(place.department.code),
    );
}

fn write_city(writer: &mut XmlWriter, party: &Party, with_postal_zone: bool) {
    let postal_zone = party
        .postal_zone_code
        .as_deref()
        .filter(|_| with_postal_zone);
    if party.is_colombian() {
        write_municipality(writer, party.location, postal_zone);
    } else {
        writer.leaf("cbc:ID", &[], FOREIGN_CITY_CODE);
        writer.leaf(
            "cbc:CityName",
            &[],
            &single_line(
                party
                    .foreign_municipality_name
                    .as_deref()
                    .unwrap_or_default()
                    .trim(),
            ),
        );
        if let Some(postal_zone) = postal_zone {
            writer.leaf("cbc:PostalZone", &[], &single_line(postal_zone));
        }
        writer.leaf(
            "cbc:CountrySubentity",
            &[],
            &single_line(
                party
                    .foreign_state_name
                    .as_deref()
                    .unwrap_or_default()
                    .trim(),
            ),
        );
        writer.leaf("cbc:CountrySubentityCode", &[], FOREIGN_STATE_CODE);
    }
}

fn write_line_and_country(writer: &mut XmlWriter, party: &Party, line: &str) {
    writer.element("cac:AddressLine", &[], |address_line| {
        address_line.leaf("cbc:Line", &[], &single_line(line));
    });
    writer.element("cac:Country", &[], |country| {
        country.leaf(
            "cbc:IdentificationCode",
            &[],
            &single_line(party.country.code),
        );
        country.leaf(
            "cbc:Name",
            &[("languageID", &single_line(party.language.code))],
            &single_line(party.country.name),
        );
    });
}

fn write_tax_scheme(writer: &mut XmlWriter, accounting: &AccountingParty, dv: &str) {
    let party = accounting.party;
    writer.element("cac:PartyTaxScheme", &[], |tax_scheme| {
        tax_scheme.leaf("cbc:RegistrationName", &[], &single_line(&party.name));
        let nit_documents = [
            SUPPORT_DOCUMENT,
            SUPPORT_DOCUMENT_ADJUSTMENT,
            EQUIVALENT_CREDIT_NOTE,
            CINEMA_TICKET,
        ];
        let scheme_name = if nit_documents.contains(&accounting.document_type) {
            NIT_SCHEME
        } else {
            party.identification.code
        };
        tax_scheme.leaf(
            "cbc:CompanyID",
            &scheme(dv, scheme_name),
            &single_line(&party.identification_number),
        );
        tax_scheme.leaf(
            "cbc:TaxLevelCode",
            &[("listName", &single_line(party.regime.code))],
            &single_line(&party.liability_code),
        );
        if accounting.has_address() {
            tax_scheme.element("cac:RegistrationAddress", &[], |address| {
                if accounting.establishment().is_some() {
                    write_municipality(address, party.location, None);
                } else {
                    write_city(address, party, false);
                }
                write_line_and_country(
                    address,
                    party,
                    party.address.as_deref().unwrap_or_default(),
                );
            });
        }
        write_tax(tax_scheme, (party.tax.code, party.tax.name));
    });
}

fn write_legal_entity(writer: &mut XmlWriter, accounting: &AccountingParty, dv: &str) {
    let party = accounting.party;
    writer.element("cac:PartyLegalEntity", &[], |legal_entity| {
        legal_entity.leaf("cbc:RegistrationName", &[], &single_line(&party.name));
        let nit_documents = [
            POINT_OF_SALE,
            EQUIVALENT_CREDIT_NOTE,
            LAND_PASSENGER_TICKET,
            PUBLIC_SERVICES,
            CINEMA_TICKET,
        ];
        let scheme_name = if nit_documents.contains(&accounting.document_type) {
            NIT_SCHEME
        } else {
            party.identification.code
        };
        legal_entity.leaf(
            "cbc:CompanyID",
            &scheme(dv, scheme_name),
            &single_line(&party.identification_number),
        );
        legal_entity.element("cac:CorporateRegistrationScheme", &[], |registration| {
            let support =
                [SUPPORT_DOCUMENT, SUPPORT_DOCUMENT_ADJUSTMENT].contains(&accounting.document_type);
            if accounting.establishment().is_some() || support {
                registration.leaf("cbc:ID", &[], &single_line(accounting.prefix));
            }
            registration.leaf(
                "cbc:Name",
                &[],
                &single_line(party.merchant_registration.as_deref().unwrap_or_default()),
            );
        });
    });
}

fn write_contact(writer: &mut XmlWriter, accounting: &AccountingParty) {
    let party = accounting.party;
    let present = |value: Option<&str>| value.filter(|text| !text.is_empty()).map(str::to_owned);
    let (phone, email) = match accounting.establishment() {
        Some(establishment) => (
            Some(
                establishment
                    .phone
                    .clone()
                    .or_else(|| party.phone.clone())
                    .unwrap_or_default(),
            ),
            Some(
                establishment
                    .email
                    .clone()
                    .or_else(|| party.email.clone())
                    .unwrap_or_default(),
            ),
        ),
        None if matches!(accounting.role, PartyRole::Seller) => (None, None),
        None => (
            present(party.phone.as_deref()),
            present(party.email.as_deref()),
        ),
    };
    if phone.is_none() && email.is_none() {
        return;
    }
    writer.element("cac:Contact", &[], |contact| {
        if let Some(phone) = phone {
            contact.leaf("cbc:Telephone", &[], &single_line(&phone));
        }
        if let Some(email) = email {
            contact.leaf("cbc:ElectronicMail", &[], &single_line(&email));
        }
    });
}
