use dian::events::{EventRequest, ReceivedInvoice, render_event};
use dian::unique_code::{Stamp, stamp};

use crate::support::{
    PRODUCTION_CATALOG, SOFTWARE_ID, SOFTWARE_PIN, issuer, moment, normalized, oracle_company,
};

struct Expected {
    time: &'static str,
    cude: &'static str,
    security_code: &'static str,
}

fn assert_parity(request: &str, attached_document: &str, unsigned: &str, expected: &Expected) {
    let request: EventRequest = serde_json::from_str(request).expect("apidian request");
    let invoice =
        ReceivedInvoice::from_attached_document(attached_document).expect("received invoice");
    let company = oracle_company();
    let rendered = render_event(
        &request,
        &invoice,
        &issuer(&company, SOFTWARE_ID, PRODUCTION_CATALOG),
        moment(expected.time),
    )
    .expect("event");
    assert_eq!(normalized(&rendered), normalized(unsigned));
    let stamped = stamp(
        &rendered,
        &Stamp {
            software_id: SOFTWARE_ID,
            software_pin: SOFTWARE_PIN,
            technical_key: None,
        },
    )
    .expect("stamped");
    assert_eq!(stamped.code, expected.cude);
    assert_eq!(
        stamped.qr,
        format!(
            "{PRODUCTION_CATALOG}/document/searchqr?documentkey={}",
            invoice.uuid
        )
    );
    assert!(stamped.xml.contains(&format!(
        ">{}</sts:SoftwareSecurityCode>",
        expected.security_code
    )));
}

#[test]
fn receipt_acknowledgement_matches_apidian() {
    assert_parity(
        include_str!("../fixtures/apidian/event-030/request.json"),
        include_str!("../fixtures/apidian/event-030/attached-document.xml"),
        include_str!("../fixtures/apidian/event-030/unsigned.xml"),
        &Expected {
            time: "12:32:20",
            cude: "a0c10e68e8182d13608370d1bbb798bd7dc8351c174c5fa9fb0bd1d59a9211996b44e7b3f5271c5531a593befe4c6b4e",
            security_code: "cae4336de57f4d9192e80f12b3059e82a21f28343df5ea280b6105181e6f6742f13b15e00a3f9686a4777e464a92b713",
        },
    );
}

#[test]
fn claim_with_rejection_reason_matches_apidian() {
    assert_parity(
        include_str!("../fixtures/apidian/event-031/request.json"),
        include_str!("../fixtures/apidian/event-031/attached-document.xml"),
        include_str!("../fixtures/apidian/event-031/unsigned.xml"),
        &Expected {
            time: "12:32:21",
            cude: "e9a3e0b8de3c992a3aa70bb0ebda5fa1804daad28ec76274b0101dd4e725d590f408403c6a8b692b09ccb114213a9cdd",
            security_code: "585d3ea201106d9f7f4f62e368c3c8794a7dfc897f30972037cee1a4b5457f9886208d76969bbf2ea2046d289e5cd22a",
        },
    );
}

#[test]
fn goods_receipt_with_issuer_party_matches_apidian() {
    assert_parity(
        include_str!("../fixtures/apidian/event-032/request.json"),
        include_str!("../fixtures/apidian/event-032/attached-document.xml"),
        include_str!("../fixtures/apidian/event-032/unsigned.xml"),
        &Expected {
            time: "12:32:22",
            cude: "4106b80f2a90fd6b1b616d1a8631b7f3da5cb9ba428bcb9f114d7e9c268c2833c7e499850090b7f446c92d9e02c17e4e",
            security_code: "2b8ace463f203be47ffa9487fdde5de149684832869f610102abf561600d7c20e97531dff0a9c1780b5a815fc435604e",
        },
    );
}

#[test]
fn express_acceptance_matches_apidian() {
    assert_parity(
        include_str!("../fixtures/apidian/event-033/request.json"),
        include_str!("../fixtures/apidian/event-033/attached-document.xml"),
        include_str!("../fixtures/apidian/event-033/unsigned.xml"),
        &Expected {
            time: "12:32:23",
            cude: "93bf242257fd86a2e143dd08deb0273a58e5f10dc576477e9c028cb7960e55a256a85bfb1faf1b9973fbc145a890c9a5",
            security_code: "9cf5d5ee04aff3d81c6d4ef05c846015ffdd7be91a3659b3acc163892980f3ae0fc57aab6be42519f385d99b7239d866",
        },
    );
}

#[test]
fn tacit_acceptance_matches_apidian() {
    assert_parity(
        include_str!("../fixtures/apidian/event-034/request.json"),
        include_str!("../fixtures/apidian/event-034/attached-document.xml"),
        include_str!("../fixtures/apidian/event-034/unsigned.xml"),
        &Expected {
            time: "12:32:40",
            cude: "86376c22e5b868dadd25251beb80d9051efc81ab069fa985c1e77960524e8a191f866dc0d3bd37653f8ed1e5347ec2eb",
            security_code: "f3b393fdebaf3a457e3c44e90827c8f31dd5e9c235b4096b8b3a278382dae05f2fc50651543336d63116a927cf5559eb",
        },
    );
}
