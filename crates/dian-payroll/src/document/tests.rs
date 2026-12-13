use super::*;

struct Item(Amount);

impl Concept for Item {
    fn fields(&self) -> Vec<Field<'_>> {
        vec![("Pago", Some(amount(self.0)))]
    }
}

impl Valued for Item {
    fn amounts(&self) -> Vec<Amount> {
        vec![self.0]
    }
}

fn number(text: &str) -> Amount {
    text.parse().expect("numeric amount")
}

fn render(body: impl FnOnce(&mut XmlWriter)) -> String {
    XmlWriter::document("Test", &[], body)
}

#[test]
fn documents_declare_the_payroll_namespaces_and_one_empty_extension_for_the_signature() {
    let xml = write_document(ADJUSTMENT, |root| root.leaf("TipoNota", &[], "2"));
    assert_eq!(
        xml,
        concat!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="no"?>"#,
            r#"<NominaIndividualDeAjuste xmlns="dian:gov:co:facturaelectronica:NominaIndividualDeAjuste" "#,
            r#"xmlns:xs="http://www.w3.org/2001/XMLSchema-instance" xmlns:ds="http://www.w3.org/2000/09/xmldsig#" "#,
            r#"xmlns:ext="urn:oasis:names:specification:ubl:schema:xsd:CommonExtensionComponents-2" "#,
            r#"xmlns:xades="http://uri.etsi.org/01903/v1.3.2#" xmlns:xades141="http://uri.etsi.org/01903/v1.4.1#" "#,
            r#"xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" SchemaLocation="" "#,
            r#"xsi:schemaLocation="dian:gov:co:facturaelectronica:NominaIndividualDeAjuste NominaIndividualDeAjusteElectronicaXSD.xsd">"#,
            "<ext:UBLExtensions><ext:UBLExtension><ext:ExtensionContent/></ext:UBLExtension></ext:UBLExtensions>",
            "<TipoNota>2</TipoNota></NominaIndividualDeAjuste>"
        )
    );
}

#[test]
fn the_signature_goes_into_the_only_extension_content() {
    let xml = write_document(INDIVIDUAL, |_| ());
    let document = roxmltree::Document::parse(&xml).expect("well-formed XML");
    let contents: Vec<_> = document
        .descendants()
        .filter(|node| node.has_tag_name("ExtensionContent"))
        .collect();
    assert_eq!(contents.len(), SIGNATURE_EXTENSION_CONTENT + 1);
    assert!(!contents[SIGNATURE_EXTENSION_CONTENT].has_children());
    assert_eq!(
        document.root_element().tag_name().namespace(),
        Some("dian:gov:co:facturaelectronica:NominaIndividual")
    );
}

#[test]
fn only_present_attributes_are_written() {
    let xml = render(|root| {
        write_fields(root, "A", &[("x", Some("1".into())), ("y", None)]);
        write_if_any(root, "B", &[("x", None)]);
        write_if_any(root, "C", &[("x", None), ("y", Some("2".into()))]);
    });
    assert!(xml.ends_with(r#"<Test><A x="1"/><C y="2"/></Test>"#));
}

#[test]
fn groups_values_and_amounts_are_written_only_when_present() {
    let items = [Item(number("1.005")), Item(number("2"))];
    let xml = render(|root| {
        write_group(root, "Items", "Item", &items);
        write_group::<Item>(root, "None", "Item", &[]);
        write_values(root, "Values", "Value", &[number("3")]);
        write_values(root, "Empty", "Value", &[]);
        write_amounts(root, &[("Present", Some(number("4"))), ("Absent", None)]);
    });
    assert!(xml.ends_with(concat!(
        r#"<Test><Items><Item Pago="1.01"/><Item Pago="2.00"/></Items>"#,
        "<Values><Value>3.00</Value></Values><Present>4.00</Present></Test>"
    )));
    assert_eq!(subtotal(&items).fixed(3), "3.005");
}

#[test]
fn texts_lose_line_breaks_like_apidian_templates() {
    assert_eq!(text(&Text("Calle 1|\r\nSur".into())), "Calle 1Sur");
}
