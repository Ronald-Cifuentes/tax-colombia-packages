use std::borrow::Cow;

use roxmltree::{Document, Node};

use crate::signature_error::SignatureError;

#[cfg(test)]
mod tests;

pub(crate) fn parse(text: &str) -> Result<Document<'_>, SignatureError> {
    Document::parse(text).map_err(|error| SignatureError::MalformedXml(error.to_string()))
}

pub(crate) fn qualified_name<'input>(element: Node<'_, 'input>) -> &'input str {
    let tag = &element.document().input_text()[element.range().start + 1..];
    let end = tag
        .find(|character: char| character.is_ascii_whitespace() || matches!(character, '/' | '>'));
    &tag[..end.unwrap_or(tag.len())]
}

pub(crate) fn prefix(qualified_name: &str) -> Option<&str> {
    qualified_name.split_once(':').map(|(prefix, _)| prefix)
}

pub(crate) fn child<'a, 'input>(
    parent: Node<'a, 'input>,
    namespace: &str,
    name: &'static str,
) -> Result<Node<'a, 'input>, SignatureError> {
    parent
        .children()
        .find(|node| node.has_tag_name((namespace, name)))
        .ok_or(SignatureError::MissingElement(name))
}

pub(crate) fn attribute<'a>(
    element: Node<'a, '_>,
    name: &'static str,
) -> Result<&'a str, SignatureError> {
    unqualified_attribute(element, name).ok_or(SignatureError::MissingAttribute(name))
}

pub(crate) fn element_by_id<'a, 'input>(
    document: &'a Document<'input>,
    id: &str,
) -> Result<Node<'a, 'input>, SignatureError> {
    document
        .descendants()
        .find(|node| unqualified_attribute(*node, "Id") == Some(id))
        .ok_or_else(|| SignatureError::UnresolvedReference(id.to_owned()))
}

fn unqualified_attribute<'a>(element: Node<'a, '_>, name: &str) -> Option<&'a str> {
    element
        .attributes()
        .find(|attribute| attribute.namespace().is_none() && attribute.name() == name)
        .map(|attribute| attribute.value())
}

pub(crate) fn append_child(element: Node, content: &str) -> String {
    let source = element.document().input_text();
    let range = element.range();
    let markup = &source[range.clone()];
    if markup.ends_with("/>") {
        let name = qualified_name(element);
        [
            &source[..range.end - 2],
            ">",
            content,
            "</",
            name,
            ">",
            &source[range.end..],
        ]
        .concat()
    } else {
        let end_tag = range.start + markup.rfind("</").unwrap_or_default();
        [&source[..end_tag], content, &source[end_tag..]].concat()
    }
}

pub(crate) fn escape(text: &str) -> Cow<'_, str> {
    if text.contains(['&', '<', '>', '"']) {
        Cow::Owned(
            text.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&quot;"),
        )
    } else {
        Cow::Borrowed(text)
    }
}
