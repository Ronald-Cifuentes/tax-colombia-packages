use dian::notes::NoteKind;
use dian::rips::{RipsNote, RipsRequest, RipsTransaction, render_rips};
use serde_json::{Value, json};

fn users() -> Value {
    json!([{
        "tipoDocumentoIdentificacion": "CC", "numDocumentoIdentificacion": "123456789", "tipoUsuario": "12",
        "fechaNacimiento": "2001-08-14", "codSexo": "M", "codPaisResidencia": "170", "codMunicipioResidencia": "11001",
        "codZonaTerritorialResidencia": "02", "incapacidad": "NO", "consecutivo": 1, "codPaisOrigen": "170", "registroSIRAS": null,
        "servicios": {"consultas": [{"codPrestador": "192030405001", "codServicio": 330, "vrServicio": 103_470, "conceptoRecaudo": "05", "consecutivo": 1}]}
    }])
}

#[test]
fn invoice_rips_identify_the_obligated_issuer_and_the_invoice() {
    let request: RipsRequest = serde_json::from_value(json!({"usuarios": users()})).expect("rips");
    let rips = render_rips(
        &RipsTransaction {
            obligated: "530520110",
            invoice: "PDD0019",
            note: None,
        },
        &request,
    );
    let expected = json!({"numDocumentoIdObligado": "530520110", "numFactura": "PDD0019", "tipoNota": null, "numNota": null, "usuarios": users()});
    assert!(rips.starts_with(r#"{"numDocumentoIdObligado":"530520110","numFactura":"PDD0019","tipoNota":null,"numNota":null,"usuarios":["#));
    assert_eq!(
        serde_json::from_str::<Value>(&rips).expect("json"),
        expected
    );
}

#[test]
fn note_rips_name_the_note_type_and_number() {
    let request = RipsRequest::default();
    for (kind, code) in [(NoteKind::Credit, "NC"), (NoteKind::Debit, "ND")] {
        let note = Some(RipsNote {
            kind,
            number: "NC12",
        });
        let rips = render_rips(
            &RipsTransaction {
                obligated: "530520110",
                invoice: "PDD0019",
                note,
            },
            &request,
        );
        assert_eq!(
            rips,
            format!(
                r#"{{"numDocumentoIdObligado":"530520110","numFactura":"PDD0019","tipoNota":"{code}","numNota":"NC12","usuarios":[]}}"#
            )
        );
    }
}
