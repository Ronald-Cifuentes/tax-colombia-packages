use super::*;

#[test]
fn cune_hashes_the_annex_fields_in_the_annex_order() {
    let composition = Composition {
        number: "N00001",
        date: "2020-01-16",
        time: "10:53:10-05:00",
        earned: "3500000.00",
        deducted: "1000000.00",
        paid: "2500000.00",
        employer: "700085371",
        employee: "800199436",
        xml_type: "102",
        pin: "693",
        environment: "1",
    };
    assert_eq!(
        composition.cune(),
        sha384_hex(
            "N000012020-01-1610:53:10-05:003500000.001000000.002500000.007000853718001994361026931"
        )
    );
    assert_eq!(
        composition.cune(),
        "dae35b4dfdf10939502c96278feb97be1af6cd5653bd662ca29b5c9cdf2729464b51d272ba0008586cf153b46f87a2bd"
    );
}

#[test]
fn software_security_code_hashes_identifier_pin_and_number() {
    assert_eq!(
        software_security_code("a3b1c2d4-0000-4000-8000-000000000002", "12345", "NI100051"),
        "684971f2589d361fc02522f01c56a70ef2fae7ab2be1eb8281e29faf4386a903ca985c0263cf239310f51d7f029b6b05"
    );
}

#[test]
fn qr_points_to_the_dian_catalog_search() {
    assert_eq!(
        qr("https://catalogo-vpfe.dian.gov.co", "abc"),
        "https://catalogo-vpfe.dian.gov.co/document/searchqr?documentkey=abc"
    );
}
