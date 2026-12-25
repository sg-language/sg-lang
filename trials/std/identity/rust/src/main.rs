// `identity` in Rust, on `jsonwebtoken` (choice 4335). See ../sg/identity.sg for what it does and prints.

use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, decode_header, encode, errors::ErrorKind};
use serde::{Deserialize, Serialize};
use std::{fmt::Display, path::Path, process::exit, time::SystemTime};

const ISSUER: &str = "https://accounts.example.com";
const AUDIENCE: &str = "https://api.example.com";

#[derive(Deserialize)]
struct Account {
    id: String,
    name: String,
    email: String,
    roles: Vec<String>,
    scope: String,
}

#[derive(Serialize)]
struct Claims<'a> {
    iss: &'a str,
    aud: &'a str,
    sub: &'a str,
    iat: u64,
    exp: u64,
    name: &'a str,
    email: &'a str,
    roles: &'a [String],
    scope: &'a str,
}

/// The claims as they come back, each a text of the program's own.
#[derive(Deserialize)]
#[allow(dead_code)]
struct Found {
    iss: String,
    aud: String,
    sub: String,
    iat: u64,
    exp: u64,
    name: String,
    email: String,
    roles: Vec<String>,
    scope: String,
}

struct Key {
    id: String,
    way: Algorithm,
    secret: EncodingKey,
    open: DecodingKey,
    validation: Validation,
}

fn fail(what: impl Display) -> ! {
    eprintln!("identity: {what}");
    exit(1);
}

fn usage() -> ! {
    eprintln!("usage: identity KEYS ACCOUNTS COUNT CHECKS EVERY");
    exit(2);
}

fn text_of(path: impl AsRef<Path>) -> String {
    let path = path.as_ref();
    std::fs::read_to_string(path).unwrap_or_else(|e| fail(format!("{}: {e}", path.display())))
}

fn keys_of(path: &str) -> Vec<Key> {
    let folder = Path::new(path).parent().unwrap_or(Path::new(""));
    let key = |line: &str| {
        let words: Vec<&str> = line.split_whitespace().collect();
        let [id, way, secret, open] = words[..] else { fail(format!("{path}: a line is a name, ES256 or RS256, and two files")) };
        let (secret, open) = (text_of(folder.join(secret)), text_of(folder.join(open)));
        let (way, secret, open) = match way {
            "ES256" => (Algorithm::ES256, EncodingKey::from_ec_pem(secret.as_bytes()), DecodingKey::from_ec_pem(open.as_bytes())),
            "RS256" => (Algorithm::RS256, EncodingKey::from_rsa_pem(secret.as_bytes()), DecodingKey::from_rsa_pem(open.as_bytes())),
            _ => fail(format!("{path}: a line is a name, ES256 or RS256, and two files")),
        };
        let mut validation = Validation::new(way);
        validation.leeway = 0;
        validation.set_audience(&[AUDIENCE]);
        validation.set_issuer(&[ISSUER]);
        validation.set_required_spec_claims(&["exp", "aud", "iss"]);
        Key { id: id.into(), way, secret: secret.unwrap_or_else(|e| fail(e)), open: open.unwrap_or_else(|e| fail(e)), validation }
    };
    text_of(path).lines().map(key).collect()
}

fn now() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).expect("after 1970").as_secs()
}

fn issue(key: &Key, id: &str, claims: &Claims) -> String {
    let mut header = Header::new(key.way);
    header.kid = Some(id.into());
    encode(&header, claims, &key.secret).unwrap_or_else(|e| fail(e))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [keys, accounts_path, count, checks, every] = &args[..] else { usage() };
    let number = |text: &str| text.parse::<usize>().unwrap_or_else(|_| usage());
    let (count, checks, every) = (number(count), number(checks), number(every));
    let keys = keys_of(keys);
    let accounts: Vec<Account> =
        text_of(accounts_path).lines().map(|line| serde_json::from_str(line).unwrap_or_else(|e| fail(e))).collect();
    if keys.is_empty() || accounts.is_empty() {
        fail("no key or no account");
    }
    let (mut bytes, mut good, mut writing) = (0, 0, 0);
    let (mut signatures, mut over, mut unknown, mut elsewhere) = (0, 0, 0, 0);
    for i in 0..count {
        // 0 for a good one, else 1 to 4.
        let fault = if every > 0 && i % every == every - 1 { i / every % 4 + 1 } else { 0 };
        let key = &keys[i % keys.len()];
        let account = &accounts[i % accounts.len()];
        let from = if fault == 2 { now() - 7200 } else { now() };
        let claims = Claims {
            iss: ISSUER,
            aud: if fault == 4 { "https://shop.example.com" } else { AUDIENCE },
            sub: &account.id,
            iat: from,
            exp: from + 3600,
            name: &account.name,
            email: &account.email,
            roles: &account.roles,
            scope: &account.scope,
        };
        let mut token = issue(key, if fault == 3 { "2020-01" } else { &key.id }, &claims);
        if fault == 1 {
            let at = token.rfind('.').expect("a token") + 1;
            let other = if &token[at..at + 1] == "A" { "B" } else { "A" };
            token.replace_range(at..at + 1, other);
        }
        bytes += token.len();
        for _ in 0..checks {
            let header = decode_header(&token).unwrap_or_else(|e| fail(e));
            let Some(key) = keys.iter().find(|key| Some(&key.id) == header.kid.as_ref()) else {
                unknown += 1;
                continue;
            };
            match decode::<Found>(&token, &key.open, &key.validation) {
                Ok(found) => {
                    good += 1;
                    writing += found.claims.scope.split(' ').any(|word| word == "orders:write") as usize;
                }
                Err(e) => match e.kind() {
                    ErrorKind::InvalidSignature | ErrorKind::InvalidAlgorithm => signatures += 1,
                    ErrorKind::ExpiredSignature => over += 1,
                    ErrorKind::InvalidAudience | ErrorKind::InvalidIssuer => elsewhere += 1,
                    _ => fail(e),
                },
            }
        }
    }
    println!("tokens {count}\nbytes {bytes}\ngood {good}\nthat may write {writing}");
    println!("refused: signature {signatures}, over {over}, key {unknown}, not for us {elsewhere}");
}
