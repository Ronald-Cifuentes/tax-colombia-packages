pub const SOAP_CONTENT_TYPE: &str = "application/soap+xml;charset=utf-8";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    Habilitation,
    Production,
}

impl Environment {
    #[must_use]
    pub const fn endpoint(self) -> &'static str {
        match self {
            Self::Habilitation => "https://vpfe-hab.dian.gov.co/WcfDianCustomerServices.svc",
            Self::Production => "https://vpfe.dian.gov.co/WcfDianCustomerServices.svc",
        }
    }
}
