use super::*;

struct Example<'a> {
    root: &'a str,
    algorithm: &'a str,
    number: &'a str,
    date: &'a str,
    time: &'a str,
    totals: (&'a str, &'a str, &'a str),
    taxes: &'a [(&'a str, &'a str)],
    parties: (&'a str, &'a str),
    environment: &'a str,
}

fn document(example: &Example) -> String {
    let taxes = example
        .taxes
        .iter()
        .map(|(code, amount)| {
            [
                "<cac:TaxTotal><cbc:TaxAmount>",
                amount,
                "</cbc:TaxAmount><cac:TaxSubtotal><cac:TaxCategory><cac:TaxScheme><cbc:ID>",
                code,
                "</cbc:ID></cac:TaxScheme></cac:TaxCategory></cac:TaxSubtotal></cac:TaxTotal>",
            ]
            .concat()
        })
        .collect::<String>();
    let party = |node: &str, id: &str| {
        format!(
            "<cac:{node}><cac:Party><cac:PartyTaxScheme><cbc:CompanyID>{id}</cbc:CompanyID></cac:PartyTaxScheme></cac:Party></cac:{node}>"
        )
    };
    let (node, line_extension, payable) = example.totals;
    format!(
        r#"<{root} xmlns:cac="{CAC}" xmlns:cbc="{CBC}" xmlns:sts="urn:sts"><sts:SoftwareSecurityCode/><sts:QRCode>key={CODE_PLACEHOLDER}</sts:QRCode><cbc:ProfileExecutionID>{environment}</cbc:ProfileExecutionID><cbc:ID>{number}</cbc:ID><cbc:UUID schemeName="{algorithm}"/><cbc:IssueDate>{date}</cbc:IssueDate><cbc:IssueTime>{time}</cbc:IssueTime>{supplier}{customer}{taxes}<cac:{node}><cbc:LineExtensionAmount>{line_extension}</cbc:LineExtensionAmount><cbc:PayableAmount>{payable}</cbc:PayableAmount></cac:{node}></{root}>"#,
        root = example.root,
        environment = example.environment,
        number = example.number,
        algorithm = example.algorithm,
        date = example.date,
        time = example.time,
        supplier = party("AccountingSupplierParty", example.parties.0),
        customer = party("AccountingCustomerParty", example.parties.1),
    )
}

fn code(
    example: &Example,
    pin: &str,
    technical_key: Option<&str>,
) -> Result<Stamped, DocumentError> {
    stamp(
        &document(example),
        &Stamp {
            software_id: "software",
            software_pin: pin,
            technical_key,
        },
    )
}

#[test]
fn sha384_matches_the_cufe_example_of_the_dian_annex() {
    let composition = "3232000001292019-01-1610:53:10-05:001500000.0001285000.00040.00030.001785000.00700085371800199436693ff6f2a553c3646a063436fd4dd9ded03114711";
    assert_eq!(
        sha384_hex(composition),
        "8bb918b19ba22a694f1da11c643b5e9de39adf60311cf179179e9b33381030bcd4c3c3f156c506ed5908f9276f5bd9b4"
    );
}

#[test]
fn invoices_hash_the_technical_key_as_in_the_cufe_example_of_the_annex() {
    let example = Example {
        root: "Invoice",
        algorithm: "CUFE-SHA384",
        number: "323200000129",
        date: "2019-01-16",
        time: "10:53:10-05:00",
        totals: ("LegalMonetaryTotal", "1500000.00", "1785000.00"),
        taxes: &[("01", "285000.00")],
        parties: ("700085371", "800199436"),
        environment: "1",
    };
    let stamped = code(
        &example,
        "pin",
        Some("693ff6f2a553c3646a063436fd4dd9ded0311471"),
    )
    .expect("stamped");
    let expected = "8bb918b19ba22a694f1da11c643b5e9de39adf60311cf179179e9b33381030bcd4c3c3f156c506ed5908f9276f5bd9b4";
    assert_eq!(stamped.code, expected);
    assert_eq!(stamped.qr, format!("key={expected}"));
    assert!(stamped.xml.contains(&format!(
        ">{}</sts:SoftwareSecurityCode>",
        sha384_hex("softwarepin323200000129")
    )));
    assert_eq!(
        code(&example, "pin", None).err(),
        Some(DocumentError::Missing("technical key"))
    );
}

#[test]
fn contingency_transcriptions_hash_the_software_pin_as_in_the_annex() {
    let example = Example {
        root: "Invoice",
        algorithm: "CUDE-SHA384",
        number: "8110007871",
        date: "2019-02-20",
        time: "16:46:55-05:00",
        totals: ("LegalMonetaryTotal", "235.28", "262.56"),
        taxes: &[("01", "19.00"), ("03", "8.28")],
        parties: ("900373076", "8355990"),
        environment: "2",
    };
    assert_eq!(
        code(&example, "12345", None).expect("stamped").code,
        "955327eb55f8bdf16d069358a063d87e1577a292cb088ec186ed60bbc38e750b7b3980659b278ead789b95f9c51a9ef7"
    );
}

#[test]
fn credit_notes_reproduce_the_cude_example_of_the_annex() {
    let credit = Example {
        root: "CreditNote",
        algorithm: "CUDE-SHA384",
        number: "8110007871",
        date: "2019-01-12",
        time: "07:00:00-05:00",
        totals: ("LegalMonetaryTotal", "5000.00", "5950.00"),
        taxes: &[("01", "950.00")],
        parties: ("900373076", "8355990"),
        environment: "1",
    };
    assert_eq!(
        code(&credit, "12301", None).expect("stamped").code,
        "907e4444decc9e59c160a2fb3b6659b33dc5b632a5008922b9a62f83f757b1c448e47f5867f2b50dbdb96f48c7681168"
    );
}

#[test]
fn debit_notes_reproduce_the_composition_of_the_annex_example_whose_printed_hash_is_inconsistent() {
    let debit = Example {
        root: "DebitNote",
        algorithm: "CUDE-SHA384",
        number: "ND1001",
        date: "2019-01-18",
        time: "10:58:00-05:00",
        totals: ("RequestedMonetaryTotal", "30000.00", "32400.00"),
        taxes: &[("04", "2400.00")],
        parties: ("900197264", "10254102"),
        environment: "2",
    };
    let annex_composition = "ND10012019-01-1810:58:00-05:0030000.00010.00042400.00030.0032400.0090019726410254102102012";
    let stamped = code(&debit, "10201", None).expect("stamped");
    assert_eq!(stamped.code, sha384_hex(annex_composition));
    assert_ne!(
        stamped.code,
        "b9483dc2a17167feedf37b6bd67c4204e7b601933e0e389cffbd545e4d0ec370b403cbb41ff656776cb6cb5d8348ecd4"
    );
}

#[test]
fn support_documents_reproduce_the_cuds_example_of_the_annex() {
    let example = Example {
        root: "Invoice",
        algorithm: "CUDS-SHA384",
        number: "0000000001",
        date: "2020-10-24",
        time: "14:04:35-05:00",
        totals: ("LegalMonetaryTotal", "15000.00", "16350.00"),
        taxes: &[("01", "19.00")],
        parties: ("900373076", "8355990"),
        environment: "1",
    };
    assert_eq!(
        code(&example, "12345", Some("ignored"))
            .expect("stamped")
            .code,
        "bf4bb6920d5054ac065ddb7e6df0398e63e3ba2ff29cb341edd7d46ee8f2ea1802f84aaca91a19a24623e5e3baff3a71"
    );
}

fn event_document() -> String {
    format!(
        r#"<ApplicationResponse xmlns="{APPLICATION_RESPONSE}" xmlns:cac="{CAC}" xmlns:cbc="{CBC}" xmlns:sts="urn:sts"><sts:SoftwareSecurityCode/><sts:QRCode>key={CODE_PLACEHOLDER}</sts:QRCode><cbc:ID>1</cbc:ID><cbc:UUID/><cbc:IssueDate>2019-04-30</cbc:IssueDate><cbc:IssueTime>19:48:50-05:00</cbc:IssueTime><cac:SenderParty><cac:PartyTaxScheme><cbc:CompanyID>99998888</cbc:CompanyID></cac:PartyTaxScheme></cac:SenderParty><cac:ReceiverParty><cac:PartyTaxScheme><cbc:CompanyID>800197268</cbc:CompanyID></cac:PartyTaxScheme></cac:ReceiverParty><cac:DocumentResponse><cac:Response><cbc:ResponseCode>030</cbc:ResponseCode></cac:Response><cac:DocumentReference><cbc:ID>FE123</cbc:ID><cbc:UUID>invoice-cufe</cbc:UUID><cbc:DocumentTypeCode>01</cbc:DocumentTypeCode></cac:DocumentReference></cac:DocumentResponse></ApplicationResponse>"#
    )
}

#[test]
fn application_responses_reproduce_the_event_cude_example_and_point_the_qr_to_the_referenced_document()
 {
    let xml = event_document();
    let stamped = stamp(
        &xml,
        &Stamp {
            software_id: "software",
            software_pin: "11111",
            technical_key: None,
        },
    )
    .expect("stamped");
    assert_eq!(
        stamped.code,
        "0d91ba25b01f5e7dbda870a11b274501d3a62a73e91932c473c86c93f12a142a2ac45876efcde3e679024a01c0be41f9"
    );
    assert_eq!(stamped.qr, "key=invoice-cufe");
}

#[test]
fn documents_that_cannot_be_stamped_are_rejected() {
    let stamp_of = |xml: &str| {
        stamp(
            xml,
            &Stamp {
                software_id: "software",
                software_pin: "1",
                technical_key: None,
            },
        )
        .err()
    };
    assert!(matches!(
        stamp_of("<Invoice>"),
        Some(DocumentError::Malformed(_))
    ));
    assert_eq!(
        stamp_of("<Invoice/>"),
        Some(DocumentError::Missing("cbc:ID"))
    );
    let example = Example {
        root: "Invoice",
        algorithm: "CUDE-SHA384",
        number: "1",
        date: "d",
        time: "t",
        totals: ("LegalMonetaryTotal", "1", "1"),
        taxes: &[],
        parties: ("1", "2"),
        environment: "2",
    };
    let without_security_code = document(&example).replace("<sts:SoftwareSecurityCode/>", "");
    assert_eq!(
        stamp_of(&without_security_code),
        Some(DocumentError::Missing("an empty element to stamp"))
    );
    let unclosed = document(&example)
        .replace("<sts:SoftwareSecurityCode/>", "<sts:SoftwareSecurityCode>")
        .replace("</sts:QRCode>", "</sts:QRCode></sts:SoftwareSecurityCode>");
    assert_eq!(
        stamp_of(&unclosed),
        Some(DocumentError::Missing("an empty element to stamp"))
    );
}

#[test]
fn every_element_of_the_composition_is_required() {
    let stamp_of = |xml: &str| {
        stamp(
            xml,
            &Stamp {
                software_id: "software",
                software_pin: "1",
                technical_key: None,
            },
        )
        .err()
    };
    let example = Example {
        root: "Invoice",
        algorithm: "CUDE-SHA384",
        number: "1",
        date: "d",
        time: "t",
        totals: ("LegalMonetaryTotal", "1", "1"),
        taxes: &[],
        parties: ("1", "2"),
        environment: "2",
    };
    let invoice = document(&example);
    let event = event_document();
    let cases = [
        (
            &invoice,
            "<cbc:IssueDate>d</cbc:IssueDate>",
            "cbc:IssueDate",
        ),
        (
            &invoice,
            "<cbc:IssueTime>t</cbc:IssueTime>",
            "cbc:IssueTime",
        ),
        (
            &invoice,
            "<cbc:LineExtensionAmount>1</cbc:LineExtensionAmount>",
            "LineExtensionAmount",
        ),
        (
            &invoice,
            "<cbc:PayableAmount>1</cbc:PayableAmount>",
            "PayableAmount",
        ),
        (
            &invoice,
            "<cbc:CompanyID>1</cbc:CompanyID>",
            "supplier CompanyID",
        ),
        (
            &invoice,
            "<cbc:CompanyID>2</cbc:CompanyID>",
            "customer CompanyID",
        ),
        (
            &invoice,
            "<cbc:ProfileExecutionID>2</cbc:ProfileExecutionID>",
            "cbc:ProfileExecutionID",
        ),
        (
            &invoice,
            r#"<cbc:UUID schemeName="CUDE-SHA384"/>"#,
            "an empty element to stamp",
        ),
        (
            &event,
            "<cbc:CompanyID>99998888</cbc:CompanyID>",
            "SenderParty CompanyID",
        ),
        (
            &event,
            "<cbc:CompanyID>800197268</cbc:CompanyID>",
            "ReceiverParty CompanyID",
        ),
        (
            &event,
            "<cbc:ResponseCode>030</cbc:ResponseCode>",
            "cbc:ResponseCode",
        ),
        (&event, "<cbc:ID>FE123</cbc:ID>", "DocumentReference cbc:ID"),
        (
            &event,
            "<cbc:DocumentTypeCode>01</cbc:DocumentTypeCode>",
            "cbc:DocumentTypeCode",
        ),
        (
            &event,
            "<cbc:UUID>invoice-cufe</cbc:UUID>",
            "DocumentReference cbc:UUID",
        ),
    ];
    for (xml, element, label) in cases {
        assert!(xml.contains(element), "{element}");
        assert_eq!(
            stamp_of(&xml.replace(element, "")),
            Some(DocumentError::Missing(label))
        );
    }
}

fn radian_event(response_code: &str, sender: &str, reference: &str) -> String {
    format!(
        r#"<ApplicationResponse xmlns="{APPLICATION_RESPONSE}" xmlns:cac="{CAC}" xmlns:cbc="{CBC}" xmlns:sts="urn:sts"><sts:SoftwareSecurityCode/><sts:QRCode>key={CODE_PLACEHOLDER}</sts:QRCode><cbc:ID>1</cbc:ID><cbc:UUID/><cbc:IssueDate>2019-04-30</cbc:IssueDate><cbc:IssueTime>19:48:50-05:00</cbc:IssueTime>{sender}<cac:ReceiverParty><cac:PartyTaxScheme><cbc:CompanyID>800197268</cbc:CompanyID></cac:PartyTaxScheme></cac:ReceiverParty><cac:DocumentResponse><cac:Response>{response_code}</cac:Response><cac:DocumentReference>{reference}</cac:DocumentReference></cac:DocumentResponse></ApplicationResponse>"#
    )
}

fn stamped_event(xml: &str) -> Stamped {
    stamp(
        xml,
        &Stamp {
            software_id: "software",
            software_pin: "11111",
            technical_key: None,
        },
    )
    .expect("stamped")
}

const ANNEX_SENDER: &str = "<cac:SenderParty><cac:PartyTaxScheme><cbc:CompanyID>99998888</cbc:CompanyID></cac:PartyTaxScheme></cac:SenderParty>";
const ANNEX_REFERENCE: &str = "<cbc:ID>FE123</cbc:ID><cbc:UUID>invoice-cufe</cbc:UUID><cbc:DocumentTypeCode>01</cbc:DocumentTypeCode>";

#[test]
fn blank_endorsements_drop_the_sender_and_insert_the_endorsement_type_as_in_the_annex() {
    assert_eq!(
        sha384_hex("12019-04-3019:48:50-05:008001972680302FE1230111111"),
        "314ca930d7b4be11c610bb7a398b94e8ef1e03d39e2394248275816814864d282fb9caa2ed9e2dfe5b711085c9fb1e03"
    );
    for code in ["037", "038", "039"] {
        let response = format!(r#"<cbc:ResponseCode listID="2">{code}</cbc:ResponseCode>"#);
        let stamped = stamped_event(&radian_event(&response, "", ANNEX_REFERENCE));
        assert_eq!(
            stamped.code,
            sha384_hex(&format!(
                "12019-04-3019:48:50-05:00800197268{code}2FE1230111111"
            ))
        );
        assert_eq!(stamped.qr, "key=invoice-cufe");
    }
}

#[test]
fn complete_endorsements_and_other_second_lists_keep_the_standard_composition() {
    for (list, code) in [("1", "037"), ("2", "047"), ("2", "045")] {
        let response = format!(r#"<cbc:ResponseCode listID="{list}">{code}</cbc:ResponseCode>"#);
        let stamped = stamped_event(&radian_event(&response, ANNEX_SENDER, ANNEX_REFERENCE));
        assert_eq!(
            stamped.code,
            sha384_hex(&format!(
                "12019-04-3019:48:50-05:0099998888800197268{code}FE1230111111"
            ))
        );
    }
}

#[test]
fn mandates_over_every_invoice_use_the_constant_reference_of_the_annex_example() {
    let response = r#"<cbc:ResponseCode listID="3">030</cbc:ResponseCode>"#;
    let stamped = stamped_event(&radian_event(response, ANNEX_SENDER, "<cbc:ID>1</cbc:ID>"));
    let annex_code = "3a386d6eb39ad711932af8ab1b3e318fadf1f39dea97d0ab8ababc8cb6fff5f3b91ee11b0a3a898b3ac3a0a908bcfdf9";
    assert_eq!(stamped.code, annex_code);
    assert_eq!(stamped.qr, format!("key={annex_code}"));
}
