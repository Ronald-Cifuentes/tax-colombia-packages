mod certificates;
mod keystore;
mod randomness;

use std::sync::LazyLock;

use rsa::pkcs1v15::SigningKey;
use sha2::Sha256;
use spki::SubjectPublicKeyInfoOwned;

use certificates::Issuance;
use keystore::Protection;

pub use randomness::random_secret;

const ROOT_NAME: &str = "EMAIL=raiz@pruebas.example,1.3.6.1.4.1.23267.2.3=#0c09393030313233343536,\
     CN=AC Raíz de Pruebas,OU=NIT 900123456-7,O=Pruebas\\, Certificación & Firma S.A.,\
     L=Bogotá D.C.,ST=Distrito Capital,C=CO";
const LEAF_NAME: &str = "SERIALNUMBER=900765432,CN=EMPRESA DE PRUEBAS SAS,\
     OU=Facturación Electrónica,O=Empresa de Pruebas S.A.S.,L=Medellín,ST=Antioquia,C=CO";
const OVERSIZED_AUTHORITY_NAME: &str =
    "CN=AC Serial Extenso,O=AC con serial fuera de RFC 5280,C=CO";
const LEAF_SERIAL: [u8; 16] = [
    0x9c, 0x4e, 0x3a, 0x12, 0xb7, 0xd0, 0x5f, 0x61, 0xa8, 0xe2, 0xc4, 0xb6, 0xd8, 0xf0, 0xa1, 0xb3,
];
const OVERSIZED_SERIAL: [u8; 24] = [
    0x7f, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
    0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17,
];
const LEAF_VALIDITY: [u64; 2] = [1_767_225_600, 1_956_527_999];
const AUTHORITY_VALIDITY: [u64; 2] = [1_767_225_600, 2_082_758_400];
const EXPIRED_VALIDITY: [u64; 2] = [1_577_836_800, 1_577_923_200];

pub struct Keystore {
    pub pkcs12: Vec<u8>,
    pub password: String,
}

static ROOT_KEY: LazyLock<SigningKey<Sha256>> = LazyLock::new(|| randomness::rsa_key("root key"));
static LEAF_KEY: LazyLock<SigningKey<Sha256>> = LazyLock::new(|| randomness::rsa_key("leaf key"));
static LEAF_PRIVATE_KEY: LazyLock<Vec<u8>> =
    LazyLock::new(|| certificates::rsa_private_key(&LEAF_KEY));
static ROOT: LazyLock<Vec<u8>> = LazyLock::new(|| authority(&[1], ROOT_NAME));
static LEAF: LazyLock<Vec<u8>> = LazyLock::new(|| leaf(&LEAF_SERIAL, ROOT_NAME, LEAF_VALIDITY));

static MODERN: LazyLock<Keystore> = LazyLock::new(|| {
    keystore(
        "modern",
        &[&LEAF, &ROOT],
        Some(&LEAF_PRIVATE_KEY),
        Protection::Modern,
    )
});
static LEGACY: LazyLock<Keystore> = LazyLock::new(|| {
    keystore(
        "legacy",
        &[&LEAF, &ROOT],
        Some(&LEAF_PRIVATE_KEY),
        Protection::Legacy,
    )
});
static ELLIPTIC_CURVE: LazyLock<Keystore> = LazyLock::new(|| {
    let certificate = end_entity(
        &[2],
        ROOT_NAME,
        LEAF_VALIDITY,
        certificates::elliptic_curve_public_key(),
    );
    keystore(
        "elliptic curve",
        &[&certificate, &ROOT],
        Some(&certificates::elliptic_curve_private_key()),
        Protection::Modern,
    )
});
static CERTIFICATES_ONLY: LazyLock<Keystore> =
    LazyLock::new(|| keystore("certificates only", &[&ROOT], None, Protection::Modern));
static OVERSIZED_SERIAL_KEYSTORE: LazyLock<Keystore> = LazyLock::new(|| {
    keystore(
        "oversized serial",
        &[&leaf(&OVERSIZED_SERIAL, ROOT_NAME, LEAF_VALIDITY), &ROOT],
        Some(&LEAF_PRIVATE_KEY),
        Protection::Modern,
    )
});
static OVERSIZED_ISSUER_SERIAL: LazyLock<Keystore> = LazyLock::new(|| {
    keystore(
        "oversized issuer serial",
        &[
            &leaf(&[3], OVERSIZED_AUTHORITY_NAME, LEAF_VALIDITY),
            &authority(&OVERSIZED_SERIAL, OVERSIZED_AUTHORITY_NAME),
        ],
        Some(&LEAF_PRIVATE_KEY),
        Protection::Modern,
    )
});
static EXPIRED: LazyLock<Keystore> = LazyLock::new(|| {
    keystore(
        "expired",
        &[&leaf(&[4], ROOT_NAME, EXPIRED_VALIDITY), &ROOT],
        Some(&LEAF_PRIVATE_KEY),
        Protection::Modern,
    )
});

#[must_use]
pub fn modern() -> &'static Keystore {
    &MODERN
}

#[must_use]
pub fn legacy() -> &'static Keystore {
    &LEGACY
}

#[must_use]
pub fn elliptic_curve() -> &'static Keystore {
    &ELLIPTIC_CURVE
}

#[must_use]
pub fn certificates_only() -> &'static Keystore {
    &CERTIFICATES_ONLY
}

#[must_use]
pub fn oversized_serial() -> &'static Keystore {
    &OVERSIZED_SERIAL_KEYSTORE
}

#[must_use]
pub fn oversized_issuer_serial() -> &'static Keystore {
    &OVERSIZED_ISSUER_SERIAL
}

#[must_use]
pub fn expired() -> &'static Keystore {
    &EXPIRED
}

fn authority(serial: &[u8], name: &str) -> Vec<u8> {
    certificates::issue(
        &Issuance {
            serial,
            subject: name,
            issuer: name,
            validity: AUTHORITY_VALIDITY,
            public_key: certificates::rsa_public_key(&ROOT_KEY),
            authority: true,
        },
        &ROOT_KEY,
    )
}

fn leaf(serial: &[u8], issuer: &str, validity: [u64; 2]) -> Vec<u8> {
    end_entity(
        serial,
        issuer,
        validity,
        certificates::rsa_public_key(&LEAF_KEY),
    )
}

fn end_entity(
    serial: &[u8],
    issuer: &str,
    validity: [u64; 2],
    public_key: SubjectPublicKeyInfoOwned,
) -> Vec<u8> {
    certificates::issue(
        &Issuance {
            serial,
            subject: LEAF_NAME,
            issuer,
            validity,
            public_key,
            authority: false,
        },
        &ROOT_KEY,
    )
}

fn keystore(
    label: &str,
    certificates: &[&[u8]],
    key: Option<&[u8]>,
    protection: Protection,
) -> Keystore {
    let password = randomness::password("keystore password");
    Keystore {
        pkcs12: keystore::pkcs12(label, certificates, key, protection, &password),
        password,
    }
}
