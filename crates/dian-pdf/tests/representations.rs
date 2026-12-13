use dian::header::Moment;
use dian::invoice::InvoiceRequest;
use dian::parties::Company;
use dian::unique_code::Stamped;
use dian_payroll::adjustment::AdjustmentRequest;
use dian_payroll::payroll::PayrollRequest;
use dian_pdf::printable_document::{
    DocumentKind, DocumentReference, PrintableDocument, Resolution,
};
use dian_pdf::requests::{
    Context, PayrollContext, RepresentationRequest, invoice, payroll, payroll_adjustment,
};
use dian_pdf::templates::Template;
use dian_pdf::{RenderError, render};
use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings};

const POINT_OF_SALE: &str = include_str!("fixtures/apidian/point-of-sale.json");
const PAYROLL: &str = include_str!("fixtures/apidian/payroll.json");
const REPLACEMENT: &str = include_str!("fixtures/apidian/payroll-adjust-note-replace.json");
const DELETION: &str = include_str!("fixtures/apidian/payroll-adjust-note-delete.json");
const MILLIMETRE: f32 = 72.0 / 25.4;
const ROLL: (f32, f32) = (80.0 * MILLIMETRE, 297.0 * MILLIMETRE);
const A4: (f32, f32) = (210.0 * MILLIMETRE, 297.0 * MILLIMETRE);

fn company() -> Company {
    Company {
        name: "ORACLE TEST SAS".into(),
        email: "oracle@example.com".into(),
        identification_number: "900123456".into(),
        dv: Some("8".into()),
        type_liability_id: 14,
        municipality_id: 820,
        address: "CALLE 1 # 2-3".into(),
        phone: "3001234567".into(),
        ..Company::default()
    }
}

fn stamped() -> Stamped {
    let code = "f3c5f413acb611aa87acd63fd4ae65be03b520ac28f14569bb6def9029a4e762085a798e01d87a11e0953b30a0b28eeb".to_owned();
    Stamped {
        xml: String::new(),
        qr: format!("https://catalogo-vpfe-hab.dian.gov.co/document/searchqr?documentkey={code}"),
        code,
    }
}

fn pages(pdf: Vec<u8>, size: (f32, f32)) -> usize {
    let pdf = Pdf::new(pdf).expect("parsable pdf");
    let cache = RenderCache::new();
    let settings = PixmapSettings {
        x_scale: 0.5,
        y_scale: 0.5,
        bg_color: WHITE,
    };
    for page in pdf.pages().iter() {
        let (width, height) = page.render_dimensions();
        assert!(
            (width - size.0).abs() < 0.01 && (height - size.1).abs() < 0.01,
            "page of {width} x {height}"
        );
        let pixmap = hayro::render(
            page,
            &cache,
            &InterpreterSettings::default(),
            &RenderSettings::default(),
            &settings,
        );
        let ink = pixmap
            .data_as_u8_slice()
            .chunks(4)
            .filter(|pixel| pixel[0] < 128)
            .count();
        assert!(ink > 100, "the page has ink");
    }
    pdf.pages().len()
}

fn payroll_document(json: &str, adjustment: bool) -> PrintableDocument {
    let company = company();
    let stamped = stamped();
    let representation: RepresentationRequest = serde_json::from_str(json).expect("representation");
    let context = PayrollContext {
        company: &company,
        stamped: &stamped,
        time: "10:15:30",
        software_id: "software",
        representation: &representation,
    };
    if adjustment {
        payroll_adjustment(
            &serde_json::from_str::<AdjustmentRequest>(json).expect("adjustment"),
            &context,
        )
    } else {
        payroll(
            &serde_json::from_str::<PayrollRequest>(json).expect("payroll"),
            &context,
        )
    }
}

#[test]
fn point_of_sale_tickets_are_printed_on_an_eighty_millimetre_roll() {
    let company = company();
    let stamped = stamped();
    let resolution = Resolution {
        number: "18764000001".into(),
        prefix: "POS".into(),
        ..Resolution::default()
    };
    let representation: RepresentationRequest =
        serde_json::from_str(POINT_OF_SALE).expect("representation");
    let context = Context {
        company: &company,
        resolution: &resolution,
        stamped: &stamped,
        today: Moment {
            date: "2026-12-11",
            time: "10:15:30",
        },
        template: Template::default(),
        representation: &representation,
    };
    let mut ticket = invoice(
        &serde_json::from_str::<InvoiceRequest>(POINT_OF_SALE).expect("pos request"),
        &context,
    );
    assert_eq!(pages(render(&ticket).expect("ticket"), ROLL), 1);
    for kind in [
        DocumentKind::EquivalentCreditNote,
        DocumentKind::EquivalentDebitNote,
    ] {
        let note = PrintableDocument {
            kind,
            billing_reference: Some(DocumentReference {
                number: "POS1001".into(),
                unique_code: "cude-original".into(),
                issue_date: Some("2026-12-11".into()),
            }),
            ..ticket.clone()
        };
        assert_eq!(pages(render(&note).expect("equivalent note"), ROLL), 1);
    }
    ticket.point_of_sale = None;
    ticket.logo = Some(include_bytes!("fixtures/oracle/invoice-2-logo-shared.logo.jpg").to_vec());
    assert_eq!(
        pages(
            render(&ticket).expect("ticket without register details"),
            ROLL
        ),
        1
    );
}

#[test]
fn payroll_documents_and_adjustment_notes_are_printed_on_a4() {
    assert_eq!(
        pages(
            render(&payroll_document(PAYROLL, false)).expect("payroll"),
            A4
        ),
        1
    );
    assert_eq!(
        pages(
            render(&payroll_document(REPLACEMENT, true)).expect("replacement"),
            A4
        ),
        2
    );
    assert_eq!(
        pages(
            render(&payroll_document(DELETION, true)).expect("deletion"),
            A4
        ),
        1
    );
}

#[test]
fn payroll_documents_need_their_payroll_details() {
    let document = PrintableDocument {
        kind: DocumentKind::Payroll,
        ..PrintableDocument::default()
    };
    assert!(matches!(
        render(&document),
        Err(RenderError::Typesetting(_))
    ));
}
