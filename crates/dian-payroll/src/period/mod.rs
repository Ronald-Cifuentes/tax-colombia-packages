use dian::fields::Text;
use dian::ubl::{Amount, XmlWriter};
use serde::Deserialize;

use crate::document::{amount, text, write_fields};

#[derive(Debug, Clone, Deserialize)]
pub struct Period {
    #[serde(rename = "admision_date")]
    pub admission_date: Text,
    pub retirement_date: Option<Text>,
    pub settlement_start_date: Text,
    pub settlement_end_date: Text,
    pub worked_time: Amount,
    pub issue_date: Text,
}

pub(crate) fn write_period(writer: &mut XmlWriter, period: &Period) {
    write_fields(
        writer,
        "Periodo",
        &[
            ("FechaIngreso", Some(text(&period.admission_date))),
            ("FechaRetiro", period.retirement_date.as_ref().map(text)),
            (
                "FechaLiquidacionInicio",
                Some(text(&period.settlement_start_date)),
            ),
            (
                "FechaLiquidacionFin",
                Some(text(&period.settlement_end_date)),
            ),
            ("TiempoLaborado", Some(amount(period.worked_time))),
            ("FechaGen", Some(text(&period.issue_date))),
        ],
    );
}
