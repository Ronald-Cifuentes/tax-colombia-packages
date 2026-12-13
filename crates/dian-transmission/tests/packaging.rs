use std::io::{Cursor, Read};

use base64::{Engine, engine::general_purpose::STANDARD};
use dian_transmission::package;
use zip::{CompressionMethod, ZipArchive};

const XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Invoice>café</Invoice>";

#[test]
fn package_zips_one_deflated_xml_and_encodes_it_in_base64() {
    let zipped = STANDARD
        .decode(package("fv09007654320002600000002.xml", XML).expect("package"))
        .expect("base64 content");
    let mut archive = ZipArchive::new(Cursor::new(zipped)).expect("zip archive");
    assert_eq!(archive.len(), 1);
    let mut entry = archive.by_index(0).expect("xml entry");
    assert_eq!(
        entry.name().expect("utf-8 name"),
        "fv09007654320002600000002.xml"
    );
    assert_eq!(entry.compression(), CompressionMethod::Deflated);
    let mut content = String::new();
    entry.read_to_string(&mut content).expect("xml content");
    assert_eq!(content, XML);
}

#[test]
fn package_is_deterministic() {
    assert_eq!(package("a.xml", XML), package("a.xml", XML));
}

#[test]
fn package_rejects_names_beyond_the_zip_header_limit() {
    let error = package(&"x".repeat(70_000), XML).expect_err("oversized name");
    assert!(
        error
            .to_string()
            .starts_with("ZIP package cannot be written: ")
    );
}
