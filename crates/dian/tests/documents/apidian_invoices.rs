use dian::extensions::Resolution;
use dian::invoice::{InvoiceOperation, InvoiceRequest, render_invoice};
use dian::unique_code::{Stamp, Stamped, sha384_hex, stamp};

use crate::support::{
    SOFTWARE_ID, SOFTWARE_PIN, SUPPORT_SOFTWARE_ID, SUPPORT_SOFTWARE_PIN, TECHNICAL_KEY,
    TESTING_CATALOG, issuer, moment, normalized, oracle_company, resolution, testing_resolution,
};

macro_rules! fixture {
    ($case:literal, $file:literal) => {
        include_str!(concat!("../fixtures/apidian/", $case, "/", $file))
    };
}

struct Software {
    id: &'static str,
    pin: &'static str,
}

const INVOICING: Software = Software {
    id: SOFTWARE_ID,
    pin: SOFTWARE_PIN,
};
const SUPPORT: Software = Software {
    id: SUPPORT_SOFTWARE_ID,
    pin: SUPPORT_SOFTWARE_PIN,
};

fn assert_parity(
    request: &str,
    expected: &str,
    operation: InvoiceOperation,
    resolution: &Resolution,
    software: &Software,
) -> Stamped {
    let request: InvoiceRequest = serde_json::from_str(request).expect("apidian request");
    let company = oracle_company();
    let rendered = render_invoice(
        &request,
        operation,
        &issuer(&company, software.id, TESTING_CATALOG),
        resolution,
        moment("10:15:30"),
    )
    .expect("supported document");
    assert_eq!(normalized(&rendered), normalized(expected));
    let technical_key = resolution.technical_key.as_deref();
    stamp(
        &rendered,
        &Stamp {
            software_id: software.id,
            software_pin: software.pin,
            technical_key,
        },
    )
    .expect("stamped document")
}

fn assert_code(stamped: &Stamped, code: &str, security_code: &str) {
    assert_eq!(stamped.code, code);
    assert_eq!(
        stamped.qr,
        format!("{TESTING_CATALOG}/document/searchqr?documentkey={code}")
    );
    assert!(stamped.xml.contains(&format!(">{code}</cbc:UUID>")));
    assert!(
        stamped
            .xml
            .contains(&format!(">{security_code}</sts:SoftwareSecurityCode>"))
    );
}

#[test]
fn national_invoice_matches_apidian() {
    let stamped = assert_parity(
        fixture!("invoice-basic", "request.json"),
        fixture!("invoice-basic", "unsigned.xml"),
        InvoiceOperation::Standard,
        &testing_resolution(),
        &INVOICING,
    );
    assert_code(
        &stamped,
        "af8eaffc8985ba3c76ed45c8ca6999b19486b00f191ec9c5fc61293aabb9a9ffd0b213e5c96e3e45542123714ebff359",
        "1e4b7a137d9ea0d0d405617c081f34161a4f0edd318c83d24e7e710aea3fd9e020dad9e0679deb8642b4fbd5280e7ced",
    );
}

#[test]
fn invoice_with_delivery_prepayments_and_establishment_matches_apidian() {
    let stamped = assert_parity(
        fixture!("invoice-delivery", "request.json"),
        fixture!("invoice-delivery", "unsigned.xml"),
        InvoiceOperation::Standard,
        &testing_resolution(),
        &INVOICING,
    );
    assert_code(
        &stamped,
        "25df16c1c2cdf7318c016eba791c73b37171f6ffce071a48149acb8a75d4814791ece204fa8a1a40aa5f90b0ad41796b",
        "a644b3450e180c6193f0908db63c6097942606d78cd03bad5610dc0e5561f49d921d0fcf390c151a13da2d45db193727",
    );
}

#[test]
fn export_invoice_matches_apidian() {
    let stamped = assert_parity(
        fixture!("invoice-export", "request.json"),
        fixture!("invoice-export", "unsigned.xml"),
        InvoiceOperation::Standard,
        &resolution(2, "SETE", Some("18760000002"), (1, 1000)),
        &INVOICING,
    );
    assert_code(
        &stamped,
        "880013825389e5483c12cddb4ec684bc5c44ef25dd81e81555bc11dba4d3dff12ec783d9d3652a1d6f1df17c82617f20",
        "3e05c2dcbc3b8e2ce587a6f419acc0493dbd31e4b2ceda521961e0dd6afdf79754b2fd24ece39feaeb061035d950af75",
    );
}

#[test]
fn contingency_transcription_matches_apidian() {
    let stamped = assert_parity(
        fixture!("invoice-contingency", "request.json"),
        fixture!("invoice-contingency", "unsigned.xml"),
        InvoiceOperation::Standard,
        &resolution(3, "SETC", Some("18760000003"), (1, 1000)),
        &INVOICING,
    );
    assert_code(
        &stamped,
        "074d7506e7ee131bb36ea5b4111a80e677cd3075c1a99890b10d040dca50053fb6335fe36e5a17f4632701c9f905cf2a",
        "50b40befc08e8dfdf3ee9604482d069cbceeb28746c3c0dde927d1247bd26bb4b90ffa8ccd9a895a337a7b53f9fbe84b",
    );
}

#[test]
fn dian_contingency_invoice_matches_apidian_and_keeps_the_cufe_of_the_annex() {
    let stamped = assert_parity(
        fixture!("invoice-contingency-4", "request.json"),
        fixture!("invoice-contingency-4", "unsigned.xml"),
        InvoiceOperation::Standard,
        &resolution(12, "SETF", Some("18760000012"), (1, 1000)),
        &INVOICING,
    );
    let composition = format!(
        "SETF42026-12-1112:30:00-05:00100000.000119000.00040.00030.00119000.00900123456900765432{TECHNICAL_KEY}2"
    );
    assert_code(
        &stamped,
        &sha384_hex(&composition),
        "6115ed00f9b1f106e0274421c88d61ce4866ba7a335bbf46a8ef1285a691a631546981fb180c86fef763180c710a3387",
    );
}

#[test]
fn aiu_invoice_matches_apidian() {
    let stamped = assert_parity(
        fixture!("invoice-aiu", "request.json"),
        fixture!("invoice-aiu", "unsigned.xml"),
        InvoiceOperation::Aiu,
        &testing_resolution(),
        &INVOICING,
    );
    assert_code(
        &stamped,
        "af385ef82ae3b57a917a5fd7a95e337068d72700889c1d9542ccc23466bd11a3a80492f0f4eedb9bf29b12269ebeff5d",
        "f5bb2e40561cbf3a0603e369b40c9b6b269bac4dafab2bf7297706a2cf48e0f1bdcbc33f8683724fc0d32ddc2552022f",
    );
}

#[test]
fn mandate_invoice_matches_apidian() {
    let stamped = assert_parity(
        fixture!("invoice-mandate", "request.json"),
        fixture!("invoice-mandate", "unsigned.xml"),
        InvoiceOperation::Mandate,
        &testing_resolution(),
        &INVOICING,
    );
    assert_code(
        &stamped,
        "6832d85eb87a90880a4d6025d0e4b81c74d73809240252eeb9ffc92c5b8ba25c41091663122fe48f5078a9518366dfce",
        "1879da3a7c88a6420b3f7647074974ace0adef7379f8f05289263f21831ef6351d534cbaa239d4d85f0a63feb256af53",
    );
}

#[test]
fn transport_invoice_matches_apidian() {
    let stamped = assert_parity(
        fixture!("invoice-transport", "request.json"),
        fixture!("invoice-transport", "unsigned.xml"),
        InvoiceOperation::Transport,
        &testing_resolution(),
        &INVOICING,
    );
    assert_code(
        &stamped,
        "91bf7eff4be50c9bef417e7799918c22fd198c05253811709d5fe3cebfaa1544fb5d7fc172abcc16d875b0221650ec0c",
        "c1f1337753238f141816d630a87f88dc0f7d54071b269262c322ac5116285930fd622ea9be3e5aa6ac8b9b32a749527d",
    );
}

#[test]
fn support_document_matches_apidian() {
    let mut support_resolution =
        resolution(11, "SEDS", Some("18760000011"), (984_000_000, 985_000_000));
    support_resolution.technical_key = None;
    let stamped = assert_parity(
        fixture!("support-document", "request.json"),
        fixture!("support-document", "unsigned.xml"),
        InvoiceOperation::Standard,
        &support_resolution,
        &SUPPORT,
    );
    assert_code(
        &stamped,
        "655a91078dc63538eebb43cce6d4cc09fdf90d3fec0062b10f728440625b5c17bfc644c29c5599b8aa0c9b872b83d5f0",
        "272468a457df0c9c681a795c51e469f53c28458c2ad8cb5bd36da0a87c4b3fc9a9a5a63caf24203c9e19ef8574145a7a",
    );
}
