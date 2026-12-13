use serde_json::json;

use super::*;

fn earnings(reported: &str) -> Earnings {
    serde_json::from_value(json!({
        "worked_days": 30, "salary": "1000000.00", "transportation_allowance": "100000.00", "accrued_total": reported
    }))
    .expect("earnings")
}

fn deductions(reported: &str) -> Deductions {
    serde_json::from_value(json!({
        "eps_type_law_deductions_id": 1, "eps_deduction": "40000.00",
        "pension_type_law_deductions_id": 5, "pension_deduction": "40000.00", "deductions_total": reported
    }))
    .expect("deductions")
}

#[test]
fn totals_that_match_their_concepts_settle_the_voucher() {
    let totals = settle(&earnings("1100000"), &deductions("80000.00")).expect("balanced totals");
    assert_eq!(
        totals,
        Totals {
            earned: "1100000.00".into(),
            deducted: "80000.00".into(),
            paid: "1020000.00".into()
        }
    );
}

#[test]
fn reported_totals_within_the_annex_tolerance_are_kept() {
    let totals = settle(&earnings("1100002.00"), &deductions("79998")).expect("within two pesos");
    assert_eq!(
        (
            totals.earned.as_str(),
            totals.deducted.as_str(),
            totals.paid.as_str()
        ),
        ("1100002.00", "79998.00", "1020004.00")
    );
}

#[test]
fn reported_totals_beyond_the_tolerance_are_rejected() {
    let earned = settle(&earnings("1100002.01"), &deductions("80000"))
        .expect_err("devengados beyond tolerance");
    assert_eq!(
        earned,
        TotalsError {
            element: "DevengadosTotal",
            reported: "1100002.01".into(),
            computed: "1100000.00".into()
        }
    );
    assert_eq!(
        earned.to_string(),
        "DevengadosTotal 1100002.01 differs by more than 2.00 from 1100000.00, the sum of its concepts"
    );
    let deducted = settle(&earnings("1100000"), &deductions("120000"))
        .expect_err("deducciones beyond tolerance");
    assert_eq!(deducted.element, "DeduccionesTotal");
}

#[test]
fn deductions_above_earnings_leave_a_negative_voucher() {
    let day: Earnings = serde_json::from_value(
        json!({"worked_days": 1, "salary": "50000", "accrued_total": "50000"}),
    )
    .expect("earnings");
    assert_eq!(
        settle(&day, &deductions("80000"))
            .expect("balanced totals")
            .paid,
        "-30000.00"
    );
}

#[test]
fn rounding_precedes_the_three_totals() {
    let totals = Totals {
        earned: "10.00".into(),
        deducted: "4.00".into(),
        paid: "6.00".into(),
    };
    let with_rounding = XmlWriter::document("Test", &[], |root| {
        write_totals(root, Some("0.004".parse().expect("amount")), &totals);
    });
    assert!(with_rounding.ends_with(concat!(
        "<Test><Redondeo>0.00</Redondeo><DevengadosTotal>10.00</DevengadosTotal>",
        "<DeduccionesTotal>4.00</DeduccionesTotal><ComprobanteTotal>6.00</ComprobanteTotal></Test>"
    )));
    let without_rounding =
        XmlWriter::document("Test", &[], |root| write_totals(root, None, &totals));
    assert!(without_rounding.contains("<Test><DevengadosTotal>10.00</DevengadosTotal>"));
}
