use super::*;

fn template(number: Option<u8>, receipt: bool, own_stylesheet: bool) -> Template {
    Template {
        number,
        receipt,
        own_stylesheet,
    }
}

#[test]
fn selection_follows_apidian_create_pdf() {
    assert_eq!(
        Template::select(Some(2), None, false),
        template(Some(2), false, false)
    );
    assert_eq!(
        Template::select(Some(3), None, false),
        template(Some(3), false, true)
    );
    assert_eq!(
        Template::select(None, None, true),
        template(None, true, false)
    );
    let authorized = RequestedTemplate {
        number: 5,
        authorized: true,
    };
    assert_eq!(
        Template::select(Some(3), Some(authorized), false),
        template(Some(5), false, true)
    );
    let rejected = RequestedTemplate {
        number: 5,
        authorized: false,
    };
    assert_eq!(
        Template::select(Some(3), Some(rejected), true),
        template(Some(3), true, false)
    );
}

fn invoice_layout(number: Option<u8>, receipt: bool, own_stylesheet: bool) -> Option<Layout> {
    layout(
        DocumentKind::Invoice,
        template(number, receipt, own_stylesheet),
    )
}

#[test]
fn invoices_use_the_header_footer_and_body_of_their_template() {
    let views = |layout: Layout| (layout.header, layout.footer, layout.body);
    let expected = [
        (
            None,
            (
                "/invoice/header.typ",
                "/invoice/footer.typ",
                "/invoice/template.typ",
            ),
        ),
        (
            Some(1),
            (
                "/invoice/header-1.typ",
                "/invoice/footer-1.typ",
                "/invoice/template-1.typ",
            ),
        ),
        (
            Some(2),
            (
                "/invoice/header-2.typ",
                "/invoice/footer.typ",
                "/invoice/template-2.typ",
            ),
        ),
        (Some(3), (BLANK, BLANK, "/invoice/template-3.typ")),
        (
            Some(4),
            (BLANK, "/invoice/footer-4.typ", "/invoice/template-4.typ"),
        ),
        (
            Some(5),
            (
                "/invoice/header-5.typ",
                "/invoice/footer-4.typ",
                "/invoice/template-5.typ",
            ),
        ),
        (
            Some(6),
            (
                "/invoice/header-5.typ",
                "/invoice/footer-4.typ",
                "/invoice/template-6.typ",
            ),
        ),
        (
            Some(8),
            (
                "/invoice/header-8.typ",
                "/invoice/footer-8.typ",
                "/invoice/template-8.typ",
            ),
        ),
    ];
    for (number, views_of_template) in expected {
        assert_eq!(
            invoice_layout(number, false, false).map(views),
            Some(views_of_template),
            "{number:?}"
        );
    }
    assert!(invoice_layout(Some(7), false, false).is_none());
    let receipt = invoice_layout(Some(2), true, false).expect("receipt");
    assert_eq!(
        (receipt.header, receipt.body, receipt.stylesheet),
        ("/invoice/header-2.typ", "/invoice/template-7.typ", None)
    );
    assert!(receipt.page == SHARED_PAGE);
}

#[test]
fn own_stylesheets_bring_the_page_setup_of_init_mpdf() {
    let page = |number| {
        invoice_layout(Some(number), false, true).map(|layout| (layout.stylesheet, layout.page))
    };
    assert_eq!(
        page(1).map(|(_, page)| (page.width, page.height, page.top)),
        Some((210.0, 148.0, 25.0))
    );
    assert_eq!(
        page(2).map(|(_, page)| (page.top, page.left, page.bottom)),
        Some((39.0, 10.0, 12.0))
    );
    assert_eq!(
        page(3).map(|(_, page)| (page.width, page.top, page.bottom)),
        Some((80.0, 2.0, 5.0))
    );
    assert_eq!(
        page(5).map(|(stylesheet, page)| (stylesheet, page.left, page.top)),
        Some((Some(5), 15.0, 16.0))
    );
    assert!(page(4).is_none());
    let receipt = layout(
        DocumentKind::ContingencyInvoice,
        template(Some(8), true, true),
    )
    .expect("own receipt");
    assert_eq!((receipt.stylesheet, receipt.page.width), (Some(7), 80.0));
    let unnumbered = invoice_layout(None, false, true).expect("unnumbered");
    assert_eq!(unnumbered.stylesheet, None);
    assert!(unnumbered.page == SHARED_PAGE);
}

#[test]
fn notes_and_support_documents_ship_their_own_numbered_bodies() {
    let body = |kind, number| {
        layout(kind, template(number, false, true))
            .map(|layout| (layout.header, layout.body, layout.stylesheet))
    };
    assert_eq!(
        body(DocumentKind::CreditNote, Some(1)),
        Some((
            "/credit-note/header.typ",
            "/credit-note/template-1.typ",
            None
        ))
    );
    assert_eq!(
        body(DocumentKind::CreditNote, Some(6)).map(|views| views.1),
        Some("/credit-note/template-2.typ")
    );
    assert_eq!(
        body(DocumentKind::CreditNote, Some(3)).map(|views| views.1),
        Some("/credit-note/template-3.typ")
    );
    assert_eq!(body(DocumentKind::CreditNote, None), None);
    assert_eq!(body(DocumentKind::CreditNote, Some(7)), None);
    assert_eq!(
        body(DocumentKind::DebitNote, None).map(|views| views.1),
        Some("/debit-note/template.typ")
    );
    assert_eq!(
        body(DocumentKind::DebitNote, Some(2)).map(|views| views.1),
        Some("/debit-note/template-2.typ")
    );
    assert_eq!(
        body(DocumentKind::DebitNote, Some(3)).map(|views| views.1),
        Some("/debit-note/template-3.typ")
    );
    assert_eq!(
        body(DocumentKind::DebitNote, Some(5)).map(|views| views.1),
        Some("/debit-note/template-4.typ")
    );
    assert_eq!(body(DocumentKind::DebitNote, Some(1)), None);
    assert_eq!(
        body(DocumentKind::SupportDocument, None).map(|views| views.1),
        Some("/support/template.typ")
    );
    assert_eq!(
        body(DocumentKind::SupportDocument, Some(2)).map(|views| views.1),
        Some("/support/template-2.typ")
    );
    assert_eq!(
        body(DocumentKind::SupportDocument, Some(3)).map(|views| views.1),
        Some("/support/template-3.typ")
    );
    assert_eq!(
        body(DocumentKind::SupportDocument, Some(4)).map(|views| views.1),
        Some("/support/template-4.typ")
    );
    assert_eq!(
        body(DocumentKind::SupportDocument, Some(6)),
        Some(("/support/header-5.typ", "/support/template-5.typ", None))
    );
    assert_eq!(body(DocumentKind::SupportDocument, Some(1)), None);
    assert_eq!(
        body(DocumentKind::SupportDocumentAdjustment, None).map(|views| views.1),
        Some("/support-credit-note/template.typ")
    );
    assert_eq!(
        body(DocumentKind::SupportDocumentAdjustment, Some(4)).map(|views| views.1),
        Some("/support-credit-note/template-2.typ")
    );
    assert_eq!(
        body(DocumentKind::SupportDocumentAdjustment, Some(3)).map(|views| views.1),
        Some("/support-credit-note/template-3.typ")
    );
    assert_eq!(body(DocumentKind::SupportDocumentAdjustment, Some(1)), None);
    assert_eq!(
        body(DocumentKind::Event, Some(9)),
        Some(("/event/header.typ", "/event/template.typ", None))
    );
}
