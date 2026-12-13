use roxmltree::Document;

use super::{Canonicalization, canonicalize};
use crate::signature_error::SignatureError;

macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!("../../tests/fixtures/canonicalization/", $name))
    };
}

const EXCLUSIVE: Canonicalization = Canonicalization::Exclusive(&[]);

fn whole_document(source: &str, method: Canonicalization) -> String {
    let document = Document::parse(source).expect("well-formed fixture");
    canonicalize(document.root(), None, method).expect("canonical form")
}

fn subset(source: &str, id: &str, method: Canonicalization) -> String {
    let document = Document::parse(source).expect("well-formed fixture");
    let apex = document
        .descendants()
        .find(|node| node.attribute("Id") == Some(id))
        .expect("apex element");
    canonicalize(apex, None, method).expect("canonical form")
}

fn failure(source: &str) -> SignatureError {
    let document = Document::parse(source).expect("well-formed input");
    canonicalize(document.root(), None, Canonicalization::Inclusive)
        .expect_err("canonicalization must fail")
}

#[test]
fn namespace_declarations_are_inherited_overridden_and_deduplicated() {
    assert_eq!(
        whole_document(fixture!("namespaces.xml"), Canonicalization::Inclusive),
        fixture!("namespaces.c14n")
    );
    assert_eq!(
        whole_document(fixture!("namespaces.xml"), EXCLUSIVE),
        fixture!("namespaces.exc-c14n")
    );
}

#[test]
fn attributes_are_sorted_by_namespace_uri_then_local_name() {
    assert_eq!(
        whole_document(fixture!("attributes.xml"), Canonicalization::Inclusive),
        fixture!("attributes.c14n")
    );
    assert_eq!(
        whole_document(fixture!("attributes.xml"), EXCLUSIVE),
        fixture!("attributes.exc-c14n")
    );
}

#[test]
fn entity_and_character_references_are_expanded_and_reescaped() {
    assert_eq!(
        whole_document(fixture!("entities.xml"), Canonicalization::Inclusive),
        fixture!("entities.c14n")
    );
    assert_eq!(
        whole_document(fixture!("entities.xml"), EXCLUSIVE),
        fixture!("entities.exc-c14n")
    );
}

#[test]
fn cdata_sections_become_escaped_character_content() {
    assert_eq!(
        whole_document(fixture!("cdata.xml"), Canonicalization::Inclusive),
        fixture!("cdata.c14n")
    );
    assert_eq!(
        whole_document(fixture!("cdata.xml"), EXCLUSIVE),
        fixture!("cdata.exc-c14n")
    );
}

#[test]
fn line_endings_are_normalized_and_carriage_return_references_kept() {
    assert_eq!(
        whole_document(fixture!("line-endings.xml"), Canonicalization::Inclusive),
        fixture!("line-endings.c14n")
    );
    assert_eq!(
        whole_document(fixture!("line-endings.xml"), EXCLUSIVE),
        fixture!("line-endings.exc-c14n")
    );
}

#[test]
fn whitespace_and_processing_instructions_follow_the_document_order_rules() {
    assert_eq!(
        whole_document(fixture!("whitespace.xml"), Canonicalization::Inclusive),
        fixture!("whitespace.c14n")
    );
    assert_eq!(
        whole_document(fixture!("whitespace.xml"), EXCLUSIVE),
        fixture!("whitespace.exc-c14n")
    );
}

#[test]
fn payroll_default_namespace_is_rendered_verbatim() {
    assert_eq!(
        whole_document(
            fixture!("default-namespace.xml"),
            Canonicalization::Inclusive
        ),
        fixture!("default-namespace.c14n")
    );
    assert_eq!(
        whole_document(fixture!("default-namespace.xml"), EXCLUSIVE),
        fixture!("default-namespace.exc-c14n")
    );
}

#[test]
fn comments_are_omitted_everywhere() {
    assert_eq!(
        whole_document(fixture!("comments.xml"), Canonicalization::Inclusive),
        fixture!("comments.c14n")
    );
    assert_eq!(
        whole_document(fixture!("comments.xml"), EXCLUSIVE),
        fixture!("comments.exc-c14n")
    );
}

#[test]
fn inclusive_subsets_render_ancestor_namespaces_and_inherit_xml_attributes() {
    assert_eq!(
        subset(
            fixture!("subset.xml"),
            "target",
            Canonicalization::Inclusive
        ),
        fixture!("subset.target.c14n")
    );
    assert_eq!(
        subset(fixture!("subset.xml"), "deep", Canonicalization::Inclusive),
        fixture!("subset.deep.c14n")
    );
}

#[test]
fn exclusive_subsets_render_only_visibly_utilized_namespaces() {
    assert_eq!(
        subset(fixture!("subset.xml"), "target", EXCLUSIVE),
        fixture!("subset.target.exc-c14n")
    );
}

#[test]
fn exclusive_subsets_render_inclusive_prefix_list_namespaces() {
    assert_eq!(
        subset(
            fixture!("subset.xml"),
            "target",
            Canonicalization::Exclusive(&["#default", "b", "unused", "absent"])
        ),
        fixture!("subset.target.exc-c14n-prefixes")
    );
    assert_eq!(
        subset(
            fixture!("subset.xml"),
            "deep",
            Canonicalization::Exclusive(&["#default", "a"])
        ),
        fixture!("subset.deep.exc-c14n-prefixes")
    );
}

#[test]
fn omitted_element_is_removed_with_its_descendants() {
    let document = Document::parse(fixture!("enveloped.xml")).expect("well-formed fixture");
    let signature = document
        .descendants()
        .find(|node| node.has_tag_name(("http://www.w3.org/2000/09/xmldsig#", "Signature")));
    assert_eq!(
        canonicalize(document.root(), signature, Canonicalization::Inclusive),
        Ok(fixture!("enveloped.c14n").to_owned())
    );
}

#[test]
fn relative_namespace_uris_are_rejected() {
    assert_eq!(
        failure(r#"<a xmlns:r="relative/path"><r:b/></a>"#),
        SignatureError::RelativeNamespace("relative/path".to_owned())
    );
    assert_eq!(
        failure(r#"<a xmlns="1scheme:value"/>"#),
        SignatureError::RelativeNamespace("1scheme:value".to_owned())
    );
    assert_eq!(
        failure(r#"<a xmlns="bad scheme:value"/>"#),
        SignatureError::RelativeNamespace("bad scheme:value".to_owned())
    );
    assert_eq!(
        failure(r#"<a><b><c xmlns:r="nested/relative"/></b></a>"#),
        SignatureError::RelativeNamespace("nested/relative".to_owned())
    );
    assert_eq!(
        failure(r#"<a xmlns:p=""/>"#),
        SignatureError::RelativeNamespace(String::new())
    );
}
