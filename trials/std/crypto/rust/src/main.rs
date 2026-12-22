// `crypto` in Rust, on `ring` or, with the feature of that name, on `aws-lc-rs` (choices 4042 to
// 4046). See ../sg/crypto.sg for what it prints.

#[cfg(feature = "aws-lc-rs")]
use aws_lc_rs as provider;
#[cfg(not(feature = "aws-lc-rs"))]
use ring as provider;

use provider::aead::{AES_128_GCM, AES_256_GCM, Aad, CHACHA20_POLY1305, LessSafeKey, Nonce, UnboundKey};
use provider::agreement::{self, EphemeralPrivateKey, UnparsedPublicKey, agree_ephemeral};
use provider::rand::SystemRandom;
use provider::signature::{self, EcdsaKeyPair, Ed25519KeyPair, KeyPair, RsaKeyPair};
use rustls_pki_types::{PrivatePkcs8KeyDer, pem::PemObject};
use std::process::exit;

const USAGE: &str = "usage: crypto aead aes128|aes256|chacha20 SIZE MEGABYTES | agree x25519|p256 COUNT | \
sign ed25519|p256|rsa COUNT KEY | verify ed25519|p256|rsa COUNT KEY";

fn usage() -> ! {
    eprintln!("{USAGE}");
    exit(2);
}

fn aead(key: LessSafeKey, size: usize, megabytes: usize) {
    let mut buffer: Vec<u8> = (0..size).map(|i| (i * 31 + 7) as u8).collect();
    let pieces = megabytes * 1048576 / size;
    let (mut tags, mut sum) = (0u64, 0u64);
    for i in 0..pieces {
        let mut nonce = [0u8; 12];
        nonce[4..].copy_from_slice(&(i as u64).to_be_bytes());
        key.seal_in_place_append_tag(Nonce::assume_unique_for_key(nonce), Aad::empty(), &mut buffer).expect("sealed");
        tags += buffer[size + 15] as u64;
        key.open_in_place(Nonce::assume_unique_for_key(nonce), Aad::empty(), &mut buffer).expect("opened");
        buffer.truncate(size);
        sum += buffer[i % size] as u64;
    }
    println!("pieces {pieces}\ntags {tags}\nsum {sum}");
}

fn shared(mine: EphemeralPrivateKey, way: &'static agreement::Algorithm, theirs: &[u8]) -> [u8; 32] {
    let theirs = UnparsedPublicKey::new(way, theirs);
    #[cfg(feature = "aws-lc-rs")]
    return agree_ephemeral(mine, &theirs, provider::error::Unspecified, |s| Ok(s.try_into().unwrap())).expect("agreed");
    #[cfg(not(feature = "aws-lc-rs"))]
    agree_ephemeral(mine, &theirs, |s| s.try_into().unwrap()).expect("agreed")
}

fn agree(way: &'static agreement::Algorithm, count: usize) {
    let random = SystemRandom::new();
    let mut same = 0;
    for _ in 0..count {
        let mine = EphemeralPrivateKey::generate(way, &random).expect("a key");
        let theirs = EphemeralPrivateKey::generate(way, &random).expect("a key");
        let my_value = mine.compute_public_key().expect("its value");
        let their_value = theirs.compute_public_key().expect("its value");
        let here = shared(mine, way, their_value.as_ref());
        let there = shared(theirs, way, my_value.as_ref());
        same += (here == there) as usize;
    }
    println!("secrets {count}\nthe same {same}");
}

fn message(number: usize) -> [u8; 64] {
    let mut bytes = [7u8; 64];
    bytes[..8].copy_from_slice(&(number as u64).to_be_bytes());
    bytes
}

enum Key {
    Ed25519(Ed25519KeyPair),
    P256(EcdsaKeyPair),
    Rsa(RsaKeyPair),
}

impl Key {
    fn read(kind: &str, path: &str) -> Result<Key, String> {
        let der = PrivatePkcs8KeyDer::from_pem_file(path).map_err(|e| e.to_string())?;
        let der = der.secret_pkcs8_der();
        match kind {
            "ed25519" => Ed25519KeyPair::from_pkcs8_maybe_unchecked(der).map(Key::Ed25519),
            #[cfg(feature = "aws-lc-rs")]
            "p256" => EcdsaKeyPair::from_pkcs8(&signature::ECDSA_P256_SHA256_ASN1_SIGNING, der).map(Key::P256),
            #[cfg(not(feature = "aws-lc-rs"))]
            "p256" => {
                EcdsaKeyPair::from_pkcs8(&signature::ECDSA_P256_SHA256_ASN1_SIGNING, der, &SystemRandom::new()).map(Key::P256)
            }
            _ => RsaKeyPair::from_pkcs8(der).map(Key::Rsa),
        }
        .map_err(|e| e.to_string())
    }

    fn sign(&self, random: &SystemRandom, text: &[u8]) -> Vec<u8> {
        match self {
            Key::Ed25519(key) => key.sign(text).as_ref().to_vec(),
            Key::P256(key) => key.sign(random, text).expect("signed").as_ref().to_vec(),
            Key::Rsa(key) => {
                #[cfg(feature = "aws-lc-rs")]
                let length = key.public_modulus_len();
                #[cfg(not(feature = "aws-lc-rs"))]
                let length = key.public().modulus_len();
                let mut signature = vec![0; length];
                key.sign(&signature::RSA_PSS_SHA256, random, text, &mut signature).expect("signed");
                signature
            }
        }
    }

    fn open(&self) -> signature::UnparsedPublicKey<Vec<u8>> {
        match self {
            Key::Ed25519(key) => {
                signature::UnparsedPublicKey::new(&signature::ED25519, key.public_key().as_ref().to_vec())
            }
            Key::P256(key) => {
                signature::UnparsedPublicKey::new(&signature::ECDSA_P256_SHA256_ASN1, key.public_key().as_ref().to_vec())
            }
            Key::Rsa(key) => signature::UnparsedPublicKey::new(
                &signature::RSA_PSS_2048_8192_SHA256,
                key.public_key().as_ref().to_vec(),
            ),
        }
    }
}

fn sign(key: &Key, count: usize) {
    let random = SystemRandom::new();
    let mut last = Vec::new();
    for i in 0..count {
        last = key.sign(&random, &message(i));
    }
    let good = count == 0 || key.open().verify(&message(count - 1), &last).is_ok();
    println!("signatures {count}\nthe last one good {good}");
}

fn verify(key: &Key, count: usize) {
    let random = SystemRandom::new();
    let open = key.open();
    let signatures: Vec<Vec<u8>> = (0..64).map(|i| key.sign(&random, &message(i))).collect();
    let good = (0..count).filter(|i| open.verify(&message(i % 64), &signatures[i % 64]).is_ok()).count();
    let changed = open.verify(&message(64), &signatures[0]).is_ok();
    println!("signatures {count}\ngood {good}\nof another message {changed}");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let number = |text: &str| text.parse::<usize>().unwrap_or_else(|_| usage());
    match words[..] {
        ["aead", cipher, size, megabytes] => {
            let (size, megabytes) = (number(size), number(megabytes));
            if size == 0 || size > 1048576 {
                usage();
            }
            let (way, secret): (_, &[u8]) = match cipher {
                "aes128" => (&AES_128_GCM, &[1; 16]),
                "aes256" => (&AES_256_GCM, &[1; 32]),
                "chacha20" => (&CHACHA20_POLY1305, &[1; 32]),
                _ => usage(),
            };
            aead(LessSafeKey::new(UnboundKey::new(way, secret).expect("a key")), size, megabytes);
        }
        ["agree", "x25519", count] => agree(&agreement::X25519, number(count)),
        ["agree", "p256", count] => agree(&agreement::ECDH_P256, number(count)),
        [way @ ("sign" | "verify"), kind @ ("ed25519" | "p256" | "rsa"), count, path] => {
            let count = number(count);
            let key = Key::read(kind, path).unwrap_or_else(|e| {
                eprintln!("crypto: {path}: {e}");
                exit(1);
            });
            if way == "sign" { sign(&key, count) } else { verify(&key, count) }
        }
        _ => usage(),
    }
}
