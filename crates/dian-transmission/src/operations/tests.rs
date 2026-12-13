use super::{envelope, escape};
use crate::environment::Environment;

#[test]
fn envelope_addresses_the_operation_and_escapes_parameters() {
    assert_eq!(
        envelope(
            "GetStatus",
            &[("trackId", "a<b>&c")],
            Environment::Production
        ),
        "<soap:Envelope xmlns:soap=\"http://www.w3.org/2003/05/soap-envelope\" xmlns:wcf=\"http://wcf.dian.colombia\">\
         <soap:Header xmlns:wsa=\"http://www.w3.org/2005/08/addressing\">\
         <wsa:Action>http://wcf.dian.colombia/IWcfDianCustomerServices/GetStatus</wsa:Action>\
         <wsa:To xmlns:wsu=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd\" wsu:Id=\"id-To\">\
         https://vpfe.dian.gov.co/WcfDianCustomerServices.svc</wsa:To>\
         </soap:Header><soap:Body><wcf:GetStatus><wcf:trackId>a&lt;b&gt;&amp;c</wcf:trackId></wcf:GetStatus>\
         </soap:Body></soap:Envelope>"
    );
}

#[test]
fn escape_borrows_values_without_markup() {
    assert!(matches!(
        escape("UEsDBBQ="),
        std::borrow::Cow::Borrowed("UEsDBBQ=")
    ));
}
