use std::fmt;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignatureError {
    MalformedXml(String),
    RelativeNamespace(String),
    MissingElement(&'static str),
    MissingAttribute(&'static str),
    UnsupportedAlgorithm(String),
    UnresolvedReference(String),
    DigestMismatch(String),
    InvalidBase64(&'static str),
    InvalidCertificate,
    InvalidSignature,
    Signing,
}

impl fmt::Display for SignatureError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MalformedXml(reason) => write!(formatter, "malformed XML: {reason}"),
            Self::RelativeNamespace(uri) => write!(
                formatter,
                "relative namespace URI \"{uri}\" cannot be canonicalized"
            ),
            Self::MissingElement(name) => write!(formatter, "missing element {name}"),
            Self::MissingAttribute(name) => write!(formatter, "missing attribute {name}"),
            Self::UnsupportedAlgorithm(algorithm) => {
                write!(formatter, "unsupported algorithm {algorithm}")
            }
            Self::UnresolvedReference(uri) => write!(
                formatter,
                "reference \"{uri}\" does not resolve to an element"
            ),
            Self::DigestMismatch(uri) => {
                write!(formatter, "digest of reference \"{uri}\" does not match")
            }
            Self::InvalidBase64(name) => write!(formatter, "element {name} is not valid base64"),
            Self::InvalidCertificate => {
                formatter.write_str("embedded certificate is not an RSA X.509 certificate")
            }
            Self::InvalidSignature => formatter
                .write_str("signature value does not verify against the embedded certificate"),
            Self::Signing => formatter.write_str("RSA signing failed"),
        }
    }
}

impl std::error::Error for SignatureError {}
