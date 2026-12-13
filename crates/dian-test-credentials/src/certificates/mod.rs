use std::str::FromStr;
use std::time::Duration;

use const_oid::AssociatedOid;
use const_oid::db::rfc5912::{ID_EC_PUBLIC_KEY, SECP_256_R_1, SHA_256_WITH_RSA_ENCRYPTION};
use der::asn1::{BitString, OctetString, Uint, UtcTime};
use der::{Any, Encode, Sequence};
use pkcs12::safe_bag::{Pkcs8Version, PrivateKeyInfo};
use rsa::pkcs1v15::SigningKey;
use rsa::pkcs8::EncodePrivateKey;
use rsa::signature::{Keypair, SignatureEncoding, Signer};
use sha1::{Digest, Sha1};
use sha2::Sha256;
use spki::{AlgorithmIdentifierOwned, SubjectPublicKeyInfoOwned};
use x509_cert::ext::pkix::{
    AuthorityKeyIdentifier, BasicConstraints, KeyUsage, KeyUsages, SubjectKeyIdentifier,
};
use x509_cert::ext::{Extension, Extensions};
use x509_cert::name::Name;
use x509_cert::time::{Time, Validity};

const P256_BASE_POINT: [u8; 65] = [
    0x04, 0x6b, 0x17, 0xd1, 0xf2, 0xe1, 0x2c, 0x42, 0x47, 0xf8, 0xbc, 0xe6, 0xe5, 0x63, 0xa4, 0x40,
    0xf2, 0x77, 0x03, 0x7d, 0x81, 0x2d, 0xeb, 0x33, 0xa0, 0xf4, 0xa1, 0x39, 0x45, 0xd8, 0x98, 0xc2,
    0x96, 0x4f, 0xe3, 0x42, 0xe2, 0xfe, 0x1a, 0x7f, 0x9b, 0x8e, 0xe7, 0xeb, 0x4a, 0x7c, 0x0f, 0x9e,
    0x16, 0x2b, 0xce, 0x33, 0x57, 0x6b, 0x31, 0x5e, 0xce, 0xcb, 0xb6, 0x40, 0x68, 0x37, 0xbf, 0x51,
    0xf5,
];

#[derive(Sequence)]
struct TbsCertificate {
    #[asn1(context_specific = "0", tag_mode = "EXPLICIT")]
    version: u8,
    serial_number: Uint,
    signature: AlgorithmIdentifierOwned,
    issuer: Name,
    validity: Validity,
    subject: Name,
    subject_public_key_info: SubjectPublicKeyInfoOwned,
    #[asn1(context_specific = "3", tag_mode = "EXPLICIT")]
    extensions: Extensions,
}

#[derive(Sequence)]
struct Certificate {
    to_be_signed: TbsCertificate,
    signature_algorithm: AlgorithmIdentifierOwned,
    signature: BitString,
}

#[derive(Sequence)]
struct EllipticCurvePrivateKey {
    version: u8,
    private_key: OctetString,
}

pub(crate) struct Issuance<'a> {
    pub(crate) serial: &'a [u8],
    pub(crate) subject: &'a str,
    pub(crate) issuer: &'a str,
    pub(crate) validity: [u64; 2],
    pub(crate) public_key: SubjectPublicKeyInfoOwned,
    pub(crate) authority: bool,
}

pub(crate) fn rsa_public_key(key: &SigningKey<Sha256>) -> SubjectPublicKeyInfoOwned {
    SubjectPublicKeyInfoOwned::from_key(&key.verifying_key()).expect("RSA public key")
}

pub(crate) fn rsa_private_key(key: &SigningKey<Sha256>) -> Vec<u8> {
    key.to_pkcs8_der()
        .expect("RSA private key")
        .as_bytes()
        .to_vec()
}

pub(crate) fn elliptic_curve_public_key() -> SubjectPublicKeyInfoOwned {
    SubjectPublicKeyInfoOwned {
        algorithm: elliptic_curve_algorithm(),
        subject_public_key: BitString::from_bytes(&P256_BASE_POINT).expect("P-256 point"),
    }
}

pub(crate) fn elliptic_curve_private_key() -> Vec<u8> {
    let mut scalar = [0; 32];
    scalar[31] = 1;
    let key = EllipticCurvePrivateKey {
        version: 1,
        private_key: OctetString::new(scalar).expect("P-256 scalar"),
    };
    PrivateKeyInfo {
        version: Pkcs8Version::V0,
        algorithm: elliptic_curve_algorithm(),
        private_key: OctetString::new(key.to_der().expect("EC private key")).expect("key octets"),
        attributes: None,
    }
    .to_der()
    .expect("PKCS#8 EC private key")
}

pub(crate) fn issue(issuance: &Issuance, issuer_key: &SigningKey<Sha256>) -> Vec<u8> {
    let algorithm = AlgorithmIdentifierOwned {
        oid: SHA_256_WITH_RSA_ENCRYPTION,
        parameters: Some(Any::null()),
    };
    let to_be_signed = TbsCertificate {
        version: 2,
        serial_number: Uint::new(issuance.serial).expect("serial number"),
        signature: algorithm.clone(),
        issuer: name(issuance.issuer),
        validity: Validity::new(time(issuance.validity[0]), time(issuance.validity[1])),
        subject: name(issuance.subject),
        extensions: extensions(issuance, &rsa_public_key(issuer_key)),
        subject_public_key_info: issuance.public_key.clone(),
    };
    let signature = issuer_key
        .try_sign(&to_be_signed.to_der().expect("TBS certificate"))
        .expect("certificate signature");
    Certificate {
        to_be_signed,
        signature_algorithm: algorithm,
        signature: BitString::from_bytes(&signature.to_bytes()).expect("signature bits"),
    }
    .to_der()
    .expect("certificate")
}

fn elliptic_curve_algorithm() -> AlgorithmIdentifierOwned {
    AlgorithmIdentifierOwned {
        oid: ID_EC_PUBLIC_KEY,
        parameters: Some(Any::from(SECP_256_R_1)),
    }
}

fn name(rfc4514: &str) -> Name {
    Name::from_str(rfc4514).expect("distinguished name")
}

fn time(unix_seconds: u64) -> Time {
    Time::UtcTime(UtcTime::from_unix_duration(Duration::from_secs(unix_seconds)).expect("UTC time"))
}

fn key_identifier(public_key: &SubjectPublicKeyInfoOwned) -> OctetString {
    OctetString::new(Sha1::digest(public_key.subject_public_key.raw_bytes()).to_vec())
        .expect("key identifier")
}

fn extension<T: AssociatedOid + Encode>(value: &T, critical: bool) -> Extension {
    Extension {
        extn_id: T::OID,
        critical,
        extn_value: OctetString::new(value.to_der().expect("extension value"))
            .expect("extension octets"),
    }
}

fn extensions(issuance: &Issuance, issuer_key: &SubjectPublicKeyInfoOwned) -> Extensions {
    let usage = if issuance.authority {
        KeyUsages::KeyCertSign | KeyUsages::CRLSign
    } else {
        KeyUsages::DigitalSignature | KeyUsages::NonRepudiation
    };
    let mut extensions = vec![
        extension(
            &BasicConstraints {
                ca: issuance.authority,
                path_len_constraint: None,
            },
            true,
        ),
        extension(&KeyUsage(usage), true),
        extension(
            &SubjectKeyIdentifier(key_identifier(&issuance.public_key)),
            false,
        ),
    ];
    if !issuance.authority {
        extensions.push(extension(
            &AuthorityKeyIdentifier {
                key_identifier: Some(key_identifier(issuer_key)),
                authority_cert_issuer: None,
                authority_cert_serial_number: None,
            },
            false,
        ));
    }
    extensions
}
