use roxmltree::Document;

use super::{append_child, attribute, child, element_by_id, escape, parse, prefix, qualified_name};
use crate::signature_error::SignatureError;

#[test]
fn parse_reports_malformed_xml() {
    assert!(
        matches!(parse("<open>"), Err(SignatureError::MalformedXml(reason)) if !reason.is_empty())
    );
}

#[test]
fn qualified_name_keeps_the_source_prefix() {
    let document =
        Document::parse("<p:a xmlns:p='urn:p' xmlns:q='urn:p'><q:b\n/><c x='1'>text</c><d/></p:a>")
            .expect("well-formed input");
    let names: Vec<&str> = document
        .descendants()
        .filter(roxmltree::Node::is_element)
        .map(qualified_name)
        .collect();
    assert_eq!(names, ["p:a", "q:b", "c", "d"]);
}

#[test]
fn prefix_is_the_part_before_the_colon() {
    assert_eq!(prefix("ds:Signature"), Some("ds"));
    assert_eq!(prefix("Invoice"), None);
}

#[test]
fn child_finds_the_first_matching_element() {
    let document = Document::parse("<a xmlns:n='urn:n'><n:b>1</n:b><n:b>2</n:b></a>")
        .expect("well-formed input");
    let root = document.root_element();
    assert_eq!(
        child(root, "urn:n", "b").map(|found| found.text()),
        Ok(Some("1"))
    );
    assert_eq!(
        child(root, "urn:other", "b"),
        Err(SignatureError::MissingElement("b"))
    );
}

#[test]
fn attribute_matches_unqualified_names_only() {
    let document = Document::parse("<a xmlns:q='urn:q' q:URI='#q' URI='#x' q:Algorithm='a'/>")
        .expect("well-formed input");
    let root = document.root_element();
    assert_eq!(attribute(root, "URI"), Ok("#x"));
    assert_eq!(
        attribute(root, "Algorithm"),
        Err(SignatureError::MissingAttribute("Algorithm"))
    );
}

#[test]
fn element_by_id_resolves_unqualified_id_attributes() {
    let document = Document::parse("<a><b Id='first'/><c xmlns:w='urn:w' w:Id='second'/></a>")
        .expect("well-formed input");
    assert_eq!(
        element_by_id(&document, "first").map(|found| found.tag_name().name()),
        Ok("b")
    );
    assert_eq!(
        element_by_id(&document, "second"),
        Err(SignatureError::UnresolvedReference("second".to_owned()))
    );
}

#[test]
fn append_child_expands_self_closing_elements() {
    let source = "<r><p:a xmlns:p='urn:p' x='1' /><b/></r>";
    let document = Document::parse(source).expect("well-formed input");
    let target = document
        .root_element()
        .first_element_child()
        .expect("target element");
    assert_eq!(
        append_child(target, "<c/>"),
        "<r><p:a xmlns:p='urn:p' x='1' ><c/></p:a><b/></r>"
    );
}

#[test]
fn append_child_inserts_before_the_end_tag() {
    let source = "<r><a>\n  <x>t</x>\n</a ></r>";
    let document = Document::parse(source).expect("well-formed input");
    let target = document
        .root_element()
        .first_element_child()
        .expect("target element");
    assert_eq!(
        append_child(target, "<c/>"),
        "<r><a>\n  <x>t</x>\n<c/></a ></r>"
    );
}

#[test]
fn escape_replaces_markup_characters_only_when_present() {
    assert!(matches!(
        escape("plain text"),
        std::borrow::Cow::Borrowed("plain text")
    ));
    assert_eq!(
        escape(r#"a & b < c > d "e""#),
        "a &amp; b &lt; c &gt; d &quot;e&quot;"
    );
}
