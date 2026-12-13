use dian::header::Moment;
use dian::parties::Company;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(remote = "Company")]
pub(crate) struct CompanyFields {
    name: String,
    email: String,
    identification_number: String,
    dv: Option<String>,
    type_document_identification_id: u32,
    type_organization_id: u32,
    type_regime_id: u32,
    type_liability_id: u32,
    #[serde(default)]
    type_liability_ids: Vec<u32>,
    municipality_id: u32,
    country_id: u32,
    language_id: u32,
    tax_id: u32,
    merchant_registration: String,
    address: String,
    phone: String,
}

#[cfg(feature = "engine")]
#[derive(Deserialize)]
#[serde(remote = "dian::extensions::Resolution")]
pub(crate) struct ResolutionFields {
    type_document_id: u32,
    prefix: Option<String>,
    resolution: Option<String>,
    technical_key: Option<String>,
    from: u64,
    to: u64,
    date_from: Option<String>,
    date_to: Option<String>,
}

#[cfg(feature = "engine")]
#[derive(Deserialize)]
pub(crate) struct IssuerFields {
    #[serde(with = "CompanyFields")]
    company: Company,
    software_id: String,
    type_environment_id: u32,
    type_currency_id: u32,
    catalog_url: String,
}

#[cfg(feature = "engine")]
impl IssuerFields {
    pub(crate) fn issuer(&self) -> Result<dian::header::Issuer<'_>, crate::Failure> {
        Ok(dian::header::Issuer {
            company: &self.company,
            software_id: &self.software_id,
            environment: dian::catalog::type_environments()
                .get(self.type_environment_id)
                .ok_or_else(|| {
                    format!("unknown type_environment_id {}", self.type_environment_id)
                })?,
            currency: dian::catalog::type_currencies()
                .get(self.type_currency_id)
                .ok_or_else(|| format!("unknown type_currency_id {}", self.type_currency_id))?,
            catalog_url: &self.catalog_url,
        })
    }
}

#[derive(Deserialize)]
pub(crate) struct Today {
    date: String,
    time: String,
}

impl Today {
    pub(crate) fn moment(&self) -> Moment<'_> {
        Moment {
            date: &self.date,
            time: &self.time,
        }
    }
}
