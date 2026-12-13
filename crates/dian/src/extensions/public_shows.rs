use serde::Deserialize;

use super::{write_extension, write_optional, write_required};
use crate::catalog;
use crate::fields::{Identifier, Text};
use crate::header::colombian_time;
use crate::ubl::XmlWriter;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PublicShowInformation {
    pub producer_name: Option<Text>,
    pub producer_nit: Option<Text>,
    pub lep_code: Option<Text>,
    pub event_name: Option<Text>,
    pub ticket_location: Option<Text>,
    pub pulep_code: Option<Text>,
    pub ticket_type: Option<Text>,
    pub sale_phase: Option<Text>,
    pub event_category: Option<Text>,
    pub municipality_id: Option<Identifier>,
    pub event_location: Option<Text>,
    pub date_event: Option<Text>,
    pub time_event: Option<Text>,
}

pub(super) fn write_public_shows_information(
    writer: &mut XmlWriter,
    shows: &[PublicShowInformation],
) {
    write_extension(writer, |content| {
        for show in shows {
            content.element("PublicShowsInformation", &[], |information| {
                information.element("Producer", &[], |producer| {
                    write_required(producer, "ProducerName", show.producer_name.as_ref());
                    write_required(producer, "ProducerNIT", show.producer_nit.as_ref());
                    write_optional(producer, "LEPCode", &[], show.lep_code.as_ref());
                });
                information.element("EventInformation", &[], |event| {
                    write_event_information(event, show);
                });
            });
        }
    });
}

fn write_event_information(writer: &mut XmlWriter, show: &PublicShowInformation) {
    write_required(writer, "EventName", show.event_name.as_ref());
    write_required(writer, "TicketLocation", show.ticket_location.as_ref());
    write_optional(writer, "PULEPCode", &[], show.pulep_code.as_ref());
    write_optional(writer, "TicketType", &[], show.ticket_type.as_ref());
    write_optional(writer, "SalePhase", &[], show.sale_phase.as_ref());
    write_optional(writer, "EventCategory", &[], show.event_category.as_ref());
    let municipality = show
        .municipality_id
        .and_then(|id| catalog::municipalities().get(id.0));
    let department = municipality.and_then(|place| catalog::departments().get(place.department_id));
    if let (Some(municipality), Some(department)) = (municipality, department) {
        writer.leaf("CountrySubentity", &[], department.name.trim());
        writer.leaf("CountrySubentityCode", &[], department.code);
        writer.leaf("CityName", &[], municipality.name.trim());
        writer.leaf("ID", &[], municipality.code);
    }
    write_optional(writer, "EventLocation", &[], show.event_location.as_ref());
    write_optional(writer, "DateEvent", &[], show.date_event.as_ref());
    if let Some(time) = &show.time_event {
        writer.leaf("TimeEvent", &[], &colombian_time(time.as_str()));
    }
}
