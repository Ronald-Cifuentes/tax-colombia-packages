import { renderEvent, renderInvoice, renderPayroll, signDocument, soapRequest, stamp, verifyDocument, zipDocument } from "dian-engine";
import { renderEventPdf, renderInvoicePdf, renderPdf } from "dian-pdf";

type Printer = (input: string, logo?: Uint8Array | null, signature?: Uint8Array | null, provider_logo?: Uint8Array | null) => Uint8Array;

export const renderers: Array<(input: string) => string> = [renderInvoice, renderEvent, renderPayroll, stamp, zipDocument];
export const keystoreUsers: Array<(request: string, pkcs12: Uint8Array) => string> = [signDocument, soapRequest];
export const verification: (xml: string) => void = verifyDocument;
export const printers: Printer[] = [renderPdf, renderInvoicePdf, renderEventPdf];
