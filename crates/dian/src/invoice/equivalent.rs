use super::InvoiceRequest;
use crate::extensions::{EquivalentDetail, EquivalentSupplement, PointOfSale, Supplement};
use crate::parties::{BuyerDetail, Counterparty};

const POINT_OF_SALE_PROFILE: &str = "DIAN 2.1: Documento Equivalente POS";
const CINEMA_PROFILE: &str = "DIAN 2.1: Boleta de ingreso a cine";
const PUBLIC_SHOW_PROFILE: &str = "DIAN 2.1: Boleta de ingreso a espectáculos públicos";
const GAMES_PROFILE: &str = "DIAN 2.1: Documento en juegos localizados y no localizados - relación diaria de control de ventas";
const LAND_PASSENGER_PROFILE: &str =
    "DIAN 2.1: Documento Equivalente Tiquete de Transporte Terrestre de Pasajeros";
const TOLL_PROFILE: &str = "DIAN 2.1: Documento Equivalente para el cobro de Peajes";
const STATEMENT_PROFILE: &str = "DIAN 2.1: Extracto";
const AIR_PASSENGER_PROFILE: &str =
    "DIAN 2.1: Documento equivalente – Tiquete o boleto aéreo de pasajeros";
const SECURITIES_PROFILE: &str = "DIAN 2.1: Comprobante de liquidación de operaciones expedido por Bolsa de Valores y operaciones de la bolsa agropecuaria y de otros commodities";
const PUBLIC_SERVICES_PROFILE: &str = "DIAN 2.1: Documento Equivalente SPD";
const ON_SITE_PUBLIC_SERVICES_PROFILE: &str = "DIAN 2.1: Documento Equivalente SPD – ON SITE";
const ON_SITE_BILLING: &str = "602";
const MANDATE_OPERATIONS: [&str; 2] = ["272", "274"];
const STANDARD_OPERATION: u32 = 10;
const NORMAL_BILLING_OPERATION: u32 = 28;
const PERFORMING_ARTS_OPERATION: u32 = 33;
const DAILY_REPORT_OPERATION: u32 = 37;
const STOCK_EXCHANGE_OPERATION: u32 = 39;
const IDENTIFIED_BUYER: BuyerDetail = BuyerDetail {
    fiscal: false,
    contact: false,
};
const TRAVELING_BUYER: BuyerDetail = BuyerDetail {
    fiscal: true,
    contact: false,
};
const REACHABLE_BUYER: BuyerDetail = BuyerDetail {
    fiscal: true,
    contact: true,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Equivalent {
    PointOfSale,
    CinemaTicket,
    PublicShowTicket,
    GamesDailyReport,
    LandPassengerTicket,
    TollReceipt,
    FinancialStatement,
    AirPassengerTicket,
    SecuritiesSettlement,
    PublicServices,
}

impl Equivalent {
    pub(super) fn of(code: &str) -> Option<Self> {
        match code {
            "20" => Some(Self::PointOfSale),
            "25" => Some(Self::CinemaTicket),
            "27" => Some(Self::PublicShowTicket),
            "32" => Some(Self::GamesDailyReport),
            "35" => Some(Self::LandPassengerTicket),
            "40" => Some(Self::TollReceipt),
            "45" => Some(Self::FinancialStatement),
            "50" => Some(Self::AirPassengerTicket),
            "55" => Some(Self::SecuritiesSettlement),
            "60" => Some(Self::PublicServices),
            _ => None,
        }
    }

    pub(super) const fn default_operation(self) -> u32 {
        match self {
            Self::PublicServices => NORMAL_BILLING_OPERATION,
            Self::PublicShowTicket => PERFORMING_ARTS_OPERATION,
            Self::GamesDailyReport => DAILY_REPORT_OPERATION,
            Self::SecuritiesSettlement => STOCK_EXCHANGE_OPERATION,
            Self::PointOfSale
            | Self::CinemaTicket
            | Self::LandPassengerTicket
            | Self::TollReceipt
            | Self::FinancialStatement
            | Self::AirPassengerTicket => STANDARD_OPERATION,
        }
    }

    pub(super) fn profile(self, customization: &str) -> &'static str {
        match self {
            Self::PointOfSale => POINT_OF_SALE_PROFILE,
            Self::CinemaTicket => CINEMA_PROFILE,
            Self::PublicShowTicket => PUBLIC_SHOW_PROFILE,
            Self::GamesDailyReport => GAMES_PROFILE,
            Self::LandPassengerTicket => LAND_PASSENGER_PROFILE,
            Self::TollReceipt => TOLL_PROFILE,
            Self::FinancialStatement => STATEMENT_PROFILE,
            Self::AirPassengerTicket => AIR_PASSENGER_PROFILE,
            Self::SecuritiesSettlement => SECURITIES_PROFILE,
            Self::PublicServices if customization == ON_SITE_BILLING => {
                ON_SITE_PUBLIC_SERVICES_PROFILE
            }
            Self::PublicServices => PUBLIC_SERVICES_PROFILE,
        }
    }

    pub(super) const fn buyer(self) -> Counterparty {
        match self {
            Self::PointOfSale => Counterparty::PointOfSaleBuyer,
            Self::TollReceipt => Counterparty::EquivalentBuyer(IDENTIFIED_BUYER),
            Self::LandPassengerTicket => Counterparty::EquivalentBuyer(TRAVELING_BUYER),
            Self::GamesDailyReport => Counterparty::TaxAuthority,
            Self::PublicServices => Counterparty::Customer,
            Self::CinemaTicket
            | Self::PublicShowTicket
            | Self::FinancialStatement
            | Self::AirPassengerTicket
            | Self::SecuritiesSettlement => Counterparty::EquivalentBuyer(REACHABLE_BUYER),
        }
    }

    pub(super) const fn defines_due_date(self) -> bool {
        matches!(
            self,
            Self::PointOfSale
                | Self::LandPassengerTicket
                | Self::TollReceipt
                | Self::PublicServices
        )
    }

    pub(super) const fn classifies_charges(self) -> bool {
        matches!(self, Self::AirPassengerTicket | Self::PublicServices)
    }

    pub(super) fn mandates(self, customization: &str) -> bool {
        self == Self::PublicShowTicket && MANDATE_OPERATIONS.contains(&customization)
    }

    pub(super) fn supplement(self, request: &InvoiceRequest) -> Supplement<'_> {
        if self == Self::PointOfSale {
            return Supplement::PointOfSale(PointOfSale {
                manufacturer: &request.software_manufacturer,
                buyer_benefits: &request.buyer_benefits,
                cash_register: &request.cash_information,
            });
        }
        Supplement::Equivalent(EquivalentSupplement {
            manufacturer: &request.software_manufacturer,
            detail: self.detail(request),
        })
    }

    fn detail(self, request: &InvoiceRequest) -> Option<EquivalentDetail<'_>> {
        match self {
            Self::CinemaTicket => Some(EquivalentDetail::Cinema(&request.showroom_information)),
            Self::PublicShowTicket => Some(EquivalentDetail::PublicShows(
                &request.public_shows_information,
            )),
            Self::GamesDailyReport => {
                Some(EquivalentDetail::Games(&request.establishment_information))
            }
            Self::LandPassengerTicket => Some(EquivalentDetail::LandPassengerTicket(
                &request.ticket_information,
            )),
            Self::AirPassengerTicket => request
                .interoperability
                .as_ref()
                .map(EquivalentDetail::AirPassengerTicket),
            Self::SecuritiesSettlement => Some(EquivalentDetail::SecuritiesSettlement(
                &request.settlement_information,
            )),
            Self::PublicServices => {
                Some(EquivalentDetail::PublicServices(&request.public_services))
            }
            Self::PointOfSale | Self::TollReceipt | Self::FinancialStatement => None,
        }
    }
}
