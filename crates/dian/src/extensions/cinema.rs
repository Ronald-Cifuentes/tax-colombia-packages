use serde::Deserialize;

use super::{write_extension, write_optional, write_required};
use crate::fields::Text;
use crate::ubl::XmlWriter;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ShowroomInformation {
    pub showroom: Option<Text>,
    pub showroom_address: Option<Text>,
    #[serde(default)]
    pub data_shows: Vec<DataShow>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct DataShow {
    pub exhibition_room: Option<Text>,
    pub total_chairs: Option<Text>,
    pub name_function: Option<Text>,
    pub select_location: Option<Text>,
    pub date_function: Option<Text>,
    pub time_function: Option<Text>,
}

pub(super) fn write_showroom_information(
    writer: &mut XmlWriter,
    showrooms: &[ShowroomInformation],
) {
    write_extension(writer, |content| {
        for showroom in showrooms {
            content.element("ShowroomInformation", &[], |information| {
                write_optional(information, "Showroom", &[], showroom.showroom.as_ref());
                write_required(
                    information,
                    "ShowroomAddress",
                    showroom.showroom_address.as_ref(),
                );
                for show in &showroom.data_shows {
                    information.element("DataShow", &[], |data| write_data_show(data, show));
                }
            });
        }
    });
}

fn write_data_show(writer: &mut XmlWriter, show: &DataShow) {
    write_required(writer, "ExhibitionRoom", show.exhibition_room.as_ref());
    write_required(writer, "TotalChairs", show.total_chairs.as_ref());
    write_required(writer, "NameFunction", show.name_function.as_ref());
    write_optional(writer, "SelectLocation", &[], show.select_location.as_ref());
    write_optional(writer, "DateFunction", &[], show.date_function.as_ref());
    write_optional(writer, "TimeFunction", &[], show.time_function.as_ref());
}
