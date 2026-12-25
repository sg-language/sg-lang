// `crypto` in Rust, on `ring` or, with the feature of that name, on `aws-lc-rs`, and `rustls-webpki` for the chains
// (choices 4042 to 4046, 4333). See ../sg/crypto.sg for what it prints.

#[cfg(feature = "aws-lc-rs")]
use aws_lc_rs as provider;
#[cfg(not(feature = "aws-lc-rs"))]
use ring as provider;

use provider::aead::{AES_128_GCM, AES_256_GCM, Aad, CHACHA20_POLY1305, LessSafeKey, Nonce, UnboundKey};
use provider::agreement::{self, EphemeralPrivateKey, UnparsedPublicKey, agree_ephemeral};
use provider::rand::SystemRandom;
use provider::signature::{self, EcdsaKeyPair, Ed25519KeyPair, KeyPair, RsaKeyPair};
use rustls_pki_types::{CertificateDer, PrivateKeyDer, ServerName, UnixTime, pem::PemObject};
use std::{path::Path, process::exit};

const USAGE: &str = "usage: crypto aead aes128|aes256|chacha20 SIZE MEGABYTES | agree x25519|p256|p384 COUNT | \
sign|verify ed25519|p256|p384|pss|pkcs1 SIZE COUNT KEY | keys COUNT KEY... | chain COUNT ROOTS LIST";

fn usage() -> ! {
    eprintln!("{USAGE}");
    exit(2);
}

fn fail(what: impl std::fmt::Display) -> ! {
    eprintln!("crypto: {what}");
    exit(1);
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

// The secret, `N` bytes long, as an array.
fn shared<const N: usize>(mine: EphemeralPrivateKey, way: &'static agreement::Algorithm, theirs: &[u8]) -> [u8; N] {
    let theirs = UnparsedPublicKey::new(way, theirs);
    #[cfg(feature = "aws-lc-rs")]
    return agree_ephemeral(mine, &theirs, provider::error::Unspecified, |s| Ok(s.try_into().unwrap())).expect("agreed");
    #[cfg(not(feature = "aws-lc-rs"))]
    agree_ephemeral(mine, &theirs, |s| s.try_into().unwrap()).expect("agreed")
}

fn agree<const N: usize>(way: &'static agreement::Algorithm, count: usize) {
    let random = SystemRandom::new();
    let mut same = 0;
    for _ in 0..count {
        let mine = EphemeralPrivateKey::generate(way, &random).expect("a key");
        let theirs = EphemeralPrivateKey::generate(way, &random).expect("a key");
        let my_value = mine.compute_public_key().expect("its value");
        let their_value = theirs.compute_public_key().expect("its value");
        let here: [u8; N] = shared(mine, way, their_value.as_ref());
        let there: [u8; N] = shared(theirs, way, my_value.as_ref());
        same += (here == there) as usize;
    }
    println!("secrets {count}\nthe same {same}");
}

fn message(number: usize, size: usize) -> Vec<u8> {
    let mut bytes = vec![7; size];
    bytes[..8].copy_from_slice(&(number as u64).to_be_bytes());
    bytes
}

// `ring`'s calls want the random numbers to read a key of ECDSA, those of `aws-lc-rs` do not.
fn ecdsa(way: &'static signature::EcdsaSigningAlgorithm, der: &[u8]) -> Option<EcdsaKeyPair> {
    #[cfg(feature = "aws-lc-rs")]
    return EcdsaKeyPair::from_pkcs8(way, der).ok();
    #[cfg(not(feature = "aws-lc-rs"))]
    EcdsaKeyPair::from_pkcs8(way, der, &SystemRandom::new()).ok()
}

enum Key {
    Ed25519(Ed25519KeyPair),
    P256(EcdsaKeyPair),
    P384(EcdsaKeyPair),
    Rsa(RsaKeyPair),
}

impl Key {
    // A key of whatever kind: each is tried in turn, as `any_supported_type` of rustls does.
    fn read(pem: &[u8]) -> Result<Key, String> {
        let der = PrivateKeyDer::from_pem_slice(pem).map_err(|e| e.to_string())?;
        let der = match &der {
            PrivateKeyDer::Pkcs1(der) => return RsaKeyPair::from_der(der.secret_pkcs1_der()).map(Key::Rsa).map_err(|e| e.to_string()),
            PrivateKeyDer::Pkcs8(der) => der.secret_pkcs8_der(),
            _ => return Err("not a key it reads".into()),
        };
        if let Ok(key) = RsaKeyPair::from_pkcs8(der) {
            return Ok(Key::Rsa(key));
        }
        if let Some(key) = ecdsa(&signature::ECDSA_P256_SHA256_ASN1_SIGNING, der) {
            return Ok(Key::P256(key));
        }
        if let Some(key) = ecdsa(&signature::ECDSA_P384_SHA384_ASN1_SIGNING, der) {
            return Ok(Key::P384(key));
        }
        Ed25519KeyPair::from_pkcs8_maybe_unchecked(der).map(Key::Ed25519).map_err(|e| e.to_string())
    }

    fn sign(&self, way: Way, random: &SystemRandom, text: &[u8]) -> Vec<u8> {
        match self {
            Key::Ed25519(key) => key.sign(text).as_ref().to_vec(),
            Key::P256(key) | Key::P384(key) => key.sign(random, text).expect("signed").as_ref().to_vec(),
            Key::Rsa(key) => {
                #[cfg(feature = "aws-lc-rs")]
                let length = key.public_modulus_len();
                #[cfg(not(feature = "aws-lc-rs"))]
                let length = key.public().modulus_len();
                let mut signature = vec![0; length];
                let padding: &dyn signature::RsaEncoding =
                    if way == Way::Pss { &signature::RSA_PSS_SHA256 } else { &signature::RSA_PKCS1_SHA256 };
                key.sign(padding, random, text, &mut signature).expect("signed");
                signature
            }
        }
    }

    fn open(&self) -> Vec<u8> {
        match self {
            Key::Ed25519(key) => key.public_key().as_ref().to_vec(),
            Key::P256(key) | Key::P384(key) => key.public_key().as_ref().to_vec(),
            Key::Rsa(key) => key.public_key().as_ref().to_vec(),
        }
    }

    // The public key as DER (SPKI).
    #[cfg(feature = "aws-lc-rs")]
    fn written(&self) -> Vec<u8> {
        use provider::encoding::AsDer;
        match self {
            Key::Ed25519(key) => key.public_key().as_der().expect("written").as_ref().to_vec(),
            Key::P256(key) | Key::P384(key) => key.public_key().as_der().expect("written").as_ref().to_vec(),
            Key::Rsa(key) => key.public_key().as_der().expect("written").as_ref().to_vec(),
        }
    }

    // `ring` has no such call, so who uses it writes what stands before the key by hand, as `rcgen` does. That of RSA
    // is for a modulus of 2,048 bits, the only one `keys` is given.
    #[cfg(not(feature = "aws-lc-rs"))]
    fn written(&self) -> Vec<u8> {
        let before: &[u8] = match self {
            Key::Ed25519(_) => b"\x30\x2a\x30\x05\x06\x03\x2b\x65\x70\x03\x21\x00",
            Key::P256(_) => b"\x30\x59\x30\x13\x06\x07\x2a\x86\x48\xce\x3d\x02\x01\x06\x08\x2a\x86\x48\xce\x3d\x03\x01\x07\x03\x42\x00",
            Key::P384(_) => b"\x30\x76\x30\x10\x06\x07\x2a\x86\x48\xce\x3d\x02\x01\x06\x05\x2b\x81\x04\x00\x22\x03\x62\x00",
            Key::Rsa(_) => {
                b"\x30\x82\x01\x22\x30\x0d\x06\x09\x2a\x86\x48\x86\xf7\x0d\x01\x01\x01\x05\x00\x03\x82\x01\x0f\x00"
            }
        };
        [before, &self.open()].concat()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Ed25519,
    P256,
    P384,
    Pss,
    Pkcs1,
}

impl Way {
    fn algorithm(self) -> &'static dyn signature::VerificationAlgorithm {
        match self {
            Way::Ed25519 => &signature::ED25519,
            Way::P256 => &signature::ECDSA_P256_SHA256_ASN1,
            Way::P384 => &signature::ECDSA_P384_SHA384_ASN1,
            Way::Pss => &signature::RSA_PSS_2048_8192_SHA256,
            Way::Pkcs1 => &signature::RSA_PKCS1_2048_8192_SHA256,
        }
    }
}

// A public key that many signatures are held to: read once with `aws-lc-rs`; `ring` has no key that was read, and reads it
// each time.
#[cfg(feature = "aws-lc-rs")]
struct Open(signature::ParsedPublicKey);
#[cfg(feature = "aws-lc-rs")]
impl Open {
    fn new(way: Way, key: &Key) -> Open {
        Open(signature::ParsedPublicKey::new(way.algorithm(), key.open()).expect("a key"))
    }
    fn good(&self, text: &[u8], signature: &[u8]) -> bool {
        self.0.verify_sig(text, signature).is_ok()
    }
}
#[cfg(not(feature = "aws-lc-rs"))]
struct Open(signature::UnparsedPublicKey<Vec<u8>>);
#[cfg(not(feature = "aws-lc-rs"))]
impl Open {
    fn new(way: Way, key: &Key) -> Open {
        Open(signature::UnparsedPublicKey::new(way.algorithm(), key.open()))
    }
    fn good(&self, text: &[u8], signature: &[u8]) -> bool {
        self.0.verify(text, signature).is_ok()
    }
}

fn sign(key: &Key, way: Way, size: usize, count: usize) {
    let random = SystemRandom::new();
    let mut text = message(0, size);
    let mut last = Vec::new();
    for i in 0..count {
        text[..8].copy_from_slice(&(i as u64).to_be_bytes());
        last = key.sign(way, &random, &text);
    }
    let good = count == 0 || Open::new(way, key).good(&text, &last);
    println!("signatures {count}\nthe last one good {good}");
}

fn verify(key: &Key, way: Way, size: usize, count: usize) {
    let random = SystemRandom::new();
    let open = Open::new(way, key);
    let messages: Vec<Vec<u8>> = (0..65).map(|i| message(i, size)).collect();
    let signatures: Vec<Vec<u8>> = messages[..64].iter().map(|text| key.sign(way, &random, text)).collect();
    let good = (0..count).filter(|i| open.good(&messages[i % 64], &signatures[i % 64])).count();
    let changed = open.good(&messages[64], &signatures[0]);
    println!("signatures {count}\ngood {good}\nof another message {changed}");
}

fn bytes_of(path: impl AsRef<Path>) -> Vec<u8> {
    let path = path.as_ref();
    std::fs::read(path).unwrap_or_else(|e| fail(format!("{}: {e}", path.display())))
}

fn keys(texts: &[Vec<u8>], count: usize) {
    let (mut bytes, mut sum) = (0, 0);
    for i in 0..count {
        let key = Key::read(&texts[i % texts.len()]).unwrap_or_else(|e| fail(e));
        let open = key.written();
        bytes += open.len();
        sum += open[open.len() / 2] as u64 + open[open.len() - 1] as u64;
    }
    println!("keys {count}\nbytes {bytes}\nsum {sum}");
}

// A chain as a server sends it, the certificate of its own first, and the name the client asked for.
struct Asked {
    name: String,
    chain: Vec<CertificateDer<'static>>,
}

// What rustls does with the certificates of a server: read, then held to the time, the roots and the name.
fn trusted(roots: &[rustls_pki_types::TrustAnchor<'_>], asked: &Asked) -> bool {
    let Ok(own) = webpki::EndEntityCert::try_from(&asked.chain[0]) else { return false };
    let usage = webpki::KeyUsage::server_auth();
    let Ok(name) = ServerName::try_from(asked.name.as_str()) else { return false };
    own.verify_for_usage(webpki::ALL_VERIFICATION_ALGS, roots, &asked.chain[1..], UnixTime::now(), usage, None, None).is_ok()
        && own.verify_is_valid_for_subject_name(&name).is_ok()
}

fn certificates(path: impl AsRef<Path>) -> Vec<CertificateDer<'static>> {
    CertificateDer::pem_slice_iter(&bytes_of(path)).collect::<Result<_, _>>().unwrap_or_else(|e| fail(e))
}

fn chains(roots_path: &str, list_path: &str, count: usize) {
    let held = certificates(roots_path);
    let roots: Vec<_> = held.iter().map(|der| webpki::anchor_from_trusted_cert(der).unwrap_or_else(|e| fail(e))).collect();
    let folder = Path::new(list_path).parent().unwrap_or(Path::new(""));
    let list = String::from_utf8(bytes_of(list_path)).unwrap_or_else(|e| fail(e));
    let all: Vec<Asked> = (list.lines().filter_map(|line| line.split_once(' ')))
        .map(|(name, file)| Asked { name: name.into(), chain: certificates(folder.join(file)) })
        .collect();
    let good = if all.is_empty() { 0 } else { (0..count).filter(|i| trusted(&roots, &all[i % all.len()])).count() };
    println!("chains {count}\ngood {good}");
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
        ["agree", "x25519", count] => agree::<32>(&agreement::X25519, number(count)),
        ["agree", "p256", count] => agree::<32>(&agreement::ECDH_P256, number(count)),
        ["agree", "p384", count] => agree::<48>(&agreement::ECDH_P384, number(count)),
        ["keys", count, first, ref more @ ..] => {
            let count = number(count);
            let texts: Vec<_> = [first].iter().chain(more).map(bytes_of).collect();
            keys(&texts, count);
        }
        ["chain", count, roots, list] => chains(roots, list, number(count)),
        [what @ ("sign" | "verify"), way, size, count, path] => {
            let (size, count) = (number(size), number(count));
            let way = match way {
                "ed25519" => Way::Ed25519,
                "p256" => Way::P256,
                "p384" => Way::P384,
                "pss" => Way::Pss,
                "pkcs1" => Way::Pkcs1,
                _ => usage(),
            };
            if !(8..=1048576).contains(&size) {
                usage();
            }
            let key = Key::read(&bytes_of(path)).unwrap_or_else(|e| fail(format!("{path}: {e}")));
            if what == "sign" { sign(&key, way, size, count) } else { verify(&key, way, size, count) }
        }
        _ => usage(),
    }
}
