use super::*;

#[test]
fn errors_describe_the_failure() {
    let messages = [
        DocumentError::UnknownDocumentType(99).to_string(),
        DocumentError::UnknownDiscrepancyResponse(7).to_string(),
        DocumentError::UnknownEvent(8).to_string(),
        DocumentError::UnknownRejection(9).to_string(),
        DocumentError::UnknownEntry("health coverage", 99).to_string(),
        DocumentError::Inconsistent("health users").to_string(),
        DocumentError::Malformed("eof".into()).to_string(),
        DocumentError::Missing("cbc:ID").to_string(),
    ];
    assert_eq!(
        messages,
        [
            "The API does not support the type of document '99'",
            "No query results for the discrepancy response '7'",
            "No query results for the event '8'",
            "No query results for the rejection type '9'",
            "No query results for the health coverage '99'",
            "the health users of the document disagree",
            "the document is not well-formed XML: eof",
            "the document has no cbc:ID",
        ]
    );
}
