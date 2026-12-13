use std::sync::LazyLock;

#[cfg(test)]
mod tests;

pub trait Row: Sized {
    fn id(&self) -> u32;
    fn parse(fields: &[&'static str]) -> Option<Self>;
}

#[derive(Debug)]
pub struct Catalog<T> {
    rows: Vec<T>,
}

impl<T: Row> Catalog<T> {
    #[must_use]
    pub fn load(source: &'static str) -> Self {
        let mut rows: Vec<T> = source
            .lines()
            .skip(1)
            .filter_map(|line| T::parse(&line.split('\t').collect::<Vec<_>>()))
            .collect();
        rows.sort_by_key(Row::id);
        Self { rows }
    }

    #[must_use]
    pub fn get(&self, id: u32) -> Option<&T> {
        self.rows
            .binary_search_by_key(&id, Row::id)
            .ok()
            .map(|index| &self.rows[index])
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.rows.iter()
    }
}

fn identifier(field: &str) -> Option<u32> {
    field.parse().ok()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Code {
    pub id: u32,
    pub name: &'static str,
    pub code: &'static str,
}

impl Row for Code {
    fn id(&self) -> u32 {
        self.id
    }

    fn parse(fields: &[&'static str]) -> Option<Self> {
        match fields {
            [id, name, code] => Some(Self {
                id: identifier(id)?,
                name,
                code,
            }),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Department {
    pub id: u32,
    pub country_id: u32,
    pub name: &'static str,
    pub code: &'static str,
}

impl Row for Department {
    fn id(&self) -> u32 {
        self.id
    }

    fn parse(fields: &[&'static str]) -> Option<Self> {
        match fields {
            [id, country_id, name, code] => Some(Self {
                id: identifier(id)?,
                country_id: identifier(country_id)?,
                name,
                code,
            }),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventOperation {
    pub id: u32,
    pub event_id: u32,
    pub name: &'static str,
    pub code: &'static str,
}

impl Row for EventOperation {
    fn id(&self) -> u32 {
        self.id
    }

    fn parse(fields: &[&'static str]) -> Option<Self> {
        match fields {
            [id, event_id, name, code] => Some(Self {
                id: identifier(id)?,
                event_id: identifier(event_id)?,
                name,
                code,
            }),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Municipality {
    pub id: u32,
    pub department_id: u32,
    pub name: &'static str,
    pub code: &'static str,
    pub facturador_code: &'static str,
}

impl Row for Municipality {
    fn id(&self) -> u32 {
        self.id
    }

    fn parse(fields: &[&'static str]) -> Option<Self> {
        match fields {
            [id, department_id, name, code, facturador_code] => Some(Self {
                id: identifier(id)?,
                department_id: identifier(department_id)?,
                name,
                code,
                facturador_code,
            }),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tax {
    pub id: u32,
    pub name: &'static str,
    pub description: &'static str,
    pub code: &'static str,
}

impl Row for Tax {
    fn id(&self) -> u32 {
        self.id
    }

    fn parse(fields: &[&'static str]) -> Option<Self> {
        match fields {
            [id, name, description, code] => Some(Self {
                id: identifier(id)?,
                name,
                description,
                code,
            }),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdentificationType {
    pub id: u32,
    pub name: &'static str,
    pub code: &'static str,
    pub rips_code: &'static str,
}

impl Row for IdentificationType {
    fn id(&self) -> u32 {
        self.id
    }

    fn parse(fields: &[&'static str]) -> Option<Self> {
        match fields {
            [id, name, code, rips_code] => Some(Self {
                id: identifier(id)?,
                name,
                code,
                rips_code,
            }),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentType {
    pub id: u32,
    pub name: &'static str,
    pub code: &'static str,
    pub algorithm: &'static str,
    pub prefix: &'static str,
}

impl Row for DocumentType {
    fn id(&self) -> u32 {
        self.id
    }

    fn parse(fields: &[&'static str]) -> Option<Self> {
        match fields {
            [id, name, code, algorithm, prefix] => Some(Self {
                id: identifier(id)?,
                name,
                code,
                algorithm,
                prefix,
            }),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemIdentificationType {
    pub id: u32,
    pub name: &'static str,
    pub code: &'static str,
    pub agency_code: &'static str,
}

impl Row for ItemIdentificationType {
    fn id(&self) -> u32 {
        self.id
    }

    fn parse(fields: &[&'static str]) -> Option<Self> {
        match fields {
            [id, name, code, agency_code] => Some(Self {
                id: identifier(id)?,
                name,
                code,
                agency_code,
            }),
            _ => None,
        }
    }
}

macro_rules! catalogs {
    ($($name:ident: $row:ty = $file:literal;)+) => {
        $(
            #[must_use]
            pub fn $name() -> &'static Catalog<$row> {
                static CATALOG: LazyLock<Catalog<$row>> =
                    LazyLock::new(|| Catalog::load(include_str!(concat!("data/", $file))));
                &CATALOG
            }
        )+
    };
}

catalogs! {
    countries: Code = "countries.tsv";
    credit_note_discrepancy_responses: Code = "credit_note_discrepancy_responses.tsv";
    credit_note_discrepancy_responses_sd: Code = "credit_note_discrepancy_responses_sd.tsv";
    debit_note_discrepancy_responses: Code = "debit_note_discrepancy_responses.tsv";
    departments: Department = "departments.tsv";
    discounts: Code = "discounts.tsv";
    equivalent_credit_note_discrepancy_responses: Code = "equivalent_credit_note_discrepancy_responses.tsv";
    event_operations: EventOperation = "event_operations.tsv";
    events: Code = "events.tsv";
    health_contracting_payment_methods: Code = "health_contracting_payment_methods.tsv";
    health_coverages: Code = "health_coverages.tsv";
    health_invoice_without_contracts: Code = "health_invoice_without_contracts.tsv";
    health_type_document_identifications: Code = "health_type_document_identifications.tsv";
    health_type_operations: Code = "health_type_operations.tsv";
    incoterms: Code = "incoterms.tsv";
    languages: Code = "languages.tsv";
    mandatary_types: Code = "mandatary_types.tsv";
    mandator_types: Code = "mandator_types.tsv";
    municipalities: Municipality = "municipalities.tsv";
    payment_forms: Code = "payment_forms.tsv";
    payment_methods: Code = "payment_methods.tsv";
    prepaid_payment_types: Code = "prepaid_payment_types.tsv";
    reference_prices: Code = "reference_prices.tsv";
    taxes: Tax = "taxes.tsv";
    type_currencies: Code = "type_currencies.tsv";
    type_discounts: Code = "type_discounts.tsv";
    type_document_identifications: IdentificationType = "type_document_identifications.tsv";
    type_documents: DocumentType = "type_documents.tsv";
    type_environments: Code = "type_environments.tsv";
    type_generation_transmitions: Code = "type_generation_transmitions.tsv";
    type_item_identifications: ItemIdentificationType = "type_item_identifications.tsv";
    type_liabilities: Code = "type_liabilities.tsv";
    type_operations: Code = "type_operations.tsv";
    type_organizations: Code = "type_organizations.tsv";
    type_regimes: Code = "type_regimes.tsv";
    type_rejections: Code = "type_rejections.tsv";
    type_spds: Code = "type_spds.tsv";
    type_uses: Code = "type_uses.tsv";
    unit_measures: Code = "unit_measures.tsv";
}
