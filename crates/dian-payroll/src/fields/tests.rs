use super::*;

#[derive(Debug, Deserialize)]
struct Lists {
    #[serde(default, deserialize_with = "list")]
    items: Vec<u32>,
    #[serde(default, deserialize_with = "single")]
    item: Option<u32>,
}

fn lists(json: &str) -> Result<Lists, serde_json::Error> {
    serde_json::from_str(json)
}

#[test]
fn absent_null_and_empty_lists_mean_no_items() {
    for json in [
        "{}",
        r#"{"items": null, "item": null}"#,
        r#"{"items": [], "item": []}"#,
    ] {
        let parsed = lists(json).expect("lists");
        assert_eq!(parsed.items, Vec::<u32>::new());
        assert_eq!(parsed.item, None);
    }
}

#[test]
fn lists_keep_every_item_and_single_keeps_its_only_item() {
    let parsed = lists(r#"{"items": [1, 2], "item": [3]}"#).expect("lists");
    assert_eq!((parsed.items, parsed.item), (vec![1, 2], Some(3)));
}

#[test]
fn single_rejects_a_second_item_because_the_schema_allows_one_element() {
    let error = lists(r#"{"item": [1, 2]}"#).expect_err("two items");
    assert!(
        error
            .to_string()
            .contains("invalid length 2, expected at most one item")
    );
    assert!(lists(r#"{"item": "x"}"#).is_err());
}
