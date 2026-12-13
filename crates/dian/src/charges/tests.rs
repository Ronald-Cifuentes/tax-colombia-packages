use super::*;

#[test]
fn reason_codes_prefer_the_discount_type_then_the_discount() {
    let typed: AllowanceCharge =
        serde_json::from_str(r#"{"type_discount_id": 2, "discount_id": 3}"#).expect("charge");
    assert_eq!(typed.reason_code(false), Some("01"));
    let discount: AllowanceCharge = serde_json::from_str(r#"{"discount_id": 3}"#).expect("charge");
    assert_eq!(
        (discount.reason_code(false), discount.reason_code(true)),
        (Some("02"), Some("00"))
    );
    let charge: AllowanceCharge =
        serde_json::from_str(r#"{"discount_id": 3, "charge_indicator": true}"#).expect("charge");
    assert_eq!(charge.reason_code(false), None);
}

#[test]
fn charges_without_a_discount_have_no_reason_code() {
    assert_eq!(AllowanceCharge::default().reason_code(false), None);
}
