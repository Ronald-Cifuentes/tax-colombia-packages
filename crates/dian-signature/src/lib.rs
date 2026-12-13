mod canonicalization;
mod credentials;
mod enveloped_signature;
mod signature_error;
mod soap_security;
mod xades;
mod xml;
mod xmldsig;

pub use credentials::{Credentials, CredentialsError};
pub use enveloped_signature::{EnvelopedSignature, sign_document, verify_document};
pub use signature_error::SignatureError;
pub use soap_security::{SoapSecurity, secure_soap_envelope};
