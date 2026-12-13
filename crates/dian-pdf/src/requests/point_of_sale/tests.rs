use dian::header::Moment;
use dian::invoice::InvoiceRequest;
use dian::parties::Company;
use dian::unique_code::Stamped;

use crate::printable_document::{DocumentKind, Resolution};
use crate::requests::{Context, RepresentationRequest, invoice};
use crate::templates::Template;

const REQUEST: &str = include_str!("../../../tests/fixtures/apidian/point-of-sale.json");

#[test]
fn point_of_sale_tickets_carry_the_cash_register_software_and_benefits_of_the_request() {
    let request: InvoiceRequest = serde_json::from_str(REQUEST).expect("pos request");
    let representation: RepresentationRequest =
        serde_json::from_str(REQUEST).expect("representation");
    let company = Company {
        name: "ORACLE TEST SAS".into(),
        identification_number: "900123456".into(),
        ..Company::default()
    };
    let resolution = Resolution {
        prefix: "POS".into(),
        number: "18764000001".into(),
        ..Resolution::default()
    };
    let stamped = Stamped {
        xml: String::new(),
        code: "cude".into(),
        qr: "qr".into(),
    };
    let context = Context {
        company: &company,
        resolution: &resolution,
        stamped: &stamped,
        today: Moment {
            date: "2026-12-11",
            time: "10:15:30",
        },
        template: Template::default(),
        representation: &representation,
    };
    let document = invoice(&request, &context);
    assert_eq!(document.kind, DocumentKind::PointOfSale);
    assert_eq!(
        (
            document.prefix.as_str(),
            document.number.as_str(),
            document.unique_code.as_str()
        ),
        ("POS", "1001", "cude")
    );
    assert_eq!(document.lines.len(), 2);
    let sale = document.point_of_sale.expect("point of sale details");
    let manufacturer = sale.software_manufacturer;
    assert_eq!(manufacturer.name.as_deref(), Some("JUAN PEREZ"));
    assert_eq!(
        manufacturer.business_name.as_deref(),
        Some("SOFTWARE POS SAS")
    );
    assert_eq!(manufacturer.software_name.as_deref(), Some("CAJA RAPIDA"));
    assert_eq!(
        manufacturer.identification_number.as_deref(),
        Some("901234567")
    );
    let register = sale.cash_register;
    let fields = [
        register.plate_number,
        register.location,
        register.cashier,
        register.cash_type,
        register.sales_code,
    ];
    assert_eq!(
        fields.map(Option::unwrap_or_default),
        [
            "CAJA-01",
            "Armenia - Local 4",
            "MARIA GOMEZ",
            "Caja registradora",
            "V-5531"
        ]
        .map(String::from)
    );
    let benefits = sale.buyer_benefits;
    assert_eq!(
        [benefits.code, benefits.name, benefits.points].map(Option::unwrap_or_default),
        ["CLIENTE-77", "CLIENTE DEMO S.A.S.", "125"].map(String::from)
    );
}
