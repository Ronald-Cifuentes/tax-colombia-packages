use std::iter::once;

use roxmltree::{Children, Node, NodeType, PI};

use crate::signature_error::SignatureError;
use crate::xml::{prefix, qualified_name};

#[cfg(test)]
mod tests;

const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";
const DEFAULT_NAMESPACE_TOKEN: &str = "#default";

#[derive(Clone, Copy)]
pub(crate) enum Canonicalization<'a> {
    Inclusive,
    Exclusive(&'a [&'a str]),
}

type Namespace<'a> = (&'a str, &'a str);

struct Attribute<'a> {
    namespace: &'a str,
    name: &'a str,
    qualified_name: &'a str,
    value: &'a str,
}

struct OpenElement<'a, 'input> {
    node: Node<'a, 'input>,
    children: Children<'a, 'input>,
    rendered: Vec<Namespace<'a>>,
}

struct Canonicalizer<'a, 'input, 'list> {
    method: Canonicalization<'list>,
    omitted: Option<Node<'a, 'input>>,
    output: String,
}

pub(crate) fn canonicalize<'a, 'input>(
    apex: Node<'a, 'input>,
    omitted: Option<Node<'a, 'input>>,
    method: Canonicalization<'_>,
) -> Result<String, SignatureError> {
    let mut canonicalizer = Canonicalizer {
        method,
        omitted,
        output: String::new(),
    };
    if apex.is_root() {
        canonicalizer.document(apex)?;
    } else {
        canonicalizer.subtree(apex)?;
    }
    Ok(canonicalizer.output)
}

impl<'a, 'input> Canonicalizer<'a, 'input, '_> {
    fn document(&mut self, root: Node<'a, 'input>) -> Result<(), SignatureError> {
        let mut after_document_element = false;
        for child in root.children() {
            if child.is_element() {
                self.subtree(child)?;
                after_document_element = true;
            } else if let Some(instruction) = child.pi() {
                if after_document_element {
                    self.output.push('\n');
                }
                self.processing_instruction(instruction);
                if !after_document_element {
                    self.output.push('\n');
                }
            }
        }
        Ok(())
    }

    fn subtree(&mut self, apex: Node<'a, 'input>) -> Result<(), SignatureError> {
        let rendered = self.start_tag(apex, &[], true)?;
        let mut open = vec![OpenElement {
            node: apex,
            children: apex.children(),
            rendered,
        }];
        while let Some(element) = open.last_mut() {
            let Some(child) = element.children.next() else {
                self.end_tag(element.node);
                open.pop();
                continue;
            };
            match child.node_type() {
                NodeType::Element if Some(child) != self.omitted => {
                    let rendered = self.start_tag(child, &element.rendered, false)?;
                    open.push(OpenElement {
                        node: child,
                        children: child.children(),
                        rendered,
                    });
                }
                NodeType::Text => escape_text(&mut self.output, child.text().unwrap_or_default()),
                _ => {
                    if let Some(instruction) = child.pi() {
                        self.processing_instruction(instruction);
                    }
                }
            }
        }
        Ok(())
    }

    fn start_tag(
        &mut self,
        element: Node<'a, 'input>,
        rendered_by_ancestors: &[Namespace<'a>],
        apex: bool,
    ) -> Result<Vec<Namespace<'a>>, SignatureError> {
        let name = qualified_name(element);
        let in_scope = in_scope_namespaces(element)?;
        let source = element.document().input_text();
        let mut attributes: Vec<Attribute<'a>> = element
            .attributes()
            .map(|found| attribute(source, found))
            .collect();
        if apex && matches!(self.method, Canonicalization::Inclusive) {
            inherit_xml_attributes(element, &mut attributes);
        }
        attributes.sort_unstable_by(|left, right| {
            (left.namespace, left.name).cmp(&(right.namespace, right.name))
        });
        let mut declarations: Vec<Namespace<'a>> = self
            .candidates(name, &attributes, &in_scope)
            .into_iter()
            .filter(|(prefix, uri)| lookup(rendered_by_ancestors, prefix) != *uri)
            .collect();
        declarations.sort_unstable();
        self.output.push('<');
        self.output.push_str(name);
        for (prefix, uri) in &declarations {
            self.output.push_str(if prefix.is_empty() {
                " xmlns"
            } else {
                " xmlns:"
            });
            self.output.push_str(prefix);
            self.output.push_str("=\"");
            escape_attribute(&mut self.output, uri);
            self.output.push('"');
        }
        for attribute in &attributes {
            self.output.push(' ');
            self.output.push_str(attribute.qualified_name);
            self.output.push_str("=\"");
            escape_attribute(&mut self.output, attribute.value);
            self.output.push('"');
        }
        self.output.push('>');
        let mut rendered: Vec<Namespace<'a>> = rendered_by_ancestors
            .iter()
            .filter(|(prefix, _)| declarations.iter().all(|(declared, _)| declared != prefix))
            .copied()
            .collect();
        rendered.extend(declarations);
        Ok(rendered)
    }

    fn candidates(
        &self,
        name: &str,
        attributes: &[Attribute],
        in_scope: &[Namespace<'a>],
    ) -> Vec<Namespace<'a>> {
        let default = lookup(in_scope, "");
        match self.method {
            Canonicalization::Inclusive => in_scope
                .iter()
                .copied()
                .filter(|(prefix, _)| !prefix.is_empty())
                .chain(once(("", default)))
                .collect(),
            Canonicalization::Exclusive(prefix_list) => {
                let mut prefixes: Vec<&str> = attributes
                    .iter()
                    .filter_map(|attribute| prefix(attribute.qualified_name))
                    .chain(once(prefix(name).unwrap_or_default()))
                    .chain(prefix_list.iter().map(|token| {
                        if *token == DEFAULT_NAMESPACE_TOKEN {
                            ""
                        } else {
                            token
                        }
                    }))
                    .collect();
                prefixes.sort_unstable();
                prefixes.dedup();
                prefixes
                    .into_iter()
                    .filter_map(|prefix| {
                        if prefix.is_empty() {
                            Some(("", default))
                        } else {
                            in_scope
                                .iter()
                                .copied()
                                .find(|(declared, _)| *declared == prefix)
                        }
                    })
                    .collect()
            }
        }
    }

    fn end_tag(&mut self, element: Node) {
        self.output.push_str("</");
        self.output.push_str(qualified_name(element));
        self.output.push('>');
    }

    fn processing_instruction(&mut self, instruction: PI) {
        self.output.push_str("<?");
        self.output.push_str(instruction.target);
        if let Some(value) = instruction.value {
            self.output.push(' ');
            self.output.push_str(value);
        }
        self.output.push_str("?>");
    }
}

fn in_scope_namespaces<'a>(element: Node<'a, '_>) -> Result<Vec<Namespace<'a>>, SignatureError> {
    element
        .namespaces()
        .map(|namespace| {
            let prefix = namespace.name().unwrap_or_default();
            let uri = namespace.uri();
            if (prefix.is_empty() && uri.is_empty()) || is_absolute(uri) {
                Ok((prefix, uri))
            } else {
                Err(SignatureError::RelativeNamespace(uri.to_owned()))
            }
        })
        .collect()
}

fn is_absolute(uri: &str) -> bool {
    uri.split_once(':').is_some_and(|(scheme, _)| {
        scheme.starts_with(|character: char| character.is_ascii_alphabetic())
            && scheme.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '+' | '-' | '.')
            })
    })
}

fn lookup<'a>(namespaces: &[Namespace<'a>], prefix: &str) -> &'a str {
    namespaces
        .iter()
        .find(|(declared, _)| *declared == prefix)
        .map_or("", |(_, uri)| uri)
}

fn attribute<'a, 'input: 'a>(
    source: &'input str,
    attribute: roxmltree::Attribute<'a, 'input>,
) -> Attribute<'a> {
    Attribute {
        namespace: attribute.namespace().unwrap_or_default(),
        name: attribute.name(),
        qualified_name: &source[attribute.range_qname()],
        value: attribute.value(),
    }
}

fn inherit_xml_attributes<'a>(element: Node<'a, '_>, attributes: &mut Vec<Attribute<'a>>) {
    let source = element.document().input_text();
    for ancestor in element.ancestors().skip(1) {
        for inherited in ancestor
            .attributes()
            .filter(|candidate| candidate.namespace() == Some(XML_NAMESPACE))
        {
            if attributes.iter().all(|present| {
                present.namespace != XML_NAMESPACE || present.name != inherited.name()
            }) {
                attributes.push(attribute(source, inherited));
            }
        }
    }
}

fn escape_text(output: &mut String, text: &str) {
    for character in text.chars() {
        match character {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '\r' => output.push_str("&#xD;"),
            other => output.push(other),
        }
    }
}

fn escape_attribute(output: &mut String, value: &str) {
    for character in value.chars() {
        match character {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '"' => output.push_str("&quot;"),
            '\t' => output.push_str("&#x9;"),
            '\n' => output.push_str("&#xA;"),
            '\r' => output.push_str("&#xD;"),
            other => output.push(other),
        }
    }
}
