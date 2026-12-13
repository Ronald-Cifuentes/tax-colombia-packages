use super::*;

#[derive(Debug, Deserialize)]
struct Entries {
    #[serde(deserialize_with = "type_worker")]
    worker: &'static Code,
    #[serde(default, deserialize_with = "optional_type_law_deduction")]
    fund: Option<&'static Rate>,
}

fn entries(json: &str) -> Result<Entries, serde_json::Error> {
    serde_json::from_str(json)
}

fn codes(rows: &'static Catalog<Code>) -> Vec<(u32, &'static str)> {
    rows.iter().map(|row| (row.id, row.code)).collect()
}

fn percentages(rows: &'static Catalog<Rate>) -> Vec<(u32, &'static str, &'static str)> {
    rows.iter()
        .map(|row| (row.id, row.code, row.percentage))
        .collect()
}

#[test]
fn code_catalogs_hold_the_annex_codes_under_the_apidian_ids() {
    assert_eq!(
        codes(payroll_periods()),
        [(1, "1"), (2, "2"), (3, "3"), (4, "4"), (5, "5"), (6, "6")]
    );
    assert_eq!(
        codes(type_contracts()),
        [(1, "1"), (2, "2"), (3, "3"), (4, "4"), (5, "5")]
    );
    assert_eq!(
        codes(type_workers()),
        [
            (1, "01"),
            (2, "02"),
            (3, "04"),
            (4, "12"),
            (5, "18"),
            (6, "19"),
            (7, "21"),
            (8, "22"),
            (9, "23"),
            (10, "30"),
            (11, "31"),
            (12, "47"),
            (13, "51"),
            (14, "54"),
            (15, "56"),
            (16, "58")
        ]
    );
    assert_eq!(codes(sub_type_workers()), [(1, "00"), (2, "01")]);
    assert_eq!(
        codes(payroll_type_document_identifications()),
        [
            (1, "11"),
            (2, "12"),
            (3, "13"),
            (4, "21"),
            (5, "22"),
            (6, "31"),
            (7, "41"),
            (8, "42"),
            (9, "47"),
            (10, "50"),
            (11, "91")
        ]
    );
    assert_eq!(codes(type_disabilities()), [(1, "1"), (2, "2"), (3, "3")]);
    assert_eq!(payroll_periods().get(6).map(|row| row.name), Some("Otro"));
}

#[test]
fn rate_catalogs_hold_their_percentages() {
    assert_eq!(
        percentages(type_overtime_surcharges()),
        [
            (1, "1", "25.00"),
            (2, "2", "75.00"),
            (3, "3", "35.00"),
            (4, "4", "100.00"),
            (5, "5", "75.00"),
            (6, "6", "150.00"),
            (7, "7", "110.00")
        ]
    );
    assert_eq!(
        percentages(type_law_deductions()),
        [
            (1, "1", "4.00"),
            (2, "2", "8.50"),
            (3, "3", "4.00"),
            (4, "4", "0.00"),
            (5, "5", "4.00"),
            (6, "6", "12.00"),
            (7, "7", "4.00"),
            (8, "8", "22.00"),
            (9, "9", "1.00")
        ]
    );
    assert_eq!(
        type_overtime_surcharges().get(7).map(|row| row.name),
        Some("Hora Recargo Nocturno Dominical y Festivos")
    );
}

#[test]
fn malformed_rate_rows_are_rejected_and_skipped_when_loading() {
    assert_eq!(Rate::parse(&["x", "Hora", "1", "25.00"]), None);
    assert_eq!(Rate::parse(&["1", "Hora"]), None);
    let rows: Catalog<Rate> =
        Catalog::load("id\tname\tcode\tpercentage\nbroken\n7\tHora\t7\t110.00\n");
    assert_eq!(
        rows.iter().copied().collect::<Vec<_>>(),
        [Rate {
            id: 7,
            name: "Hora",
            code: "7",
            percentage: "110.00"
        }]
    );
}

#[test]
fn entries_resolve_ids_sent_as_numbers_or_numeric_strings() {
    let parsed = entries(r#"{"worker": "3", "fund": 9}"#).expect("entries");
    assert_eq!(
        (parsed.worker.code, parsed.fund.map(|rate| rate.percentage)),
        ("04", Some("1.00"))
    );
    for json in [r#"{"worker": 1}"#, r#"{"worker": 1, "fund": null}"#] {
        assert_eq!(entries(json).expect("entries without fund").fund, None);
    }
}

#[test]
fn unknown_ids_are_rejected_like_laravel_exists_rules() {
    let unknown_worker = entries(r#"{"worker": 17}"#).expect_err("unknown worker type");
    assert!(
        unknown_worker
            .to_string()
            .contains("'17' is not an id of type_workers")
    );
    let unknown_fund = entries(r#"{"worker": 1, "fund": 10}"#).expect_err("unknown fund");
    assert!(
        unknown_fund
            .to_string()
            .contains("'10' is not an id of type_law_deductions")
    );
    assert!(entries(r#"{"worker": "x"}"#).is_err());
    assert!(entries(r#"{"worker": 1, "fund": "x"}"#).is_err());
}
