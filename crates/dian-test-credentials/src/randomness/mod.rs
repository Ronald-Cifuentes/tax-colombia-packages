use std::fmt::Write;

use chacha20::ChaCha20Rng;
use chacha20::rand_core::{Rng, SeedableRng};
use rsa::PrivateKey;
use rsa::pkcs1v15::SigningKey;
use sha2::{Digest, Sha256};

const RSA_BITS: usize = 2048;

pub(crate) fn seeded(label: &str) -> ChaCha20Rng {
    ChaCha20Rng::from_seed(Sha256::digest(format!("dian-test-credentials/{label}")).into())
}

pub(crate) fn rsa_key(label: &str) -> SigningKey<Sha256> {
    SigningKey::new(PrivateKey::new(&mut seeded(label), RSA_BITS).expect("RSA key generation"))
}

pub(crate) fn password(label: &str) -> String {
    let mut bytes = [0; 16];
    seeded(label).fill_bytes(&mut bytes);
    hex(&bytes)
}

#[must_use]
pub fn random_secret() -> String {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).expect("operating system randomness");
    hex(&bytes)
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut text, byte| {
            write!(text, "{byte:02x}").expect("writing to a string");
            text
        })
}
