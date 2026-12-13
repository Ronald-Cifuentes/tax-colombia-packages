use dian::catalog;
use dian::events::{EventRequest, ReceivedInvoice};

use super::{Context, party};
use crate::printable_document::{
    DocumentKind, DocumentReference, Event, Issuer, Party, PrintableDocument,
};

#[cfg(test)]
mod tests;

const TACIT_ACCEPTANCE: u32 = 5;
const DIAN_NAME: &str =
    "Unidad Administrativa Especial Dirección de Impuestos y Aduanas Nacionales";
const DIAN_NIT: &str = "800197268";

#[must_use]
pub fn event(
    request: &EventRequest,
    invoice: &ReceivedInvoice,
    context: &Context,
) -> PrintableDocument {
    let tacit = request.event_id.0 == TACIT_ACCEPTANCE;
    let company = context.company.party();
    let (identification_number, name) = if tacit {
        (DIAN_NIT, DIAN_NAME)
    } else {
        (
            invoice.supplier_identification_number.as_str(),
            invoice.supplier_name.as_str(),
        )
    };
    PrintableDocument {
        kind: DocumentKind::Event,
        template: context.template,
        date: context.today.date.to_owned(),
        time: context.today.time.to_owned(),
        issuer: Issuer { company: party(&company, company.liability.name.to_owned()), ..Issuer::default() },
        counterparty: Party { name: name.to_owned(), identification_number: identification_number.to_owned(), ..Party::default() },
        event: catalog::events().get(request.event_id.0).map(|event| Event { code: event.code.to_owned(), name: event.name.to_owned() }),
        billing_reference: Some(DocumentReference { number: invoice.number.clone(), unique_code: invoice.uuid.clone(), issue_date: None }),
        notes: tacit.then(|| {
            format!(
                "Manifiesto bajo la gravedad de juramento que transcurridos 3 días hábiles contados desde la creación del Recibo de bienes y servicios, el adquirente {} identificado con NIT {} no manifestó expresamente la aceptación o rechazo de la referida factura, ni reclamó en contra de su contenido.",
                invoice.customer_name, invoice.customer_identification_number
            )
        }),
        unique_code: context.stamped.code.clone(),
        qr_text: context.stamped.qr.clone(),
        ..PrintableDocument::default()
    }
}
