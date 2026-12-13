import binaries from "./binaries.json" with { type: "json" };
import fixture from "./documents.json" with { type: "json" };

const decoded = (base64) => Uint8Array.from(atob(base64), (character) => character.charCodeAt(0));
const pkcs12 = decoded(binaries.pkcs12);
const logo = decoded(binaries.logo);

async function digest(content) {
  const bytes = typeof content === "string" ? new TextEncoder().encode(content) : content;
  const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
  return Array.from(hash, (byte) => byte.toString(16).padStart(2, "0")).join("");
}

async function digests(entries) {
  return Object.fromEntries(await Promise.all(Object.entries(entries).map(async ([name, content]) => [name, await digest(content)])));
}

export async function run(engine, pdf) {
  const { issuer, today, invoice, stamp, signature, transmission, application_response, event, radian_event } = fixture;
  const { point_of_sale, credit_note, debit_note, payroll, payroll_adjustment, rips, printing } = fixture;
  const render = (renderer, document) => renderer(JSON.stringify({ issuer, today, ...document }));
  const xml = render(engine.renderInvoice, invoice);
  const { technical_key } = invoice.resolution;
  const stamped = JSON.parse(engine.stamp(JSON.stringify({ ...stamp, xml, technical_key, software_id: issuer.software_id })));
  const signed = engine.signDocument(JSON.stringify({ ...signature, xml: stamped.xml }), pkcs12);
  engine.verifyDocument(signed);
  const content_file = engine.zipDocument(JSON.stringify({ file_name: transmission.file_name, xml: signed }));
  const parameters = { file_name: transmission.file_name, content_file };
  const request = JSON.parse(engine.soapRequest(JSON.stringify({ ...transmission.security, operation: "SendBillSync", parameters }), pkcs12));
  const attached_document = render(engine.renderAttachedDocument, { document: signed, application_response, code: stamped.code });
  const employer = { ...issuer, software_pin: payroll.software_pin };
  const documents = {
    pointOfSale: render(engine.renderInvoice, point_of_sale),
    creditNote: render(engine.renderCreditNote, credit_note),
    debitNote: render(engine.renderDebitNote, debit_note),
    attachedDocument: attached_document,
    acknowledgement: render(engine.renderEvent, { request: event, attached_document }),
    aval: render(engine.renderEvent, { request: radian_event, attached_document }),
    payroll: engine.renderPayroll(JSON.stringify({ issuer: employer, time: payroll.time, request: payroll.request })),
    payrollAdjustment: engine.renderPayrollAdjustment(JSON.stringify({ issuer: employer, time: payroll.time, request: payroll_adjustment.request })),
    rips: engine.renderRips(JSON.stringify(rips)),
  };
  const context = { ...printing, company: issuer.company, stamped, today };
  const print = (printer, document) => printer(JSON.stringify({ ...context, ...document }), logo);
  const employee = { company: issuer.company, stamped, time: payroll.time, software_id: issuer.software_id };
  const pdfs = {
    document: pdf.renderPdf(JSON.stringify({ kind: "invoice", resolution: printing.resolution, qr_text: stamped.qr })),
    invoice: print(pdf.renderInvoicePdf, { request: invoice.request }),
    pointOfSale: print(pdf.renderInvoicePdf, { request: point_of_sale.request }),
    creditNote: print(pdf.renderCreditNotePdf, { request: credit_note.request }),
    debitNote: print(pdf.renderDebitNotePdf, { request: debit_note.request }),
    event: print(pdf.renderEventPdf, { request: radian_event, attached_document }),
    payroll: pdf.renderPayrollPdf(JSON.stringify({ ...employee, request: payroll.request }), logo),
    payrollAdjustment: pdf.renderPayrollAdjustmentPdf(JSON.stringify({ ...employee, request: payroll_adjustment.request }), logo),
  };
  return {
    code: stamped.code,
    qr: stamped.qr,
    request,
    signed: await digest(signed),
    checks: {
      pointOfSale: documents.pointOfSale.includes("<cbc:ProfileID>DIAN 2.1: Documento Equivalente POS</cbc:ProfileID>"),
      aval: documents.aval.includes(">035</cbc:ResponseCode>"),
      pdfs: Object.values(pdfs).every((bytes) => String.fromCharCode(...bytes.subarray(0, 5)) === "%PDF-"),
    },
    documents: await digests(documents),
    pdfs: await digests(pdfs),
  };
}
