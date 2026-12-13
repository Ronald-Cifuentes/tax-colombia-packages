use super::SignatureError;

#[test]
fn errors_describe_their_cause() {
    let messages = [
        (
            SignatureError::MalformedXml("bad".to_owned()),
            "malformed XML: bad",
        ),
        (
            SignatureError::RelativeNamespace("a/b".to_owned()),
            "relative namespace URI \"a/b\" cannot be canonicalized",
        ),
        (
            SignatureError::MissingElement("SignedInfo"),
            "missing element SignedInfo",
        ),
        (
            SignatureError::MissingAttribute("URI"),
            "missing attribute URI",
        ),
        (
            SignatureError::UnsupportedAlgorithm("x".to_owned()),
            "unsupported algorithm x",
        ),
        (
            SignatureError::UnresolvedReference("#x".to_owned()),
            "reference \"#x\" does not resolve to an element",
        ),
        (
            SignatureError::DigestMismatch(String::new()),
            "digest of reference \"\" does not match",
        ),
        (
            SignatureError::InvalidBase64("SignatureValue"),
            "element SignatureValue is not valid base64",
        ),
        (
            SignatureError::InvalidCertificate,
            "embedded certificate is not an RSA X.509 certificate",
        ),
        (
            SignatureError::InvalidSignature,
            "signature value does not verify against the embedded certificate",
        ),
        (SignatureError::Signing, "RSA signing failed"),
    ];
    for (error, message) in messages {
        assert_eq!(error.to_string(), message);
    }
}
