use serde::Deserialize;

use super::{text, write_name_values};
use crate::fields::Text;
use crate::ubl::XmlWriter;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TicketInformation {
    pub transport_mode: Option<Text>,
    pub transport_id: Option<Text>,
    pub transport_mean: Option<Text>,
    pub origin: Option<Text>,
    pub destination: Option<Text>,
}

pub(super) fn write_ticket_information(writer: &mut XmlWriter, ticket: &TicketInformation) {
    write_name_values(
        writer,
        "InformacionAdicional",
        "InformacionTicket",
        &[
            ("ModoTransporte", text(ticket.transport_mode.as_ref())),
            ("IDMediodeTransporte", text(ticket.transport_id.as_ref())),
            ("Mediodetransporte", text(ticket.transport_mean.as_ref())),
            ("LugardeOrigen", text(ticket.origin.as_ref())),
            ("LugardeDestino", text(ticket.destination.as_ref())),
        ],
    );
}
