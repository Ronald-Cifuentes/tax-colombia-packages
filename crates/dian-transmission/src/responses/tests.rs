use roxmltree::Document;

use super::{ResponseError, boolean, number};

fn contract(
    xml: &str,
    read: impl FnOnce(roxmltree::Node) -> Result<i64, ResponseError>,
) -> Result<i64, ResponseError> {
    let document = Document::parse(xml).expect("well-formed contract");
    read(document.root_element())
}

#[test]
fn booleans_follow_xml_schema_lexical_forms() {
    let read = |xml: &str| contract(xml, |element| boolean(element, "Success").map(i64::from));
    assert_eq!(read("<r><Success> true </Success></r>"), Ok(1));
    assert_eq!(read("<r><Success>1</Success></r>"), Ok(1));
    assert_eq!(read("<r><Success>0</Success></r>"), Ok(0));
    assert_eq!(read("<r/>"), Ok(0));
    assert_eq!(
        read("<r><Success>yes</Success></r>"),
        Err(ResponseError::InvalidValue {
            element: "Success",
            value: "yes".to_owned()
        })
    );
}

#[test]
fn numbers_default_to_zero_and_reject_invalid_values() {
    let read = |xml: &str| contract(xml, |element| number(element, "FromNumber"));
    assert_eq!(
        read("<r><FromNumber> 990000000 </FromNumber></r>"),
        Ok(990_000_000)
    );
    assert_eq!(
        read(
            "<r xmlns:i='http://www.w3.org/2001/XMLSchema-instance'><FromNumber i:nil='true'/></r>"
        ),
        Ok(0)
    );
    assert_eq!(
        read("<r><FromNumber>uno</FromNumber></r>"),
        Err(ResponseError::InvalidValue {
            element: "FromNumber",
            value: "uno".to_owned()
        })
    );
}

#[test]
fn errors_describe_their_cause() {
    let messages = [
        (
            ResponseError::MalformedXml("unexpected end".to_owned()),
            "malformed SOAP response: unexpected end",
        ),
        (
            ResponseError::MissingElement("Body"),
            "SOAP response lacks Body",
        ),
        (
            ResponseError::Fault {
                code: "s:Sender".to_owned(),
                subcode: Some("a:InvalidSecurity".to_owned()),
                reason: "An error occurred".to_owned(),
            },
            "SOAP fault s:Sender a:InvalidSecurity: An error occurred",
        ),
        (
            ResponseError::InvalidValue {
                element: "IsValid",
                value: "maybe".to_owned(),
            },
            "element IsValid has the invalid value \"maybe\"",
        ),
    ];
    for (error, message) in messages {
        assert_eq!(error.to_string(), message);
    }
}
