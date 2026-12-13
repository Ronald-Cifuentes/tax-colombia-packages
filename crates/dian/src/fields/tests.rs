use super::*;

#[derive(Debug, Deserialize)]
struct Sample {
    text: Text,
    identifier: Identifier,
    flag: Flag,
}

fn sample(json: &str) -> Result<Sample, serde_json::Error> {
    serde_json::from_str(json)
}

#[test]
fn text_accepts_strings_and_numbers_like_laravel_requests() {
    let parsed: Vec<Text> = serde_json::from_str(r#"["ABC", 900123456, -5, 1.5]"#).expect("texts");
    assert_eq!(
        parsed.iter().map(Text::as_str).collect::<Vec<_>>(),
        ["ABC", "900123456", "-5", "1.5"]
    );
    let error = serde_json::from_str::<Text>("true").expect_err("booleans are not text");
    assert!(error.to_string().contains("a string or a number"));
}

#[test]
fn identifier_accepts_integers_and_numeric_strings() {
    let parsed: Vec<Identifier> = serde_json::from_str(r#"[6, " 820 "]"#).expect("identifiers");
    assert_eq!(parsed, [Identifier(6), Identifier(820)]);
    assert!(serde_json::from_str::<Identifier>("-1").is_err());
    assert!(serde_json::from_str::<Identifier>("4294967296").is_err());
    assert!(serde_json::from_str::<Identifier>(r#""x""#).is_err());
    let error =
        serde_json::from_str::<Identifier>("1.5").expect_err("decimals are not identifiers");
    assert!(error.to_string().contains("a positive integer identifier"));
}

#[test]
fn flag_accepts_only_laravel_boolean_values() {
    let parsed: Vec<Flag> =
        serde_json::from_str(r#"[true, false, 1, 0, "1", "0"]"#).expect("flags");
    assert_eq!(
        parsed.iter().map(|flag| flag.0).collect::<Vec<_>>(),
        [true, false, true, false, true, false]
    );
    for invalid in ["2", r#""true""#, r#""yes""#] {
        let error = serde_json::from_str::<Flag>(invalid).expect_err("not a Laravel boolean");
        assert!(error.to_string().contains("true, false, 1, 0"));
    }
}

#[test]
fn fields_compose_inside_request_structures() {
    let parsed = sample(r#"{"text": 31, "identifier": "6", "flag": "1"}"#).expect("sample");
    assert_eq!(
        (parsed.text.0.as_str(), parsed.identifier.0, parsed.flag.0),
        ("31", 6, true)
    );
    assert!(sample(r#"{"text": [], "identifier": 1, "flag": true}"#).is_err());
}
