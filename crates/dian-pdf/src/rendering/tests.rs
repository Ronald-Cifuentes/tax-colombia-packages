use typst::layout::{Frame, FrameItem};

use super::*;
use crate::printable_document::{
    Export, HealthSector, HealthUser, MonetaryTotals, PointOfSale, Resolution,
    SoftwareManufacturer, TaxSubtotal,
};
use crate::typesetting::compile;

fn amount(text: &str) -> Amount {
    text.parse().expect("amount")
}

fn document() -> PrintableDocument {
    PrintableDocument {
        template: Template {
            number: Some(2),
            ..Template::default()
        },
        prefix: "SETP".into(),
        number: "990000001".into(),
        totals: MonetaryTotals {
            payable_amount: amount("119950.00"),
            allowance_total_amount: Some(amount("5000.00")),
            ..MonetaryTotals::default()
        },
        withholdings: vec![TaxSubtotal {
            tax_amount: amount("2625.00"),
            ..TaxSubtotal::default()
        }],
        previous_balance: Some(amount("1000.50")),
        resolution: Some(Resolution::default()),
        qr_text: "https://catalogo-vpfe-hab.dian.gov.co/document/searchqr?documentkey=abc".into(),
        ..PrintableDocument::default()
    }
}

#[test]
fn words_cover_every_amount_apidian_templates_spell_out() {
    let words = Words::of(&document());
    assert_eq!(
        words.payable,
        "CIENTO DIECINUEVE MIL NOVECIENTOS CINCUENTA PESOS CON CERO CENTAVOS"
    );
    assert_eq!(
        words.gross,
        "CIENTO VEINTICUATRO MIL NOVECIENTOS CINCUENTA PESOS CON CERO CENTAVOS"
    );
    assert_eq!(
        words.net,
        "CIENTO DIECISIETE MIL TRESCIENTOS VEINTICINCO PESOS CON CERO CENTAVOS"
    );
    assert_eq!(
        words.due,
        "CIENTO DIECIOCHO MIL TRESCIENTOS VEINTICINCO PESOS CON CINCUENTA CENTAVOS"
    );
    assert_eq!(
        words.due_in_english,
        "ONE HUNDRED EIGHTEEN THOUSAND THREE HUNDRED TWENTY-FIVE PESOS AND FIFTY CENTS"
    );
    assert_eq!(
        words.balance,
        "CIENTO VEINTE MIL NOVECIENTOS CINCUENTA PESOS CON CINCUENTA CENTAVOS"
    );
    assert_eq!(
        words.due_with_allowances,
        "CIENTO VEINTITRéS MIL TRESCIENTOS VEINTICINCO PESOS CON CINCUENTA CENTAVOS"
    );
    assert_eq!(
        words.due_in_foreign_currency,
        "CERO PESOS CON CERO CENTAVOS"
    );
}

#[test]
fn a_currency_names_the_unit_of_every_amount_not_spelled_in_pesos() {
    let currency = PrintableDocument {
        currency: Some("Peso colombiano".into()),
        export: Some(Export {
            exchange_rate: amount("4000"),
            ..Export::default()
        }),
        ..document()
    };
    let words = Words::of(&currency);
    assert_eq!(
        words.payable,
        "CIENTO DIECINUEVE MIL NOVECIENTOS CINCUENTA PESO COLOMBIANO CON CERO CENTAVOS"
    );
    assert_eq!(
        words.due_in_pesos,
        "CIENTO DIECIOCHO MIL TRESCIENTOS VEINTICINCO PESOS CON CINCUENTA CENTAVOS"
    );
    assert_eq!(
        words.balance_in_pesos,
        "CIENTO VEINTE MIL NOVECIENTOS CINCUENTA PESOS CON CINCUENTA CENTAVOS"
    );
    assert_eq!(
        words.due_with_allowances,
        "CIENTO VEINTITRéS MIL TRESCIENTOS VEINTICINCO PESO COLOMBIANO CON CINCUENTA CENTAVOS"
    );
    assert_eq!(
        words.due_in_foreign_currency,
        "VEINTINUEVE PESO COLOMBIANO CON CINCUENTA Y OCHO CENTAVOS"
    );
    assert_eq!(
        words.due_in_foreign_currency_in_english,
        "TWENTY-NINE PESO COLOMBIANO AND FIFTY-EIGHT CENTS"
    );
}

#[test]
fn quick_response_codes_are_svg_or_report_oversized_texts() {
    assert!(
        quick_response_code("https://catalogo-vpfe.dian.gov.co")
            .expect("svg")
            .contains("<svg")
    );
    assert_eq!(
        quick_response_code(&"9".repeat(8000)),
        Err(RenderError::QrCode(QrError::DataTooLong))
    );
}

#[test]
fn rendering_produces_a_pdf() {
    let pdf = render(&document()).expect("pdf");
    assert!(pdf.starts_with(b"%PDF-"));
}

#[test]
fn errors_explain_what_cannot_be_rendered() {
    let unshipped = PrintableDocument {
        kind: DocumentKind::DebitNote,
        template: Template {
            number: Some(1),
            ..Template::default()
        },
        ..document()
    };
    let error = render(&unshipped).expect_err("apidian has no debit note template 1");
    assert_eq!(
        error,
        RenderError::TemplateNotShipped {
            kind: DocumentKind::DebitNote,
            template: unshipped.template
        }
    );
    assert!(
        error
            .to_string()
            .starts_with("apidian ships no graphic representation for DebitNote")
    );
    let oversized = PrintableDocument {
        qr_text: "9".repeat(8000),
        ..document()
    };
    assert_eq!(
        render(&oversized).expect_err("too long").to_string(),
        "the QR text cannot be encoded: data too long"
    );
    let broken_logo = PrintableDocument {
        logo: Some(b"not an image".to_vec()),
        ..document()
    };
    let error = render(&broken_logo).expect_err("undecodable logo");
    assert!(matches!(error, RenderError::Typesetting(ref messages) if !messages.is_empty()));
    assert!(
        error
            .to_string()
            .starts_with("the graphic representation cannot be typeset: ")
    );
}

fn text_runs(frame: &Frame, runs: &mut Vec<String>) {
    for (_, item) in frame.items() {
        match item {
            FrameItem::Group(group) => text_runs(&group.frame, runs),
            FrameItem::Text(text) => runs.push(text.text.to_string()),
            _ => {}
        }
    }
}

fn printed(document: &PrintableDocument) -> String {
    let pages = compile(inputs(document).expect("inputs"))
        .output
        .expect("typeset");
    let mut runs = Vec::new();
    for page in pages.pages() {
        text_runs(&page.frame, &mut runs);
    }
    runs.join(" ")
}

#[test]
fn tickets_print_the_software_manufacturer_nit_next_to_its_name() {
    let manufacturer = SoftwareManufacturer {
        name: Some("JUAN PEREZ".into()),
        business_name: Some("SOFTWARE POS SAS".into()),
        identification_number: Some("901234567".into()),
        software_name: Some("CAJA RAPIDA".into()),
    };
    let ticket = |software_manufacturer: SoftwareManufacturer| PrintableDocument {
        kind: DocumentKind::PointOfSale,
        point_of_sale: Some(PointOfSale {
            software_manufacturer,
            ..PointOfSale::default()
        }),
        ..document()
    };
    let text = printed(&ticket(manufacturer.clone()));
    assert!(
        text.contains("Fabricante del software: JUAN PEREZ - SOFTWARE POS SAS - NIT: 901234567"),
        "{text}"
    );
    assert!(text.contains("Software: CAJA RAPIDA"), "{text}");
    let unidentified = printed(&ticket(SoftwareManufacturer {
        identification_number: None,
        ..manufacturer
    }));
    assert!(
        unidentified.contains("Fabricante del software: JUAN PEREZ - SOFTWARE POS SAS")
            && !unidentified.contains("NIT: 901234567"),
        "{unidentified}"
    );
}

#[test]
fn health_users_show_their_coverage_where_apidian_showed_the_user_type() {
    let invoice = PrintableDocument {
        health: Some(HealthSector {
            print_users: true,
            users: vec![HealthUser {
                provider_code: "760010001".into(),
                identification_number: Some("1094".into()),
                first_name: Some("ANA".into()),
                surname: Some("RUIZ".into()),
                identification_type: Some("Cédula de ciudadanía".into()),
                coverage: "Presupuesto maximo".into(),
                ..HealthUser::default()
            }],
            ..HealthSector::default()
        }),
        ..document()
    };
    let text = printed(&invoice);
    assert!(
        text.contains("Tipo Documento: Cédula de ciudadanía Cobertura: Presupuesto maximo"),
        "{text}"
    );
    assert!(!text.contains("Tipo Usuario"), "{text}");
}
