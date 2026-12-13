use dian::invoice::InvoiceRequest;

use super::text;
use crate::printable_document::{BuyerBenefits, CashRegister, PointOfSale, SoftwareManufacturer};

#[cfg(test)]
mod tests;

pub(super) fn point_of_sale(request: &InvoiceRequest) -> PointOfSale {
    let manufacturer = &request.software_manufacturer;
    let register = &request.cash_information;
    let benefits = &request.buyer_benefits;
    PointOfSale {
        software_manufacturer: SoftwareManufacturer {
            name: text(manufacturer.name.as_ref()),
            business_name: text(manufacturer.business_name.as_ref()),
            identification_number: text(manufacturer.identification_number.as_ref()),
            software_name: text(manufacturer.software_name.as_ref()),
        },
        cash_register: CashRegister {
            plate_number: text(register.plate_number.as_ref()),
            location: text(register.location.as_ref()),
            cashier: text(register.cashier.as_ref()),
            cash_type: text(register.cash_type.as_ref()),
            sales_code: text(register.sales_code.as_ref()),
        },
        buyer_benefits: BuyerBenefits {
            code: text(benefits.code.as_ref()),
            name: text(benefits.name.as_ref()),
            points: text(benefits.points.as_ref()),
        },
    }
}
