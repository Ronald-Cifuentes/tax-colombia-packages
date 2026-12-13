use dian::attached_document::{Container, render_attached_document};
use dian::events::{EventRequest, ReceivedInvoice, render_event};
use dian::extensions::Resolution;
use dian::header::{DocumentError, Issuer, Moment};
use dian::invoice::{InvoiceOperation, InvoiceRequest, render_invoice};
use dian::notes::{
    CreditNoteRequest, DebitNoteRequest, NoteKind, render_credit_note, render_debit_note,
};
use dian::parties::Customer;
use dian::rips::{RipsNote, RipsRequest, RipsTransaction, render_rips};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::Failure;
use crate::issuer::{IssuerFields, ResolutionFields, Today};

#[derive(Deserialize)]
struct Rendering<R> {
    issuer: IssuerFields,
    #[serde(with = "ResolutionFields")]
    resolution: Resolution,
    today: Today,
    request: R,
}

#[derive(Deserialize)]
struct EventRendering {
    issuer: IssuerFields,
    today: Today,
    request: EventRequest,
    attached_document: String,
}

#[derive(Deserialize)]
struct Attachment {
    issuer: IssuerFields,
    today: Today,
    document: String,
    application_response: String,
    code: String,
    receiver: Option<Customer>,
}

#[derive(Deserialize)]
#[serde(remote = "NoteKind", rename_all = "snake_case")]
enum NoteKindName {
    Credit,
    Debit,
}

#[derive(Deserialize)]
struct NoteNumber {
    #[serde(with = "NoteKindName")]
    kind: NoteKind,
    number: String,
}

#[derive(Deserialize)]
struct Rips {
    obligated: String,
    invoice: String,
    note: Option<NoteNumber>,
    request: RipsRequest,
}

fn render<R: DeserializeOwned>(
    input: &str,
    renderer: impl FnOnce(&R, &Issuer, &Resolution, Moment) -> Result<String, DocumentError>,
) -> Result<String, Failure> {
    let rendering: Rendering<R> = serde_json::from_str(input)?;
    Ok(renderer(
        &rendering.request,
        &rendering.issuer.issuer()?,
        &rendering.resolution,
        rendering.today.moment(),
    )?)
}

fn sale(input: &str, operation: InvoiceOperation) -> Result<String, Failure> {
    render(
        input,
        |request: &InvoiceRequest, issuer, resolution, today| {
            render_invoice(request, operation, issuer, resolution, today)
        },
    )
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderInvoice))]
pub fn invoice(input: &str) -> Result<String, Failure> {
    sale(input, InvoiceOperation::Standard)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderAiuInvoice))]
pub fn aiu_invoice(input: &str) -> Result<String, Failure> {
    sale(input, InvoiceOperation::Aiu)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderMandateInvoice))]
pub fn mandate_invoice(input: &str) -> Result<String, Failure> {
    sale(input, InvoiceOperation::Mandate)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderTransportInvoice))]
pub fn transport_invoice(input: &str) -> Result<String, Failure> {
    sale(input, InvoiceOperation::Transport)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderCreditNote))]
pub fn credit_note(input: &str) -> Result<String, Failure> {
    render::<CreditNoteRequest>(input, render_credit_note)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderDebitNote))]
pub fn debit_note(input: &str) -> Result<String, Failure> {
    render::<DebitNoteRequest>(input, render_debit_note)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderEvent))]
pub fn event(input: &str) -> Result<String, Failure> {
    let rendering: EventRendering = serde_json::from_str(input)?;
    let invoice = ReceivedInvoice::from_attached_document(&rendering.attached_document)?;
    Ok(render_event(
        &rendering.request,
        &invoice,
        &rendering.issuer.issuer()?,
        rendering.today.moment(),
    )?)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderAttachedDocument))]
pub fn attached_document(input: &str) -> Result<String, Failure> {
    let attachment: Attachment = serde_json::from_str(input)?;
    let container = Container {
        document: &attachment.document,
        application_response: &attachment.application_response,
        code: &attachment.code,
    };
    let receiver = attachment.receiver.as_ref().map(Customer::party);
    Ok(render_attached_document(
        &container,
        &attachment.issuer.issuer()?,
        receiver.as_ref(),
        attachment.today.moment(),
    )?)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = renderRips))]
pub fn rips(input: &str) -> Result<String, Failure> {
    let rips: Rips = serde_json::from_str(input)?;
    let note = rips.note.as_ref().map(|note| RipsNote {
        kind: note.kind,
        number: &note.number,
    });
    let transaction = RipsTransaction {
        obligated: &rips.obligated,
        invoice: &rips.invoice,
        note,
    };
    Ok(render_rips(&transaction, &rips.request))
}
