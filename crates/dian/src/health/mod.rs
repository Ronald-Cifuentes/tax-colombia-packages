use serde::Deserialize;

use crate::catalog::{self, Catalog, Code};
use crate::fields::{Identifier, Text};
use crate::header::DocumentError;
use crate::references::InvoicePeriod;
use crate::ubl::{XmlWriter, single_line};

const RESPONSIBLE: &str = "url www.minsalud.gov.co";
const ADMINISTRATIVE_ACT: &str = "Resolución 0948:2026";
const COLLECTION_OPERATION: &str = "SS-Recaudo";

#[derive(Debug, Clone, Default, Deserialize)]
pub struct HealthFields {
    pub invoice_period_start_date: Option<Text>,
    pub invoice_period_end_date: Option<Text>,
    pub health_type_operation_id: Option<Identifier>,
    #[serde(default)]
    pub users_info: Vec<HealthUser>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct HealthUser {
    pub provider_code: Option<Text>,
    pub health_contracting_payment_method_id: Option<Identifier>,
    pub health_coverage_id: Option<Identifier>,
    pub contract_number: Option<Text>,
    pub policy_number: Option<Text>,
    pub health_invoice_without_contract_id: Option<Identifier>,
}

#[derive(Debug, Clone, Copy)]
pub struct HealthCollection<'a> {
    provider_code: &'a str,
    payment_method: &'static Code,
    coverage: &'static Code,
    contract_number: &'a str,
    policy_number: &'a str,
    without_contract: Option<&'static Code>,
}

impl HealthFields {
    #[must_use]
    pub fn period(&self) -> InvoicePeriod {
        InvoicePeriod {
            start_date: self.invoice_period_start_date.clone(),
            end_date: self.invoice_period_end_date.clone(),
        }
    }

    pub fn operation(&self) -> Result<&'static str, DocumentError> {
        entry(
            catalog::health_type_operations(),
            self.health_type_operation_id,
            "health type operation",
        )
        .map(|operation| operation.code)
    }

    pub fn collection(&self) -> Result<Option<HealthCollection<'_>>, DocumentError> {
        let operation = self
            .health_type_operation_id
            .and_then(|id| catalog::health_type_operations().get(id.0));
        if operation.is_some_and(|operation| operation.code == COLLECTION_OPERATION) {
            return Ok(None);
        }
        let (user, others) = self
            .users_info
            .split_first()
            .ok_or(DocumentError::Missing("health users"))?;
        if others.iter().any(|other| other != user) {
            return Err(DocumentError::Inconsistent("health users"));
        }
        Ok(Some(HealthCollection {
            provider_code: text(user.provider_code.as_ref()),
            payment_method: entry(
                catalog::health_contracting_payment_methods(),
                user.health_contracting_payment_method_id,
                "health contracting payment method",
            )?,
            coverage: entry(
                catalog::health_coverages(),
                user.health_coverage_id,
                "health coverage",
            )?,
            contract_number: text(user.contract_number.as_ref()),
            policy_number: text(user.policy_number.as_ref()),
            without_contract: user
                .health_invoice_without_contract_id
                .map(|id| {
                    entry(
                        catalog::health_invoice_without_contracts(),
                        Some(id),
                        "health invoice without contract",
                    )
                })
                .transpose()?,
        }))
    }
}

pub fn write_health_collection(writer: &mut XmlWriter, collection: &HealthCollection) {
    writer.element("CustomTagGeneral", &[], |tag| {
        tag.leaf("Name", &[], "Responsable");
        tag.leaf("Value", &[], RESPONSIBLE);
        tag.leaf(
            "Name",
            &[],
            "Tipo, identificador:año del acto administrativo",
        );
        tag.leaf("Value", &[], ADMINISTRATIVE_ACT);
        tag.element("Interoperabilidad", &[], |interoperability| {
            interoperability.element("Group", &[("schemeName", "Sector Salud")], |group| {
                group.element("Collection", &[("schemeName", "Usuario")], |users| {
                    write_information(users, "CODIGO_PRESTADOR", &[], collection.provider_code);
                    write_coded_information(
                        users,
                        "MODALIDAD_PAGO",
                        "salud_modalidad_pago.gc",
                        collection.payment_method,
                    );
                    write_coded_information(
                        users,
                        "COBERTURA_PLAN_BENEFICIOS",
                        "salud_cobertura.gc",
                        collection.coverage,
                    );
                    write_information(users, "NUMERO_CONTRATO", &[], collection.contract_number);
                    write_information(users, "NUMERO_POLIZA", &[], collection.policy_number);
                    if let Some(reason) = collection.without_contract {
                        write_coded_information(
                            users,
                            "FACTURA_SIN_CONTRATO",
                            "salud_facturaSinContrato.gc",
                            reason,
                        );
                    }
                });
            });
        });
    });
}

fn write_coded_information(writer: &mut XmlWriter, name: &str, scheme: &str, code: &Code) {
    write_information(
        writer,
        name,
        &[("schemeID", code.code), ("schemeName", scheme)],
        code.name,
    );
}

pub(crate) fn write_information(
    writer: &mut XmlWriter,
    name: &str,
    attributes: &[(&str, &str)],
    value: &str,
) {
    writer.element("AdditionalInformation", &[], |information| {
        information.leaf("Name", &[], name);
        information.leaf("Value", attributes, &single_line(value));
    });
}

fn entry(
    catalog: &'static Catalog<Code>,
    id: Option<Identifier>,
    name: &'static str,
) -> Result<&'static Code, DocumentError> {
    let id = id.ok_or(DocumentError::Missing(name))?;
    catalog
        .get(id.0)
        .ok_or(DocumentError::UnknownEntry(name, id.0))
}

fn text(value: Option<&Text>) -> &str {
    value.map_or("", Text::as_str)
}
