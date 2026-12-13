use dian::catalog;
use dian::extensions::Resolution;
use dian::header::{DocumentError, Issuer, Moment};
use dian::invoice::{Delivery, InvoiceOperation, InvoiceRequest, render_invoice};
use dian::parties::Company;

fn request(type_document_id: u32) -> InvoiceRequest {
    serde_json::from_value(serde_json::json!({
        "number": 1, "type_document_id": type_document_id, "customer": {"identification_number": "1", "name": "A"},
        "legal_monetary_totals": {"line_extension_amount": 0, "tax_exclusive_amount": 0, "tax_inclusive_amount": 0, "payable_amount": 0},
        "invoice_lines": []
    }))
    .expect("request")
}

#[test]
fn only_invoice_templates_are_rendered() {
    let company = Company::default();
    let issuer = Issuer {
        company: &company,
        software_id: "id",
        environment: catalog::type_environments().get(2).expect("environment"),
        currency: catalog::type_currencies().get(35).expect("currency"),
        catalog_url: "url",
    };
    let today = Moment {
        date: "2026-12-11",
        time: "10:00:00",
    };
    for unsupported in [4, 999] {
        let error = render_invoice(
            &request(unsupported),
            InvoiceOperation::Standard,
            &issuer,
            &Resolution::default(),
            today,
        );
        assert_eq!(
            error.err(),
            Some(DocumentError::UnknownDocumentType(unsupported))
        );
    }
}

#[test]
fn delivery_parties_identify_only_natural_persons_in_party_identification() {
    let company = Company::default();
    let issuer = Issuer {
        company: &company,
        software_id: "id",
        environment: catalog::type_environments().get(2).expect("environment"),
        currency: catalog::type_currencies().get(35).expect("currency"),
        catalog_url: "url",
    };
    let mut request = request(1);
    request.delivery = Some(Delivery {
        address: None,
        actual_delivery_date: None,
        municipality_id: None,
        country_id: None,
        language_id: None,
    });
    request.deliveryparty = serde_json::from_str(r#"{"identification_number": "900765432", "name": "TRANSPORTES SAS", "type_organization_id": 1}"#).ok();
    let today = Moment {
        date: "2026-12-11",
        time: "10:00:00",
    };
    let xml = render_invoice(
        &request,
        InvoiceOperation::Standard,
        &issuer,
        &Resolution::default(),
        today,
    )
    .expect("invoice");
    let delivery = &xml[xml.find("<cac:DeliveryParty>").expect("delivery party")..];
    assert!(
        delivery
            .starts_with("<cac:DeliveryParty><cac:PartyName><cbc:Name>TRANSPORTES SAS</cbc:Name>")
    );
    assert!(xml.contains("<cbc:ActualDeliveryDate>2026-12-11</cbc:ActualDeliveryDate>"));
}

#[test]
fn explicit_operation_types_replace_the_default_customization() {
    let company = Company::default();
    let issuer = Issuer {
        company: &company,
        software_id: "id",
        environment: catalog::type_environments().get(2).expect("environment"),
        currency: catalog::type_currencies().get(35).expect("currency"),
        catalog_url: "url",
    };
    let mut request = request(1);
    request.header.type_operation_id = Some(dian::fields::Identifier(13));
    let today = Moment {
        date: "2026-12-11",
        time: "10:00:00",
    };
    let xml = render_invoice(
        &request,
        InvoiceOperation::Mandate,
        &issuer,
        &Resolution::default(),
        today,
    )
    .expect("invoice");
    assert!(xml.contains("<cbc:CustomizationID>01</cbc:CustomizationID>"));
}
