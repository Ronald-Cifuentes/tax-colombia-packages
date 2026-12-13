use dian::unique_code::sha384_hex;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Composition<'a> {
    pub(crate) number: &'a str,
    pub(crate) date: &'a str,
    pub(crate) time: &'a str,
    pub(crate) earned: &'a str,
    pub(crate) deducted: &'a str,
    pub(crate) paid: &'a str,
    pub(crate) employer: &'a str,
    pub(crate) employee: &'a str,
    pub(crate) xml_type: &'a str,
    pub(crate) pin: &'a str,
    pub(crate) environment: &'a str,
}

impl Composition<'_> {
    pub(crate) fn cune(&self) -> String {
        sha384_hex(
            &[
                self.number,
                self.date,
                self.time,
                self.earned,
                self.deducted,
                self.paid,
                self.employer,
                self.employee,
                self.xml_type,
                self.pin,
                self.environment,
            ]
            .concat(),
        )
    }
}

pub(crate) fn software_security_code(software_id: &str, pin: &str, number: &str) -> String {
    sha384_hex(&[software_id, pin, number].concat())
}

pub(crate) fn qr(catalog_url: &str, cune: &str) -> String {
    format!("{catalog_url}/document/searchqr?documentkey={cune}")
}
