use serde::Deserialize;

use super::{PESO, text, write_extension, write_required};
use crate::fields::Text;
use crate::ubl::{XmlWriter, single_line};

#[derive(Debug, Clone, Default, Deserialize)]
pub struct EstablishmentInformation {
    pub establishment_address: Option<Text>,
    pub money_deposit: Option<Text>,
    #[serde(default)]
    pub games: Vec<GameInformation>,
    #[serde(default)]
    pub machine_credits: Vec<MachineCredit>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct GameInformation {
    pub type_of_game: Option<Text>,
    pub game_type_total: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct MachineCredit {
    pub game_machine_serial: Option<Text>,
    pub credit_value: Option<Text>,
}

pub(super) fn write_establishment_information(
    writer: &mut XmlWriter,
    establishment: &EstablishmentInformation,
) {
    write_extension(writer, |content| {
        content.element("InfoEstablishment", &[], |information| {
            information.element("InfoPoint", &[], |point| {
                write_required(
                    point,
                    "EstablishmentAddress",
                    establishment.establishment_address.as_ref(),
                );
                write_required(point, "MoneyDeposit", establishment.money_deposit.as_ref());
            });
            information.element("GameInformation", &[], |games| {
                for game in &establishment.games {
                    write_required(games, "TypeOfGame", game.type_of_game.as_ref());
                    write_required(games, "GameTypeTotal", game.game_type_total.as_ref());
                }
            });
            for credit in &establishment.machine_credits {
                information.element("CreditValueOfTheMachine", &[], |machine| {
                    write_required(
                        machine,
                        "GameMachineSerial",
                        credit.game_machine_serial.as_ref(),
                    );
                    machine.leaf(
                        "CreditValue",
                        &[("currencyID", PESO)],
                        &single_line(text(credit.credit_value.as_ref())),
                    );
                });
            }
        });
    });
}
