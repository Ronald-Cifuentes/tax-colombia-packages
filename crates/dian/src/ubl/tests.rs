use super::*;

fn amount(text: &str) -> Amount {
    text.parse().expect("numeric amount")
}

#[test]
fn single_line_removes_line_breaks_and_pipes_like_apidian() {
    assert_eq!(single_line("a\r\nb|c\nd"), "abcd");
    assert!(matches!(single_line("plain"), Cow::Borrowed("plain")));
}

#[test]
fn fixed_rounds_half_away_from_zero_like_php_number_format() {
    assert_eq!(amount("1.005").fixed(2), "1.01");
    assert_eq!(amount("-1.005").fixed(2), "-1.01");
    assert_eq!(amount("2.5").fixed(0), "3");
    assert_eq!(amount("1000").fixed(2), "1000.00");
    assert_eq!(amount("0.1234565").fixed(6), "0.123457");
}

#[test]
fn fixed_never_renders_negative_zero() {
    assert_eq!(amount("-0.001").fixed(2), "0.00");
}

#[test]
fn parses_scientific_and_padded_numeric_strings() {
    assert_eq!(amount(" 1e3 ").fixed(2), "1000.00");
    assert_eq!(amount("1.5E-1").fixed(2), "0.15");
}

#[test]
fn rejects_non_numeric_text() {
    let error = "abc".parse::<Amount>().expect_err("not numeric");
    assert_eq!(error.to_string(), "'abc' is not a numeric amount");
}

#[test]
fn deserializes_from_json_numbers_and_strings() {
    let parsed: Vec<Amount> =
        serde_json::from_str(r#"[10, -3, 1000.1, "25.50"]"#).expect("amounts");
    let rendered: Vec<String> = parsed.into_iter().map(|value| value.fixed(2)).collect();
    assert_eq!(rendered, ["10.00", "-3.00", "1000.10", "25.50"]);
}

#[test]
fn deserialization_reports_invalid_values() {
    let invalid_text =
        serde_json::from_str::<Amount>(r#""1,5""#).expect_err("comma is not numeric");
    assert!(
        invalid_text
            .to_string()
            .contains("'1,5' is not a numeric amount")
    );
    let invalid_type =
        serde_json::from_str::<Amount>("true").expect_err("booleans are not amounts");
    assert!(
        invalid_type
            .to_string()
            .contains("a number or a numeric string")
    );
}

#[test]
fn sums_and_compares_amounts() {
    let total: Amount = [amount("1.10"), amount("2.20")].into_iter().sum();
    assert_eq!(total.fixed(2), "3.30");
    assert!(Amount::ZERO.is_zero());
    assert!(!total.is_zero());
}

#[test]
fn percent_of_divides_and_scales_by_one_hundred() {
    assert_eq!(
        amount("15")
            .percent_of(amount("150"))
            .map(|value| value.fixed(2)),
        Some("10.00".to_owned())
    );
    assert!(amount("15").percent_of(Amount::ZERO).is_none());
}

#[test]
fn writer_produces_declaration_nested_elements_and_escaped_content() {
    let xml = XmlWriter::document(
        "Invoice",
        &[("xmlns", "urn:test"), ("note", "a\"b<c>&\t\n\r")],
        |root| {
            root.leaf("cbc:ID", &[], "A&B <x> \"q\"\r");
            root.element("cac:Party", &[], |party| {
                party.empty("cbc:Empty", &[("schemeID", "31")]);
            });
        },
    );
    assert_eq!(
        xml,
        concat!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="no"?>"#,
            r#"<Invoice xmlns="urn:test" note="a&quot;b&lt;c&gt;&amp;&#x9;&#xA;&#xD;">"#,
            r#"<cbc:ID>A&amp;B &lt;x&gt; "q"&#xD;</cbc:ID>"#,
            r#"<cac:Party><cbc:Empty schemeID="31"/></cac:Party>"#,
            "</Invoice>"
        )
    );
}

#[test]
fn truthiness_follows_php_rules_for_strings_and_numbers() {
    let parsed: Vec<Amount> =
        serde_json::from_str(r#"["0.00", "0", 0, 0.0, 5, "1"]"#).expect("amounts");
    assert_eq!(
        parsed
            .iter()
            .map(|amount| amount.is_truthy())
            .collect::<Vec<_>>(),
        [true, false, false, false, true, true]
    );
    assert!(!Amount::ZERO.is_truthy());
    assert!((amount("2") + amount("-2")).is_zero());
    assert!(!(amount("2") + amount("-2")).is_truthy());
}

#[test]
fn subtracts_rounds_and_compares_within_a_tolerance() {
    let tolerance = Amount::whole(2);
    assert_eq!(tolerance.fixed(2), "2.00");
    assert_eq!((amount("10.50") - amount("0.25")).fixed(2), "10.25");
    assert_eq!(amount("1.005").rounded(2).fixed(3), "1.010");
    assert!(!amount("-0.004").rounded(2).is_truthy());
    assert!(amount("100.00").within(amount("102.00"), tolerance));
    assert!(amount("102.00").within(amount("100.00"), tolerance));
    assert!(!amount("100.00").within(amount("102.01"), tolerance));
}

#[test]
fn floor_and_checked_division_keep_decimal_precision() {
    assert_eq!(amount("-5.5").floor().fixed(1), "-6.0");
    assert_eq!(amount("117325.99").floor().fixed(2), "117325.00");
    assert_eq!(
        amount("118325.50")
            .divided_by(amount("4000"))
            .map(|ratio| ratio.fixed(6)),
        Some("29.581375".to_owned())
    );
    assert!(amount("1").divided_by(Amount::ZERO).is_none());
}

#[test]
fn amounts_display_and_serialize_with_the_scale_they_were_given() {
    assert_eq!(amount("105000.00").to_string(), "105000.00");
    assert_eq!((amount("1.5") + amount("0.25")).to_string(), "1.75");
    assert_eq!(
        serde_json::to_string(&amount("19.000")).expect("json"),
        r#""19.000""#
    );
}
