//! The service that takes payments (README.md, "The order and the payment").

use reqwest::{Client, StatusCode, Url};
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub struct Payments {
    client: Client,
    charges: Url,
}

#[derive(Serialize)]
pub struct Charge<'a> {
    pub order: i64,
    pub amount: i64,
    pub card: &'a str,
}

#[derive(Deserialize)]
struct Charged {
    id: String,
}

/// What the other service said of a charge.
pub enum Said {
    Paid(String),
    Refused,
    /// Whether the card was charged is not known.
    Unknown,
}

impl Payments {
    pub fn new(address: &Url) -> Payments {
        let mut charges = address.clone();
        charges.path_segments_mut().expect("an address with a host has a path").pop_if_empty().push("charges");
        let client = Client::builder().timeout(Duration::from_secs(3)).build().expect("nothing is asked of it that it does not have");
        Payments { client, charges }
    }

    /// Asks for a charge once for each attempt.
    pub async fn charge(&self, charge: Charge<'_>, attempt: i32) -> Said {
        let key = format!("order-{}-{attempt}", charge.order);
        let Ok(answer) = self.client.post(self.charges.clone()).header("idempotency-key", key).json(&charge).send().await else {
            return Said::Unknown;
        };
        match answer.status() {
            StatusCode::OK => match answer.json::<Charged>().await {
                Ok(Charged { id }) if !id.is_empty() => Said::Paid(id),
                _ => Said::Unknown,
            },
            StatusCode::PAYMENT_REQUIRED => Said::Refused,
            _ => Said::Unknown,
        }
    }
}
