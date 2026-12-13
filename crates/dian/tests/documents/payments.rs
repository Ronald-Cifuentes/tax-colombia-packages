use dian::fields::Identifier;
use dian::payments::{PaymentForms, PrepaidIdentity, PrepaidPayment, write_prepaid_payment};
use dian::ubl::XmlWriter;

#[test]
fn payment_forms_accept_one_form_or_a_list() {
    let many: PaymentForms = serde_json::from_str(r#"[{"payment_form_id": 1, "payment_method_id": 10}, {"payment_form_id": 2, "payment_method_id": 47}]"#).expect("forms");
    assert_eq!(many.or_default().len(), 2);
    let one: PaymentForms =
        serde_json::from_str(r#"{"payment_form_id": 2, "payment_method_id": 30}"#).expect("form");
    assert_eq!(one.or_default()[0].payment_method_id, Identifier(30));
    let none = PaymentForms::default().or_default();
    assert_eq!(
        (none[0].payment_form_id, none[0].payment_method_id),
        (Identifier(1), Identifier(10))
    );
}

#[test]
fn prepaid_payments_can_be_identified_by_their_payment_type() {
    let payment: PrepaidPayment = serde_json::from_str(
        r#"{"idpayment": "1", "prepaid_payment_type_id": 2, "paidamount": "5"}"#,
    )
    .expect("payment");
    let xml = XmlWriter::document("Root", &[], |root| {
        write_prepaid_payment(root, "COP", &payment, PrepaidIdentity::SchemeIsPaymentType);
    });
    assert!(xml.contains(r#"<cbc:ID schemeID="02">1</cbc:ID>"#));
}
