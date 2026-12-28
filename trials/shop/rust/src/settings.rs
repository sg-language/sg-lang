//! What the program is told by its environment (README.md, "The settings").

use reqwest::Url;
use std::path::PathBuf;
use std::time::Duration;

pub struct Settings {
    pub port: u16,
    pub database: String,
    pub connections: usize,
    pub folder: PathBuf,
    pub payments: Url,
    pub certificate: PathBuf,
    pub key: PathBuf,
    pub secret: [u8; 32],
    /// The file of the log; without it, the standard error.
    pub log: Option<PathBuf>,
    pub drain: Duration,
    /// Whether a request may ask for a panic.
    pub trial: bool,
}

impl Settings {
    pub fn of(environment: impl Fn(&str) -> Option<String>) -> Result<Settings, String> {
        let maybe = |name: &str| environment(name).filter(|value| !value.is_empty());
        let given = |name: &str| maybe(name).ok_or(format!("{name} is not set"));
        let number = |name: &str, otherwise: Option<u64>, least: u64, most: u64| match (maybe(name), otherwise) {
            (None, Some(otherwise)) => Ok(otherwise),
            (text, _) => text
                .and_then(|text| text.parse().ok())
                .filter(|value| (least..=most).contains(value))
                .ok_or(format!("{name} is not a number from {least} to {most}")),
        };
        let mut secret = [0; 32];
        hex::decode_to_slice(given("SHOP_SECRET")?, &mut secret).map_err(|_| "SHOP_SECRET is not 64 digits of hex")?;
        Ok(Settings {
            port: number("SHOP_PORT", None, 1, 65535)? as u16,
            database: given("SHOP_DATABASE")?,
            connections: number("SHOP_CONNECTIONS", Some(20), 1, 10_000)? as usize,
            folder: given("SHOP_FOLDER")?.into(),
            payments: maybe("SHOP_PAYMENTS")
                .unwrap_or("http://127.0.0.1:9000".into())
                .parse::<Url>()
                .ok()
                .filter(Url::has_host)
                .ok_or("SHOP_PAYMENTS is not an address")?,
            certificate: given("SHOP_CERTIFICATE")?.into(),
            key: given("SHOP_KEY")?.into(),
            secret,
            log: maybe("SHOP_LOG").map(PathBuf::from),
            drain: Duration::from_millis(number("SHOP_DRAIN", Some(0), 0, 600_000)?),
            trial: maybe("SHOP_TRIAL").as_deref() == Some("1"),
        })
    }
}
