use super::*;

fn party(name: &str, dv: Option<&str>) -> Party {
    Company {
        name: name.into(),
        identification_number: "900123456".into(),
        dv: dv.map(Into::into),
        type_document_identification_id: 6,
        type_organization_id: 1,
        type_regime_id: 1,
        type_liability_id: 14,
        municipality_id: 820,
        country_id: 46,
        language_id: 79,
        tax_id: 1,
        address: "CALLE 1 # 2-3".into(),
        ..Company::default()
    }
    .party()
}

fn written(name: &str) -> Vec<(&'static str, String)> {
    names(name)
        .into_iter()
        .map(|(key, value)| (key, value.unwrap_or_default().into_owned()))
        .collect()
}

fn render(body: impl FnOnce(&mut XmlWriter)) -> String {
    XmlWriter::document("Test", &[], body)
}

#[test]
fn names_split_the_registered_name_like_apidian() {
    assert_eq!(written("ACME"), Vec::<(&str, String)>::new());
    assert_eq!(
        written("Torre Software"),
        [
            ("PrimerApellido", "SOFTWARE".into()),
            ("PrimerNombre", "TORRE".into())
        ]
    );
    assert_eq!(
        written("ORACLE TEST SAS"),
        [
            ("PrimerApellido", "TEST".into()),
            ("SegundoApellido", "SAS".into()),
            ("PrimerNombre", "ORACLE".into())
        ]
    );
    assert_eq!(
        written("Maria de la Cruz Gomez Perez"),
        [
            ("PrimerApellido", "GOMEZ".into()),
            ("SegundoApellido", "PEREZ".into()),
            ("PrimerNombre", "MARIA".into()),
            ("OtrosNombres", "DE_LA_CRUZ".into()),
        ]
    );
    assert_eq!(
        written("Juan de Dios"),
        [
            ("PrimerApellido", "DE_DIOS".into()),
            ("PrimerNombre", "JUAN".into())
        ]
    );
}

#[test]
fn names_uppercase_only_ascii_letters_like_php_strtoupper() {
    assert_eq!(
        written("josé pérez"),
        [
            ("PrimerApellido", "PéREZ".into()),
            ("PrimerNombre", "JOSé".into())
        ]
    );
}

#[test]
fn employer_provider_and_generation_place_come_from_the_company() {
    let company = party("Torre Software", Some("8"));
    let xml = render(|root| {
        write_generation_place(root, &company);
        write_provider(root, &company, "software-id", "security-code");
        write_employer(root, &company);
    });
    assert!(xml.ends_with(concat!(
        r#"<Test><LugarGeneracionXML Pais="CO" DepartamentoEstado="63" MunicipioCiudad="63001" Idioma="es"/>"#,
        r#"<ProveedorXML RazonSocial="Torre Software" PrimerApellido="SOFTWARE" PrimerNombre="TORRE" NIT="900123456" DV="8" "#,
        r#"SoftwareID="software-id" SoftwareSC="security-code"/>"#,
        r#"<Empleador RazonSocial="Torre Software" PrimerApellido="SOFTWARE" PrimerNombre="TORRE" NIT="900123456" DV="8" "#,
        r#"Pais="CO" DepartamentoEstado="63" MunicipioCiudad="63001" Direccion="CALLE 1 # 2-3"/></Test>"#
    )));
}

#[test]
fn a_missing_check_digit_is_written_empty_like_apidian() {
    let xml = render(|root| write_employer(root, &party("ACME", None)));
    assert!(xml.contains(r#"<Empleador RazonSocial="ACME" NIT="900123456" DV="" Pais="CO""#));
}
