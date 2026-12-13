use std::fmt;

use dian::ubl::{Amount, XmlWriter};

use crate::deductions::Deductions;
use crate::document::{CENTS, amount};
use crate::earnings::Earnings;

#[cfg(test)]
mod tests;

const TOLERANCE: Amount = Amount::whole(2);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TotalsError {
    pub element: &'static str,
    pub reported: String,
    pub computed: String,
}

impl fmt::Display for TotalsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} {} differs by more than {} from {}, the sum of its concepts",
            self.element,
            self.reported,
            amount(TOLERANCE),
            self.computed
        )
    }
}

impl std::error::Error for TotalsError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Totals {
    pub(crate) earned: String,
    pub(crate) deducted: String,
    pub(crate) paid: String,
}

pub(crate) fn settle(earnings: &Earnings, deductions: &Deductions) -> Result<Totals, TotalsError> {
    let earned = reconciled("DevengadosTotal", earnings.accrued_total, earnings.total())?;
    let deducted = reconciled(
        "DeduccionesTotal",
        deductions.deductions_total,
        deductions.total(),
    )?;
    Ok(Totals {
        earned: amount(earned).into_owned(),
        deducted: amount(deducted).into_owned(),
        paid: amount(earned - deducted).into_owned(),
    })
}

fn reconciled(
    element: &'static str,
    reported: Amount,
    computed: Amount,
) -> Result<Amount, TotalsError> {
    let (reported, computed) = (reported.rounded(CENTS), computed.rounded(CENTS));
    if reported.within(computed, TOLERANCE) {
        Ok(reported)
    } else {
        Err(TotalsError {
            element,
            reported: amount(reported).into_owned(),
            computed: amount(computed).into_owned(),
        })
    }
}

pub(crate) fn write_totals(writer: &mut XmlWriter, rounding: Option<Amount>, totals: &Totals) {
    if let Some(rounding) = rounding {
        writer.leaf("Redondeo", &[], &amount(rounding));
    }
    writer.leaf("DevengadosTotal", &[], &totals.earned);
    writer.leaf("DeduccionesTotal", &[], &totals.deducted);
    writer.leaf("ComprobanteTotal", &[], &totals.paid);
}
