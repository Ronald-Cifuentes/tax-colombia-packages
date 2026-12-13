use cbc::cipher::block_padding::Pkcs7;
use cbc::cipher::{BlockCipherEncrypt, BlockModeEncrypt, KeyInit, KeyIvInit};
use chacha20::ChaCha20Rng;
use chacha20::rand_core::Rng;
use const_oid::ObjectIdentifier;
use const_oid::db::rfc2985::PKCS_9_AT_LOCAL_KEY_ID;
use const_oid::db::rfc5911::{ID_DATA, ID_ENCRYPTED_DATA};
use const_oid::db::rfc5912::{ID_SHA_1, ID_SHA_256};
use der::asn1::{OctetString, SetOfVec};
use der::{Any, Encode};
use des::TdesEde3;
use hmac::digest::block_api::EagerHash;
use hmac::digest::{Digest, FixedOutputReset, OutputSizeUser};
use hmac::{Hmac, Mac};
use pkcs5::pbes2;
use pkcs12::cms::content_info::{CmsVersion, ContentInfo};
use pkcs12::cms::encrypted_data::EncryptedData;
use pkcs12::cms::enveloped_data::EncryptedContentInfo;
use pkcs12::kdf::{Pkcs12KeyType, derive_key_utf8};
use pkcs12::pbe_params::{EncryptedPrivateKeyInfo, Pkcs12PbeParams};
use pkcs12::pfx::{Pfx, Version};
use pkcs12::{
    CertBag, DigestInfo, MacData, PKCS_12_CERT_BAG_OID,
    PKCS_12_PBE_WITH_SHAAND3_KEY_TRIPLE_DES_CBC, PKCS_12_PBEWITH_SHAAND40_BIT_RC2_CBC,
    PKCS_12_PKCS8_KEY_BAG_OID, PKCS_12_X509_CERT_OID, SafeBag,
};
use rc2::Rc2;
use sha1::Sha1;
use sha2::Sha256;
use spki::AlgorithmIdentifierOwned;
use x509_cert::attr::{Attribute, Attributes};

use crate::randomness::seeded;

const ITERATIONS: i32 = 2048;

#[derive(Clone, Copy)]
pub(crate) enum Protection {
    Modern,
    Legacy,
}

#[derive(Clone, Copy)]
enum Cipher {
    Aes256,
    Rc2Bits40,
    TripleDes,
}

pub(crate) fn pkcs12(
    label: &str,
    certificates: &[&[u8]],
    key: Option<&[u8]>,
    protection: Protection,
    password: &str,
) -> Vec<u8> {
    let mut randomness = seeded(label);
    let (certificate_cipher, key_cipher) = match protection {
        Protection::Modern => (Cipher::Aes256, Cipher::Aes256),
        Protection::Legacy => (Cipher::Rc2Bits40, Cipher::TripleDes),
    };
    let local_key_id = Sha1::digest(certificates[0]);
    let certificate_bags: Vec<SafeBag> = certificates
        .iter()
        .enumerate()
        .map(|(position, certificate)| SafeBag {
            bag_id: PKCS_12_CERT_BAG_OID,
            bag_value: CertBag {
                cert_id: PKCS_12_X509_CERT_OID,
                cert_value: OctetString::new(*certificate).expect("certificate octets"),
            }
            .to_der()
            .expect("certificate bag"),
            bag_attributes: key
                .filter(|_| position == 0)
                .map(|_| attributes(&local_key_id)),
        })
        .collect();
    let (algorithm, encrypted) = encrypt(
        certificate_cipher,
        &mut randomness,
        password,
        &certificate_bags.to_der().expect("certificate bags"),
    );
    let encrypted_data = EncryptedData {
        version: CmsVersion::V0,
        enc_content_info: EncryptedContentInfo {
            content_type: ID_DATA,
            content_enc_alg: algorithm,
            encrypted_content: Some(OctetString::new(encrypted).expect("encrypted certificates")),
        },
        unprotected_attrs: None,
    };
    let mut safes = vec![ContentInfo {
        content_type: ID_ENCRYPTED_DATA,
        content: Any::encode_from(&encrypted_data).expect("encrypted data"),
    }];
    if let Some(key) = key {
        let (algorithm, encrypted) = encrypt(key_cipher, &mut randomness, password, key);
        let key_bag = SafeBag {
            bag_id: PKCS_12_PKCS8_KEY_BAG_OID,
            bag_value: EncryptedPrivateKeyInfo {
                encryption_algorithm: algorithm,
                encrypted_data: OctetString::new(encrypted).expect("encrypted key"),
            }
            .to_der()
            .expect("shrouded key bag"),
            bag_attributes: Some(attributes(&local_key_id)),
        };
        safes.push(data(&vec![key_bag].to_der().expect("key bags")));
    }
    let authenticated_safe = safes.to_der().expect("authenticated safe");
    let mut salt = [0; 16];
    randomness.fill_bytes(&mut salt);
    let (digest_algorithm, digest) = match protection {
        Protection::Modern => (
            ID_SHA_256,
            mac::<Sha256>(&authenticated_safe, password, &salt),
        ),
        Protection::Legacy => (ID_SHA_1, mac::<Sha1>(&authenticated_safe, password, &salt)),
    };
    Pfx {
        version: Version::V3,
        auth_safe: data(&authenticated_safe),
        mac_data: Some(MacData {
            mac: DigestInfo {
                algorithm: AlgorithmIdentifierOwned {
                    oid: digest_algorithm,
                    parameters: None,
                },
                digest: OctetString::new(digest).expect("MAC digest"),
            },
            mac_salt: OctetString::new(salt).expect("MAC salt"),
            iterations: ITERATIONS,
        }),
    }
    .to_der()
    .expect("PKCS#12 keystore")
}

fn data(content: &[u8]) -> ContentInfo {
    ContentInfo {
        content_type: ID_DATA,
        content: Any::encode_from(&OctetString::new(content).expect("data octets"))
            .expect("data content"),
    }
}

fn attributes(local_key_id: &[u8]) -> Attributes {
    let value = Any::encode_from(&OctetString::new(local_key_id).expect("local key id"))
        .expect("local key id value");
    SetOfVec::try_from(vec![Attribute {
        oid: PKCS_9_AT_LOCAL_KEY_ID,
        values: SetOfVec::try_from(vec![value]).expect("local key id values"),
    }])
    .expect("bag attributes")
}

fn encrypt(
    cipher: Cipher,
    randomness: &mut ChaCha20Rng,
    password: &str,
    plaintext: &[u8],
) -> (AlgorithmIdentifierOwned, Vec<u8>) {
    match cipher {
        Cipher::Aes256 => {
            let mut salt = [0; 16];
            let mut iv = [0; 16];
            randomness.fill_bytes(&mut salt);
            randomness.fill_bytes(&mut iv);
            let parameters = pbes2::Parameters::generate_pbkdf2_sha256_aes256cbc(
                ITERATIONS.unsigned_abs(),
                &salt,
                iv,
            )
            .expect("PBES2 parameters");
            let encrypted = parameters
                .encrypt(password, plaintext)
                .expect("PBES2 encryption");
            let algorithm = AlgorithmIdentifierOwned {
                oid: pbes2::PBES2_OID,
                parameters: Some(Any::encode_from(&parameters).expect("PBES2 parameters")),
            };
            (algorithm, encrypted)
        }
        Cipher::Rc2Bits40 => password_based::<Rc2>(
            PKCS_12_PBEWITH_SHAAND40_BIT_RC2_CBC,
            5,
            randomness,
            password,
            plaintext,
        ),
        Cipher::TripleDes => password_based::<TdesEde3>(
            PKCS_12_PBE_WITH_SHAAND3_KEY_TRIPLE_DES_CBC,
            24,
            randomness,
            password,
            plaintext,
        ),
    }
}

fn password_based<C: BlockCipherEncrypt + KeyInit>(
    oid: ObjectIdentifier,
    key_length: usize,
    randomness: &mut ChaCha20Rng,
    password: &str,
    plaintext: &[u8],
) -> (AlgorithmIdentifierOwned, Vec<u8>) {
    let mut salt = [0; 8];
    randomness.fill_bytes(&mut salt);
    let derive = |usage, length| {
        derive_key_utf8::<Sha1>(password, &salt, usage, ITERATIONS, length)
            .expect("PKCS#12 key derivation")
    };
    let key = derive(Pkcs12KeyType::EncryptionKey, key_length);
    let iv = derive(Pkcs12KeyType::Iv, 8);
    let encrypted = cbc::Encryptor::<C>::new_from_slices(&key, &iv)
        .expect("cipher key and IV")
        .encrypt_padded_vec::<Pkcs7>(plaintext);
    let parameters = Pkcs12PbeParams {
        salt: OctetString::new(salt).expect("PBE salt"),
        iterations: ITERATIONS,
    };
    let algorithm = AlgorithmIdentifierOwned {
        oid,
        parameters: Some(Any::encode_from(&parameters).expect("PBE parameters")),
    };
    (algorithm, encrypted)
}

fn mac<D>(content: &[u8], password: &str, salt: &[u8]) -> Vec<u8>
where
    D: Digest + FixedOutputReset + EagerHash,
    Hmac<D>: KeyInit + Mac,
{
    let key = derive_key_utf8::<D>(
        password,
        salt,
        Pkcs12KeyType::Mac,
        ITERATIONS,
        <D as OutputSizeUser>::output_size(),
    )
    .expect("MAC key derivation");
    let mut mac = <Hmac<D> as KeyInit>::new_from_slice(&key).expect("MAC key");
    mac.update(content);
    mac.finalize().into_bytes().to_vec()
}
