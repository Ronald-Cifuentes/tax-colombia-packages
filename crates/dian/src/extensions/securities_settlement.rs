use serde::Deserialize;

use super::{text, write_extension, write_pairs};
use crate::fields::Text;
use crate::ubl::XmlWriter;

const ADDITIONAL_SCHEME: &str = "Información adicional del documento";
const TOTAL_SCHEME: &str = "Monto de liquidación de la operación";

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SettlementInformation {
    pub consecutive: Option<Text>,
    pub fulfillment_date: Option<Text>,
    pub nominal_quantity: Option<Text>,
    pub total_assignment_price: Option<Text>,
    pub registration_price: Option<Text>,
    pub yield_amount: Option<Text>,
    pub value: Option<Text>,
    pub commission_percentage: Option<Text>,
}

pub(super) fn write_settlement_information(
    writer: &mut XmlWriter,
    settlement: &SettlementInformation,
) {
    let prices: Vec<(&str, &str)> = [
        ("precio cesión total", &settlement.total_assignment_price),
        ("precio de registro", &settlement.registration_price),
        ("montoderendimientos", &settlement.yield_amount),
    ]
    .into_iter()
    .filter_map(|(name, value)| value.as_ref().map(|value| (name, value.as_str())))
    .collect();
    write_extension(writer, |content| {
        content.element("CustomTagGeneral", &[], |custom| {
            custom.element("Group", &[], |group| {
                group.element(
                    "AdditionalCollection",
                    &[("schemeName", ADDITIONAL_SCHEME)],
                    |collection| {
                        write_pairs(
                            collection,
                            &[
                                ("Consecutivo", text(settlement.consecutive.as_ref())),
                                (
                                    "Fecha de cumplimiento",
                                    text(settlement.fulfillment_date.as_ref()),
                                ),
                            ],
                        );
                    },
                );
                group.element(
                    "CollectionTotal",
                    &[("schemeName", TOTAL_SCHEME)],
                    |total| {
                        write_pairs(
                            total,
                            &[(
                                "Cantidad nominal",
                                text(settlement.nominal_quantity.as_ref()),
                            )],
                        );
                        write_pairs(total, &prices);
                        write_pairs(
                            total,
                            &[
                                ("Valor", text(settlement.value.as_ref())),
                                (
                                    "Porcentaje de la comisión",
                                    text(settlement.commission_percentage.as_ref()),
                                ),
                            ],
                        );
                    },
                );
            });
        });
    });
}
