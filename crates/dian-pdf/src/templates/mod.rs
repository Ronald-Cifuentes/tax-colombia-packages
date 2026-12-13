use serde::{Deserialize, Serialize};

use crate::printable_document::DocumentKind;

#[cfg(test)]
mod tests;

const RECEIPT: u8 = 7;
const RECEIPT_BY_COMPANY: u8 = 3;
const BLANK: &str = "/blank.typ";
const INVOICE_BODIES: [&str; 8] = [
    "/invoice/template-1.typ",
    "/invoice/template-2.typ",
    "/invoice/template-3.typ",
    "/invoice/template-4.typ",
    "/invoice/template-5.typ",
    "/invoice/template-6.typ",
    "/invoice/template-7.typ",
    "/invoice/template-8.typ",
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Template {
    pub number: Option<u8>,
    pub receipt: bool,
    pub own_stylesheet: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestedTemplate {
    pub number: u8,
    pub authorized: bool,
}

impl Template {
    #[must_use]
    pub fn select(
        company: Option<u8>,
        requested: Option<RequestedTemplate>,
        receipt: bool,
    ) -> Self {
        match requested {
            Some(RequestedTemplate {
                number,
                authorized: true,
            }) => Self {
                number: Some(number),
                receipt,
                own_stylesheet: true,
            },
            Some(_) => Self {
                number: company,
                receipt,
                own_stylesheet: false,
            },
            None => Self {
                number: company,
                receipt,
                own_stylesheet: company == Some(RECEIPT_BY_COMPANY),
            },
        }
    }
}

#[derive(Clone, Copy, PartialEq, Serialize)]
pub(crate) struct Page {
    pub width: f64,
    pub height: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
    pub header: f64,
    pub footer: f64,
}

const SHARED_PAGE: Page = Page {
    width: 210.0,
    height: 297.0,
    top: 35.0,
    right: 15.0,
    bottom: 5.0,
    left: 5.0,
    header: 5.0,
    footer: 2.0,
};
const A4_PAGE: Page = Page {
    top: 39.0,
    right: 10.0,
    bottom: 12.0,
    left: 10.0,
    ..SHARED_PAGE
};
const ROLL_PAGE: Page = Page {
    width: 80.0,
    top: 2.0,
    right: 2.0,
    bottom: 5.0,
    left: 2.0,
    ..SHARED_PAGE
};
const PAYROLL_PAGE: Page = Page {
    bottom: 16.0,
    ..A4_PAGE
};

#[derive(Clone, Copy, PartialEq, Serialize)]
pub(crate) struct Layout {
    pub header: &'static str,
    pub footer: &'static str,
    pub body: &'static str,
    pub stylesheet: Option<u8>,
    pub page: Page,
}

fn own_page(body: u8) -> Option<Page> {
    let page = match body {
        1 => Page {
            width: 210.0,
            height: 148.0,
            top: 25.0,
            right: 5.0,
            bottom: 10.0,
            left: 5.0,
            ..SHARED_PAGE
        },
        2 | 8 => A4_PAGE,
        3 | RECEIPT => ROLL_PAGE,
        5 | 6 => Page {
            top: 16.0,
            bottom: 16.0,
            left: 15.0,
            ..SHARED_PAGE
        },
        _ => return None,
    };
    Some(page)
}

fn invoice(template: Template) -> Option<Layout> {
    let (header, footer) = match template.number {
        None => ("/invoice/header.typ", "/invoice/footer.typ"),
        Some(1) => ("/invoice/header-1.typ", "/invoice/footer-1.typ"),
        Some(2) => ("/invoice/header-2.typ", "/invoice/footer.typ"),
        Some(3) => (BLANK, BLANK),
        Some(4) => (BLANK, "/invoice/footer-4.typ"),
        Some(5 | 6) => ("/invoice/header-5.typ", "/invoice/footer-4.typ"),
        Some(8) => ("/invoice/header-8.typ", "/invoice/footer-8.typ"),
        Some(_) => return None,
    };
    let number = if template.receipt {
        Some(RECEIPT)
    } else {
        template.number
    };
    let body = number.map_or("/invoice/template.typ", |number| {
        INVOICE_BODIES[usize::from(number) - 1]
    });
    let (stylesheet, page) = match number.filter(|_| template.own_stylesheet) {
        Some(own) => (Some(own), own_page(own)?),
        None => (None, SHARED_PAGE),
    };
    Some(Layout {
        header,
        footer,
        body,
        stylesheet,
        page,
    })
}

fn shared(header: &'static str, footer: &'static str, body: &'static str) -> Layout {
    Layout {
        header,
        footer,
        body,
        stylesheet: None,
        page: SHARED_PAGE,
    }
}

fn credit_note(number: Option<u8>) -> Option<Layout> {
    let body = match number? {
        1 => "/credit-note/template-1.typ",
        2 | 4..=6 => "/credit-note/template-2.typ",
        3 => "/credit-note/template-3.typ",
        _ => return None,
    };
    Some(shared(
        "/credit-note/header.typ",
        "/credit-note/footer.typ",
        body,
    ))
}

fn debit_note(number: Option<u8>) -> Option<Layout> {
    let body = match number {
        None => "/debit-note/template.typ",
        Some(2) => "/debit-note/template-2.typ",
        Some(3) => "/debit-note/template-3.typ",
        Some(4..=6) => "/debit-note/template-4.typ",
        Some(_) => return None,
    };
    Some(shared(
        "/debit-note/header.typ",
        "/debit-note/footer.typ",
        body,
    ))
}

fn support_document(number: Option<u8>) -> Option<Layout> {
    let (header, footer, body) = match number {
        None => (
            "/support/header.typ",
            "/support/footer.typ",
            "/support/template.typ",
        ),
        Some(2) => (
            "/support/header.typ",
            "/support/footer.typ",
            "/support/template-2.typ",
        ),
        Some(3) => (
            "/support/header.typ",
            "/support/footer.typ",
            "/support/template-3.typ",
        ),
        Some(4) => (
            "/support/header.typ",
            "/support/footer.typ",
            "/support/template-4.typ",
        ),
        Some(5 | 6) => (
            "/support/header-5.typ",
            "/support/footer-5.typ",
            "/support/template-5.typ",
        ),
        Some(_) => return None,
    };
    Some(shared(header, footer, body))
}

fn support_document_adjustment(number: Option<u8>) -> Option<Layout> {
    let body = match number {
        None => "/support-credit-note/template.typ",
        Some(2 | 4..=6) => "/support-credit-note/template-2.typ",
        Some(3) => "/support-credit-note/template-3.typ",
        Some(_) => return None,
    };
    Some(shared(
        "/support-credit-note/header.typ",
        "/support-credit-note/footer.typ",
        body,
    ))
}

pub(crate) fn layout(kind: DocumentKind, template: Template) -> Option<Layout> {
    match kind {
        DocumentKind::Invoice | DocumentKind::ContingencyInvoice => invoice(template),
        DocumentKind::CreditNote => credit_note(template.number),
        DocumentKind::DebitNote => debit_note(template.number),
        DocumentKind::SupportDocument => support_document(template.number),
        DocumentKind::SupportDocumentAdjustment => support_document_adjustment(template.number),
        DocumentKind::Event => Some(shared(
            "/event/header.typ",
            "/event/footer.typ",
            "/event/template.typ",
        )),
        DocumentKind::PointOfSale
        | DocumentKind::EquivalentCreditNote
        | DocumentKind::EquivalentDebitNote => Some(Layout {
            page: ROLL_PAGE,
            ..shared(BLANK, BLANK, "/point-of-sale/ticket.typ")
        }),
        DocumentKind::Payroll => Some(Layout {
            page: PAYROLL_PAGE,
            ..shared(
                "/payroll/header.typ",
                "/payroll/footer.typ",
                "/payroll/template.typ",
            )
        }),
    }
}
