use dian_transmission::{
    AdquirienteResponse, ConceptoCorreccion, DianResponse, DocumentInfoResponse, Documento,
    Entidad, EventResponse, Evento, ExchangeEmailResponse, GetAcquirer, GetDocumentInfo,
    GetExchangeEmails, GetNumberingRange, GetStatus, GetStatusZip, GetXmlByDocumentKey,
    LegitimoTenedor, Nota, NumberRangeResponse, NumberRangeResponseList, NumeroDocumento,
    Operation, ReferenciaDocumento, ResponseError, SendBillSync, SendTestSetAsync, TotalEImpuestos,
    UploadDocumentResponse, ValidacionDoc, XmlParamsResponseTrackId,
};

fn entidad(nombre: &str, numero_doc: &str, tipo_doc: &str) -> Entidad {
    Entidad {
        nombre: Some(nombre.to_owned()),
        numero_doc: Some(numero_doc.to_owned()),
        procedencia: Some("Nacional".to_owned()),
        tipo_doc: Some(tipo_doc.to_owned()),
    }
}

#[test]
fn dian_response_lists_rule_violations_and_nil_values() {
    assert_eq!(
        SendBillSync::response(include_str!("fixtures/responses/send-bill-sync.xml")),
        Ok(DianResponse {
            error_message: vec![
                "Regla: AC38b Documento fue enviado para el ambiente errado (producción o pruebas)"
                    .to_owned(),
                "Regla: AA09 Valor del CUFE no está calculado correctamente.".to_owned(),
            ],
            is_valid: false,
            status_code: Some("99".to_owned()),
            status_description: Some("Validación contiene errores en campos mandatorios.".to_owned()),
            status_message: None,
            xml_base64_bytes: Some("PEFwcGxpY2F0aW9uUmVzcG9uc2UvPg==".to_owned()),
            xml_document_key: Some("8bb918b19ba22a694f1da11c643b5e9de39adf60311cf179179e9b33381030bcd4c3c3f156c506ed5908f9276f5bd9b4".to_owned()),
            xml_file_name: Some("fv09007654320002600000002".to_owned()),
        })
    );
}

#[test]
fn zip_status_returns_one_response_per_document() {
    assert_eq!(
        GetStatusZip::response(include_str!("fixtures/responses/get-status-zip.xml")),
        Ok(vec![
            DianResponse {
                error_message: vec![
                    "Regla: FAJ40, Notificación: El contenido de este elemento no corresponde a un contenido valido".to_owned()
                ],
                is_valid: true,
                status_code: Some("00".to_owned()),
                status_description: Some("Procesado Correctamente.".to_owned()),
                status_message: Some("La Factura electrónica SETP-990000002, ha sido autorizada.".to_owned()),
                xml_base64_bytes: Some("PEFwcGxpY2F0aW9uUmVzcG9uc2UvPg==".to_owned()),
                xml_document_key: Some("8bb918b1".to_owned()),
                xml_file_name: Some("fv09007654320002600000002".to_owned()),
            },
            DianResponse {
                error_message: Vec::new(),
                is_valid: false,
                status_code: Some("90".to_owned()),
                status_description: Some("TrackId no encontrado".to_owned()),
                status_message: Some(String::new()),
                xml_base64_bytes: None,
                xml_document_key: None,
                xml_file_name: None,
            },
        ])
    );
}

#[test]
fn asynchronous_uploads_return_the_zip_key_and_initial_errors() {
    assert_eq!(
        SendTestSetAsync::response(include_str!("fixtures/responses/send-test-set-async.xml")),
        Ok(UploadDocumentResponse {
            error_message_list: vec![XmlParamsResponseTrackId {
                document_key: None,
                processed_message: Some("Tipo de documento 2 no implementado.".to_owned()),
                sender_code: Some("900765432".to_owned()),
                success: false,
                xml_file_name: Some("fv09007654320002600000003".to_owned()),
            }],
            zip_key: Some("358f9538-1f80-4ed5-a3f6-aaa1ef36bebd".to_owned()),
        })
    );
}

#[test]
fn numbering_ranges_are_parsed_with_their_limits() {
    assert_eq!(
        GetNumberingRange::response(include_str!("fixtures/responses/get-numbering-range.xml")),
        Ok(NumberRangeResponseList {
            operation_code: Some("100".to_owned()),
            operation_description: Some("Acción completada OK.".to_owned()),
            response_list: vec![NumberRangeResponse {
                resolution_number: Some("18760000001".to_owned()),
                resolution_date: Some("2019-01-19".to_owned()),
                prefix: Some("SETP".to_owned()),
                from_number: 990_000_000,
                to_number: 995_000_000,
                valid_date_from: Some("2019-01-19".to_owned()),
                valid_date_to: Some("2030-01-19".to_owned()),
                technical_key: Some("fc8eac422eba16e22ffd8c6f94b3f40a6e38162c".to_owned()),
            }],
        })
    );
}

#[test]
fn document_download_returns_the_event_response() {
    assert_eq!(
        GetXmlByDocumentKey::response(include_str!(
            "fixtures/responses/get-xml-by-document-key.xml"
        )),
        Ok(EventResponse {
            code: Some("100".to_owned()),
            message: Some("El XML para el trackId: 8bb918b1 fue encontrado".to_owned()),
            validation_date: Some("2026-12-11T10:21:00".to_owned()),
            xml_bytes_base64: Some("PEludm9pY2UvPg==".to_owned()),
        })
    );
}

#[test]
fn exchange_emails_accept_numeric_booleans() {
    assert_eq!(
        GetExchangeEmails::response(include_str!("fixtures/responses/get-exchange-emails.xml")),
        Ok(ExchangeEmailResponse {
            csv_base64_bytes: Some(
                "IjkwMDc2NTQzMiIsImZhY3R1cmFzQHBydWViYXMuZXhhbXBsZSIsIjIwMjYtMTItMTEi".to_owned()
            ),
            message: None,
            status_code: Some("0".to_owned()),
            success: true,
        })
    );
}

#[test]
fn acquirer_lookup_returns_the_reception_address() {
    assert_eq!(
        GetAcquirer::response(include_str!("fixtures/responses/get-acquirer.xml")),
        Ok(AdquirienteResponse {
            message: Some("Consulta exitosa".to_owned()),
            receiver_email: Some("facturas@cliente.example".to_owned()),
            receiver_name: Some("CLIENTE DE PRUEBAS".to_owned()),
            status_code: Some("200".to_owned()),
        })
    );
}

#[test]
fn document_information_includes_notes_events_and_validations() {
    let issuer = Some(entidad("EMPRESA DE PRUEBAS SAS", "900765432", "31"));
    let customer = Some(entidad("CLIENTE DE PRUEBAS", "1020304050", "13"));
    assert_eq!(
        GetDocumentInfo::response(include_str!("fixtures/responses/get-document-info.xml")),
        Ok(DocumentInfoResponse {
            compressed_document_info: None,
            document_info: vec![Documento {
                document_code: Some("01".to_owned()),
                document_description: Some("Factura electrónica".to_owned()),
                document_tags: vec![Nota {
                    concepto_correccion: Some(ConceptoCorreccion {
                        codigo: Some("2".to_owned()),
                        descripcion: Some("Anulación de factura electrónica".to_owned()),
                        nombre: Some("Anulación".to_owned()),
                    }),
                    emisor: issuer.clone(),
                    legitimo_tenedor: None,
                    nombre_tipo_documento: Some("Nota crédito".to_owned()),
                    numero_documento: Some(NumeroDocumento {
                        fecha_emision: Some("2026-12-12".to_owned()),
                        fecha_firma: Some("2026-12-12T08:00:00".to_owned()),
                        folio: Some("15".to_owned()),
                        serie: Some("NC".to_owned()),
                    }),
                    receptor: None,
                    total_e_impuestos: Some(TotalEImpuestos {
                        iva: 19_000.0,
                        total: 119_000.5,
                    }),
                    uuid: Some("cude-nota".to_owned()),
                    validaciones_doc: vec![ValidacionDoc {
                        is_notification: true,
                        is_valida: true,
                        mensaje_error: Some("Notificación de prueba".to_owned()),
                        nombre: Some("CAD01".to_owned()),
                        status: Some("N".to_owned()),
                    }],
                }],
                document_type_id: Some("01".to_owned()),
                document_type_name: Some("Factura electrónica de venta".to_owned()),
                emisor: issuer.clone(),
                estado: vec![(2, Some("Aprobado".to_owned())), (7, None)],
                eventos: vec![Evento {
                    codigo: Some("030".to_owned()),
                    descripcion: Some(
                        "Acuse de recibo de la factura electrónica de venta".to_owned()
                    ),
                    emisor: customer.clone(),
                    numero_documento: Some(NumeroDocumento {
                        fecha_emision: Some("2026-12-11".to_owned()),
                        fecha_firma: None,
                        folio: Some("1".to_owned()),
                        serie: Some("EV".to_owned()),
                    }),
                    receptor: None,
                    referencias_documento: vec![ReferenciaDocumento {
                        descripcion: Some("Factura referenciada".to_owned()),
                        document_type_id: Some("01".to_owned()),
                        document_type_name: Some("Factura electrónica de venta".to_owned()),
                        emisor: issuer,
                        fecha: Some("2026-12-11".to_owned()),
                        receptor: None,
                        uuid: Some("8bb918b1".to_owned()),
                    }],
                    uuid: Some("cude-evento".to_owned()),
                    validaciones_doc: Vec::new(),
                }],
                legitimo_tenedor: Some(LegitimoTenedor {
                    fecha_inscripcion_como_titulo_valor: Some("2026-12-14".to_owned()),
                    nombre: Some("EMPRESA DE PRUEBAS SAS".to_owned()),
                }),
                numero_documento: Some(NumeroDocumento {
                    fecha_emision: Some("2026-12-11".to_owned()),
                    fecha_firma: Some("2026-12-11T10:20:30".to_owned()),
                    folio: Some("990000002".to_owned()),
                    serie: Some("SETP".to_owned()),
                }),
                receptor: customer,
                referencias: Vec::new(),
                total_e_impuestos: Some(TotalEImpuestos {
                    iva: 19_000.0,
                    total: 119_000.0,
                }),
                uuid: Some("8bb918b1".to_owned()),
                validaciones_doc: vec![ValidacionDoc {
                    is_notification: false,
                    is_valida: true,
                    mensaje_error: None,
                    nombre: Some("FAD01".to_owned()),
                    status: Some("R".to_owned()),
                }],
            }],
            status_code: Some("200".to_owned()),
            status_description: Some("Consulta exitosa".to_owned()),
        })
    );
}

#[test]
fn soap_faults_become_errors() {
    assert_eq!(
        GetStatus::response(include_str!(
            "fixtures/responses/invalid-security-fault.xml"
        )),
        Err(ResponseError::Fault {
            code: "s:Sender".to_owned(),
            subcode: Some("a:InvalidSecurity".to_owned()),
            reason: "An error occurred when verifying security for the message.".to_owned(),
        })
    );
    assert_eq!(
        GetStatus::response(
            "<s:Envelope xmlns:s=\"http://www.w3.org/2003/05/soap-envelope\"><s:Body><s:Fault/></s:Body></s:Envelope>"
        ),
        Err(ResponseError::Fault {
            code: String::new(),
            subcode: None,
            reason: String::new(),
        })
    );
}

#[test]
fn responses_must_be_soap_envelopes_with_a_result() {
    let envelope = |body: &str| {
        format!(
            "<s:Envelope xmlns:s=\"http://www.w3.org/2003/05/soap-envelope\">{body}</s:Envelope>"
        )
    };
    assert!(matches!(
        GetStatus::response("<s:Envelope"),
        Err(ResponseError::MalformedXml(_))
    ));
    assert_eq!(
        GetStatus::response(&envelope("<s:Header/>")),
        Err(ResponseError::MissingElement("Body"))
    );
    assert_eq!(
        GetStatus::response(&envelope("<s:Body> </s:Body>")),
        Err(ResponseError::MissingElement("Body content"))
    );
    assert_eq!(
        GetStatus::response(&envelope(
            "<s:Body><GetStatusResponse xmlns=\"http://wcf.dian.colombia\"/></s:Body>"
        )),
        Err(ResponseError::MissingElement("Result"))
    );
}

#[test]
fn invalid_values_are_reported_from_nested_contracts() {
    let response = include_str!("fixtures/responses/get-document-info.xml");
    assert_eq!(
        GetDocumentInfo::response(
            &response.replace("<e:Iva>19000</e:Iva>", "<e:Iva>mucho</e:Iva>")
        ),
        Err(ResponseError::InvalidValue {
            element: "Iva",
            value: "mucho".to_owned(),
        })
    );
    assert_eq!(
        GetDocumentInfo::response(&response.replace("<d:Key>7</d:Key>", "<d:Key>siete</d:Key>")),
        Err(ResponseError::InvalidValue {
            element: "Key",
            value: "siete".to_owned(),
        })
    );
}
