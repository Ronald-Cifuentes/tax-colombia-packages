use dian::unique_code::Stamped;
use dian_payroll::adjustment::{AdjustmentRequest, render_adjustment};
use dian_payroll::employer::Issuer;
use dian_payroll::payroll::{PayrollRequest, render_payroll};
use dian_payroll::totals::TotalsError;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::Failure;
use crate::issuer::IssuerFields;
use crate::json::Json;

#[derive(Deserialize)]
struct Employer {
    #[serde(flatten)]
    fields: IssuerFields,
    software_pin: String,
}

#[derive(Deserialize)]
struct Payroll<R> {
    issuer: Employer,
    time: String,
    request: R,
}

fn render<R: DeserializeOwned>(
    input: &str,
    renderer: impl FnOnce(&R, &Issuer, &str) -> Result<Stamped, TotalsError>,
) -> Result<String, Failure> {
    let payroll: Payroll<R> = serde_json::from_str(input)?;
    let document = payroll.issuer.fields.issuer()?;
    let issuer = Issuer {
        company: document.company,
        software_id: document.software_id,
        software_pin: &payroll.issuer.software_pin,
        environment: document.environment,
        currency: document.currency,
        catalog_url: document.catalog_url,
    };
    Ok(renderer(&payroll.request, &issuer, &payroll.time)?
        .json()
        .to_string())
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderPayroll))]
pub fn payroll(input: &str) -> Result<String, Failure> {
    render::<PayrollRequest>(input, render_payroll)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderPayrollAdjustment))]
pub fn payroll_adjustment(input: &str) -> Result<String, Failure> {
    render::<AdjustmentRequest>(input, render_adjustment)
}
