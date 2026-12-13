use dian::notes::{CreditNoteRequest, DebitNoteRequest, render_credit_note, render_debit_note};
use dian::unique_code::{Stamp, stamp};

use crate::support::{
    SOFTWARE_ID, SOFTWARE_PIN, SUPPORT_SOFTWARE_ID, SUPPORT_SOFTWARE_PIN, TESTING_CATALOG, issuer,
    moment, normalized, oracle_company, resolution,
};

#[test]
fn credit_note_matches_apidian() {
    let request: CreditNoteRequest =
        serde_json::from_str(include_str!("../fixtures/apidian/credit-note/request.json"))
            .expect("apidian request");
    let company = oracle_company();
    let rendered = render_credit_note(
        &request,
        &issuer(&company, SOFTWARE_ID, TESTING_CATALOG),
        &resolution(4, "NC", None, (1, 1000)),
        moment("15:00:00"),
    )
    .expect("credit note");
    assert_eq!(
        normalized(&rendered),
        normalized(include_str!("../fixtures/apidian/credit-note/unsigned.xml"))
    );
    let stamped = stamp(
        &rendered,
        &Stamp {
            software_id: SOFTWARE_ID,
            software_pin: SOFTWARE_PIN,
            technical_key: None,
        },
    )
    .expect("stamped");
    assert_eq!(
        stamped.code,
        "51ba666962ce9a18ebd7e7847f947b2112253d08c1922e6686f94779f23fa63e87027950435f1115c00fd2e086253a82"
    );
    assert!(stamped.xml.contains(">5dad51915444712cef693552025325b076f43745ca4460d6b5eed63c032734e2977514da423b651f2eb9c28df659452f<"));
}

#[test]
fn debit_note_matches_apidian() {
    let request: DebitNoteRequest =
        serde_json::from_str(include_str!("../fixtures/apidian/debit-note/request.json"))
            .expect("apidian request");
    let company = oracle_company();
    let rendered = render_debit_note(
        &request,
        &issuer(&company, SOFTWARE_ID, TESTING_CATALOG),
        &resolution(5, "ND", None, (1, 1000)),
        moment("15:30:00"),
    )
    .expect("debit note");
    assert_eq!(
        normalized(&rendered),
        normalized(include_str!("../fixtures/apidian/debit-note/unsigned.xml"))
    );
    let stamped = stamp(
        &rendered,
        &Stamp {
            software_id: SOFTWARE_ID,
            software_pin: SOFTWARE_PIN,
            technical_key: None,
        },
    )
    .expect("stamped");
    assert_eq!(
        stamped.code,
        "10282a6a444ec758a62e745c1442b8531247fea10b38269b1a001e0cbc57e71020969f3a7604372be831eb83811a3f22"
    );
    assert!(stamped.xml.contains(">4c08e083157331587b92f659389eb38bdb63f7d6b8089484e0cad8614fc04811b3e40c7986e6d108706d1be9264e93d7<"));
}

#[test]
fn support_document_adjustment_note_matches_apidian() {
    let request: CreditNoteRequest = serde_json::from_str(include_str!(
        "../fixtures/apidian/sd-credit-note/request.json"
    ))
    .expect("apidian request");
    let company = oracle_company();
    let rendered = render_credit_note(
        &request,
        &issuer(&company, SOFTWARE_ID, TESTING_CATALOG),
        &resolution(13, "NAS", None, (1, 1000)),
        moment("16:30:00"),
    )
    .expect("adjustment note");
    assert_eq!(
        normalized(&rendered),
        normalized(include_str!(
            "../fixtures/apidian/sd-credit-note/unsigned.xml"
        ))
    );
    let software = Stamp {
        software_id: SUPPORT_SOFTWARE_ID,
        software_pin: SUPPORT_SOFTWARE_PIN,
        technical_key: None,
    };
    let stamped = stamp(&rendered, &software).expect("stamped");
    assert_eq!(
        stamped.code,
        "5b1cb98a8b31188ae39d497f4e51568efa9fc35d6b695b86d9649012deae1ba394e61363b8e29ac24d21115ac8300e21"
    );
    assert!(stamped.xml.contains(">dc1ad8dab5832058bdb87f132e7bfe75ef87143f5ff148a584d995b69212e0b7bb3752d1968dee8883cc29a3bf394e65<"));
}
