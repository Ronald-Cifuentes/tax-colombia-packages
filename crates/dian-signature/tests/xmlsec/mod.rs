use std::process::Command;

const IDENTIFIERS: [&str; 4] = [
    "--id-attr:Id",
    "http://uri.etsi.org/01903/v1.3.2#:SignedProperties",
    "--id-attr:Id",
    "http://www.w3.org/2000/09/xmldsig#:KeyInfo",
];

pub fn verify(name: &str, xml: &str) -> Result<(), String> {
    let path = std::env::temp_dir().join(format!("xmlsec-{name}-{}.xml", std::process::id()));
    std::fs::write(&path, xml).expect("document written for xmlsec1");
    let output = Command::new("xmlsec1")
        .args(["--verify", "--insecure"])
        .args(IDENTIFIERS)
        .arg(&path)
        .output()
        .expect("xmlsec1 verifies XML signatures");
    std::fs::remove_file(&path).expect("document removed after xmlsec1");
    output
        .status
        .success()
        .then_some(())
        .ok_or_else(|| String::from_utf8_lossy(&output.stderr).into_owned())
}
