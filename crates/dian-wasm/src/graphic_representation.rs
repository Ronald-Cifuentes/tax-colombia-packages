use dian::events::{EventRequest, ReceivedInvoice};
use dian::invoice::InvoiceRequest;
use dian::notes::{CreditNoteRequest, DebitNoteRequest};
use dian::parties::Company;
use dian::unique_code::Stamped;
use dian_payroll::adjustment::AdjustmentRequest;
use dian_payroll::payroll::PayrollRequest;
use dian_pdf::printable_document::{PrintableDocument, Resolution};
use dian_pdf::render;
use dian_pdf::requests::{self, Context, PayrollContext, RepresentationRequest};
use dian_pdf::templates::Template;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::Failure;
use crate::issuer::{CompanyFields, Today};

#[derive(Deserialize)]
#[serde(remote = "Stamped")]
struct StampedFields {
    xml: String,
    code: String,
    qr: String,
}

#[derive(Deserialize)]
struct Printing<R> {
    #[serde(with = "CompanyFields")]
    company: Company,
    #[serde(default)]
    resolution: Resolution,
    #[serde(with = "StampedFields")]
    stamped: Stamped,
    today: Today,
    #[serde(default)]
    template: Template,
    #[serde(default)]
    representation: RepresentationRequest,
    request: R,
}

impl<R> Printing<R> {
    fn context(&self) -> Context<'_> {
        Context {
            company: &self.company,
            resolution: &self.resolution,
            stamped: &self.stamped,
            today: self.today.moment(),
            template: self.template,
            representation: &self.representation,
        }
    }
}

#[derive(Deserialize)]
struct EventPrinting {
    #[serde(flatten)]
    printing: Printing<EventRequest>,
    attached_document: String,
}

#[derive(Deserialize)]
struct PayrollPrinting<R> {
    #[serde(with = "CompanyFields")]
    company: Company,
    #[serde(with = "StampedFields")]
    stamped: Stamped,
    time: String,
    software_id: String,
    #[serde(default)]
    representation: RepresentationRequest,
    request: R,
}

struct Images {
    logo: Option<Vec<u8>>,
    signature: Option<Vec<u8>>,
    provider_logo: Option<Vec<u8>>,
}

fn typeset(document: PrintableDocument, images: Images) -> Result<Vec<u8>, Failure> {
    Ok(render(&PrintableDocument {
        logo: images.logo,
        signature: images.signature,
        provider_logo: images.provider_logo,
        ..document
    })?)
}

fn printed<R: DeserializeOwned>(
    input: &str,
    images: Images,
    printable: impl FnOnce(&R, &Context) -> PrintableDocument,
) -> Result<Vec<u8>, Failure> {
    let printing: Printing<R> = serde_json::from_str(input)?;
    typeset(printable(&printing.request, &printing.context()), images)
}

fn payroll_printed<R: DeserializeOwned>(
    input: &str,
    images: Images,
    printable: impl FnOnce(&R, &PayrollContext) -> PrintableDocument,
) -> Result<Vec<u8>, Failure> {
    let printing: PayrollPrinting<R> = serde_json::from_str(input)?;
    let context = PayrollContext {
        company: &printing.company,
        stamped: &printing.stamped,
        time: &printing.time,
        software_id: &printing.software_id,
        representation: &printing.representation,
    };
    typeset(printable(&printing.request, &context), images)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderPdf))]
pub fn pdf(
    document: &str,
    logo: Option<Vec<u8>>,
    signature: Option<Vec<u8>>,
    provider_logo: Option<Vec<u8>>,
) -> Result<Vec<u8>, Failure> {
    let images = Images {
        logo,
        signature,
        provider_logo,
    };
    typeset(serde_json::from_str(document)?, images)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderInvoicePdf))]
pub fn invoice_pdf(
    input: &str,
    logo: Option<Vec<u8>>,
    signature: Option<Vec<u8>>,
    provider_logo: Option<Vec<u8>>,
) -> Result<Vec<u8>, Failure> {
    let images = Images {
        logo,
        signature,
        provider_logo,
    };
    printed::<InvoiceRequest>(input, images, requests::invoice)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderCreditNotePdf))]
pub fn credit_note_pdf(
    input: &str,
    logo: Option<Vec<u8>>,
    signature: Option<Vec<u8>>,
    provider_logo: Option<Vec<u8>>,
) -> Result<Vec<u8>, Failure> {
    let images = Images {
        logo,
        signature,
        provider_logo,
    };
    printed::<CreditNoteRequest>(input, images, requests::credit_note)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderDebitNotePdf))]
pub fn debit_note_pdf(
    input: &str,
    logo: Option<Vec<u8>>,
    signature: Option<Vec<u8>>,
    provider_logo: Option<Vec<u8>>,
) -> Result<Vec<u8>, Failure> {
    let images = Images {
        logo,
        signature,
        provider_logo,
    };
    printed::<DebitNoteRequest>(input, images, requests::debit_note)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderEventPdf))]
pub fn event_pdf(
    input: &str,
    logo: Option<Vec<u8>>,
    signature: Option<Vec<u8>>,
    provider_logo: Option<Vec<u8>>,
) -> Result<Vec<u8>, Failure> {
    let event: EventPrinting = serde_json::from_str(input)?;
    let invoice = ReceivedInvoice::from_attached_document(&event.attached_document)?;
    let printing = &event.printing;
    let images = Images {
        logo,
        signature,
        provider_logo,
    };
    typeset(
        requests::event(&printing.request, &invoice, &printing.context()),
        images,
    )
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderPayrollPdf))]
pub fn payroll_pdf(
    input: &str,
    logo: Option<Vec<u8>>,
    signature: Option<Vec<u8>>,
    provider_logo: Option<Vec<u8>>,
) -> Result<Vec<u8>, Failure> {
    let images = Images {
        logo,
        signature,
        provider_logo,
    };
    payroll_printed::<PayrollRequest>(input, images, requests::payroll)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderPayrollAdjustmentPdf))]
pub fn payroll_adjustment_pdf(
    input: &str,
    logo: Option<Vec<u8>>,
    signature: Option<Vec<u8>>,
    provider_logo: Option<Vec<u8>>,
) -> Result<Vec<u8>, Failure> {
    let images = Images {
        logo,
        signature,
        provider_logo,
    };
    payroll_printed::<AdjustmentRequest>(input, images, requests::payroll_adjustment)
}
