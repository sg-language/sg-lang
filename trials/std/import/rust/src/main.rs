//! `import` in Rust, on `serde_json` and the crates of `std/uuid`, `std/decimal`, `std/time` and the others
//! (choice 4310). See ../../sg/import.sg for what it does and prints.

use chrono::{DateTime, FixedOffset, NaiveDate};
use icu_normalizer::ComposingNormalizerBorrowed;
use regex::Regex;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process::exit;
use url::Url;
use uuid::Uuid;

const LONGEST_NOTE: usize = 4000;
const CURRENCIES: [&str; 4] = ["EUR", "GBP", "TRY", "USD"];

#[derive(Deserialize)]
struct Item {
    sku: String,
    quantity: i64,
    price: Decimal,
}

#[derive(Deserialize)]
struct Order {
    id: Uuid,
    at: DateTime<FixedOffset>,
    name: String,
    email: String,
    currency: String,
    amount: Decimal,
    referrer: Option<Url>,
    items: Vec<Item>,
    note: Option<String>,
}

#[derive(Default)]
struct Total {
    orders: i64,
    amount: Decimal,
}

#[derive(Default)]
struct Counts {
    orders: i64,
    refused: i64,
    refused_first: Vec<i64>,
    refused_sum: i64,
    least: Option<Uuid>,
    most: Option<Uuid>,
    direct: i64,
    days: HashMap<(NaiveDate, usize), Total>,
    sites: HashMap<String, i64>,
    customers: HashMap<String, i64>,
}

#[derive(Serialize)]
struct DayTotal {
    day: NaiveDate,
    currency: &'static str,
    orders: i64,
    amount: String,
}

#[derive(Serialize)]
struct Most {
    name: String,
    orders: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Summary {
    orders: i64,
    refused: i64,
    refused_first: Vec<i64>,
    refused_sum: i64,
    least: String,
    most: String,
    direct: i64,
    site_count: usize,
    customer_count: usize,
    days: Vec<DayTotal>,
    sites: Vec<Most>,
    customers: Vec<Most>,
}

impl Order {
    /// Whether the items are ones and make the amount.
    fn items_hold(&self) -> bool {
        let mut sum = Decimal::ZERO;
        for item in &self.items {
            if item.sku.is_empty() || item.quantity < 1 {
                return false;
            }
            sum += item.price * Decimal::from(item.quantity);
        }
        !self.items.is_empty() && sum == self.amount
    }
}

/// One more of `name`, which is copied only when it was not met before.
fn count(counted: &mut HashMap<String, i64>, name: &str) {
    match counted.get_mut(name) {
        Some(orders) => *orders += 1,
        None => {
            counted.insert(name.to_string(), 1);
        }
    }
}

impl Counts {
    /// Counts an order; `None`, and nothing counted, for one that is refused.
    fn take(&mut self, email: &Regex, nfc: &ComposingNormalizerBorrowed, order: &Order) -> Option<()> {
        if !email.is_match(&order.email) || order.note.as_ref().is_some_and(|n| n.len() > LONGEST_NOTE) || !order.items_hold() {
            return None;
        }
        let currency = CURRENCIES.iter().position(|c| *c == order.currency)?;
        match &order.referrer {
            None => self.direct += 1,
            Some(from) if matches!(from.scheme(), "http" | "https") => count(&mut self.sites, from.host_str()?),
            Some(_) => return None,
        }
        self.orders += 1;
        let day = self.days.entry((order.at.to_utc().date_naive(), currency)).or_default();
        day.orders += 1;
        day.amount += order.amount;
        count(&mut self.customers, &nfc.normalize(&order.name));
        self.least = Some(self.least.map_or(order.id, |id| id.min(order.id)));
        self.most = Some(self.most.map_or(order.id, |id| id.max(order.id)));
        Some(())
    }

    fn summary(self) -> Summary {
        let (site_count, customer_count) = (self.sites.len(), self.customers.len());
        let mut days: Vec<DayTotal> = self
            .days
            .into_iter()
            .map(|((day, currency), total)| DayTotal {
                day,
                currency: CURRENCIES[currency],
                orders: total.orders,
                amount: format!("{:.2}", total.amount),
            })
            .collect();
        days.sort_unstable_by(|a, b| a.day.cmp(&b.day).then(a.currency.cmp(b.currency)));
        Summary {
            orders: self.orders,
            refused: self.refused,
            refused_first: self.refused_first,
            refused_sum: self.refused_sum,
            least: self.least.map_or(String::new(), |id| id.to_string()),
            most: self.most.map_or(String::new(), |id| id.to_string()),
            direct: self.direct,
            site_count,
            customer_count,
            days,
            sites: ten(self.sites),
            customers: ten(self.customers),
        }
    }
}

/// The ten names with the most orders, the first by name where two have as many.
fn ten(counted: HashMap<String, i64>) -> Vec<Most> {
    let mut all: Vec<Most> = counted.into_iter().map(|(name, orders)| Most { name, orders }).collect();
    all.sort_unstable_by(|a, b| b.orders.cmp(&a.orders).then_with(|| a.name.cmp(&b.name)));
    all.truncate(10);
    all
}

fn import(path: &str) -> Result<(), Box<dyn Error>> {
    let email = Regex::new(r"^[a-z0-9._+-]{1,64}@([a-z0-9-]+\.)+[a-z]{2,10}$")?;
    let nfc = ComposingNormalizerBorrowed::new_nfc();
    let mut counts = Counts::default();
    let mut reader = BufReader::with_capacity(65536, File::open(path)?);
    let mut line = Vec::new();
    let mut number = 0;
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        number += 1;
        let order = serde_json::from_slice::<Order>(line.strip_suffix(b"\n").unwrap_or(&line)).ok();
        if order.and_then(|order| counts.take(&email, &nfc, &order)).is_none() {
            counts.refused += 1;
            counts.refused_sum += number;
            if counts.refused_first.len() < 10 {
                counts.refused_first.push(number);
            }
        }
    }
    println!("{}", serde_json::to_string(&counts.summary())?);
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [path] = &args[..] else {
        eprintln!("usage: import FILE");
        exit(2);
    };
    if let Err(e) = import(path) {
        eprintln!("import: {path}: {e}");
        exit(1);
    }
}
