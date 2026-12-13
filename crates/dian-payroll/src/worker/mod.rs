use std::borrow::Cow;

use dian::catalog::{self as reference, Code, Department, Municipality};
use dian::fields::{Flag, Text};
use dian::ubl::{Amount, XmlWriter};
use serde::{Deserialize, Deserializer};

use crate::catalog;
use crate::document::{amount, text, write_fields};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Workplace {
    pub municipality: &'static Municipality,
    pub department: &'static Department,
    pub country: &'static Code,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Worker {
    #[serde(rename = "type_worker_id", deserialize_with = "catalog::type_worker")]
    pub type_worker: &'static Code,
    #[serde(
        rename = "sub_type_worker_id",
        deserialize_with = "catalog::sub_type_worker"
    )]
    pub sub_type_worker: &'static Code,
    #[serde(
        rename = "payroll_type_document_identification_id",
        deserialize_with = "catalog::payroll_type_document_identification"
    )]
    pub payroll_type_document_identification: &'static Code,
    #[serde(rename = "municipality_id", deserialize_with = "workplace")]
    pub workplace: Workplace,
    #[serde(
        rename = "type_contract_id",
        deserialize_with = "catalog::type_contract"
    )]
    pub type_contract: &'static Code,
    pub high_risk_pension: Flag,
    pub identification_number: Text,
    pub surname: Text,
    pub second_surname: Option<Text>,
    pub first_name: Text,
    pub middle_name: Option<Text>,
    pub address: Text,
    #[serde(rename = "integral_salarary")]
    pub integral_salary: Flag,
    pub salary: Amount,
}

fn located(municipality_id: u32) -> Option<Workplace> {
    let municipality = reference::municipalities().get(municipality_id)?;
    let department = reference::departments().get(municipality.department_id)?;
    let country = reference::countries().get(department.country_id)?;
    Some(Workplace {
        municipality,
        department,
        country,
    })
}

fn workplace<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Workplace, D::Error> {
    catalog::listed(deserializer, "municipalities", located)
}

pub(crate) fn write_worker(writer: &mut XmlWriter, worker: &Worker, worker_code: Option<&Text>) {
    let workplace = worker.workplace;
    write_fields(
        writer,
        "Trabajador",
        &[
            ("TipoTrabajador", Some(worker.type_worker.code.into())),
            (
                "SubTipoTrabajador",
                Some(worker.sub_type_worker.code.into()),
            ),
            (
                "AltoRiesgoPension",
                Some(worker.high_risk_pension.literal().into()),
            ),
            (
                "TipoDocumento",
                Some(worker.payroll_type_document_identification.code.into()),
            ),
            ("NumeroDocumento", Some(text(&worker.identification_number))),
            ("PrimerApellido", Some(text(&worker.surname))),
            (
                "SegundoApellido",
                Some(
                    worker
                        .second_surname
                        .as_ref()
                        .map_or(Cow::Borrowed(""), text),
                ),
            ),
            ("PrimerNombre", Some(text(&worker.first_name))),
            ("OtrosNombres", worker.middle_name.as_ref().map(text)),
            ("LugarTrabajoPais", Some(workplace.country.code.into())),
            (
                "LugarTrabajoDepartamentoEstado",
                Some(workplace.department.code.into()),
            ),
            (
                "LugarTrabajoMunicipioCiudad",
                Some(workplace.municipality.code.into()),
            ),
            ("LugarTrabajoDireccion", Some(text(&worker.address))),
            (
                "SalarioIntegral",
                Some(worker.integral_salary.literal().into()),
            ),
            ("TipoContrato", Some(worker.type_contract.code.into())),
            ("Sueldo", Some(amount(worker.salary))),
            ("CodigoTrabajador", worker_code.map(text)),
        ],
    );
}
