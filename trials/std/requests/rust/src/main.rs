//! `requests` in Rust, on `serde_json` and the crates of `std/uuid`, `std/decimal`, `std/time` and the others
//! (choice 4311). See ../../sg/requests.sg for what it does and prints.

use base64::prelude::{BASE64_URL_SAFE_NO_PAD, Engine};
use chrono::{DateTime, SubsecRound, Utc};
use icu_normalizer::ComposingNormalizerBorrowed;
use regex::Regex;
use rust_decimal::{Decimal, RoundingStrategy::MidpointNearestEven};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::process::exit;
use url::Url;
use uuid::Uuid;

const REQUESTS: u64 = 64;
/// An hour that is long past, and one that is far away.
const PAST: i64 = 1700000000;
const FAR_AWAY: i64 = 4102444800;

struct Request {
    address: String,
    token: String,
    body: String,
}

#[derive(Deserialize)]
struct Claims {
    sub: Uuid,
    scope: String,
    exp: i64,
}

#[derive(Deserialize)]
struct Item {
    sku: String,
    name: String,
    quantity: i64,
    price: Decimal,
}

#[derive(Deserialize)]
struct Order {
    customer: String,
    email: String,
    currency: String,
    coupon: Option<String>,
    items: Vec<Item>,
}

/// What is answered is lent from the order.
#[derive(Serialize)]
struct Line<'a> {
    sku: &'a str,
    name: &'a str,
    quantity: i64,
    price: Decimal,
    total: Decimal,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Reply<'a> {
    id: Uuid,
    link: String,
    created_at: DateTime<Utc>,
    shop: Uuid,
    customer_id: Uuid,
    customer: Cow<'a, str>,
    email: &'a str,
    currency: &'a str,
    coupon: Option<&'a str>,
    lines: Vec<Line<'a>>,
    net: Decimal,
    discount: Decimal,
    tax: Decimal,
    shipping: Decimal,
    total: Decimal,
}

#[derive(Serialize)]
struct Problem<'a> {
    status: u16,
    error: &'a str,
}

struct Answer {
    status: u16,
    total: Decimal,
    text: String,
}

/// SplitMix64 over a place, so that the numbers are the same in every language.
fn mixed(place: u64) -> u64 {
    let mut z = place.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

/// The id of version 4 whose bits are those of two places.
fn id_of(place: u64) -> Uuid {
    let high = mixed(place) & 0xFFFF_FFFF_FFFF_0FFF | 0x4000;
    let low = mixed(place + 1) & 0x3FFF_FFFF_FFFF_FFFF | 0x8000_0000_0000_0000;
    Uuid::from_u64_pair(high, low)
}

/// Why a request is refused, the eight in turn.
#[derive(Clone, Copy, PartialEq)]
enum Fault {
    Ended,
    NotAllowed,
    NotBase64,
    OtherPath,
    NotShop,
    CutBody,
    NoQuantity,
    CommaPrice,
}

const FAULTS: [Fault; 8] = [
    Fault::Ended,
    Fault::NotAllowed,
    Fault::NotBase64,
    Fault::OtherPath,
    Fault::NotShop,
    Fault::CutBody,
    Fault::NoQuantity,
    Fault::CommaPrice,
];

fn token_of(index: u64, fault: Option<Fault>) -> String {
    let place = 10000 + 10 * index;
    let scope = if fault == Some(Fault::NotAllowed) { "orders:read profile" } else { "orders:read orders:write profile" };
    let exp = if fault == Some(Fault::Ended) { PAST } else { FAR_AWAY };
    let sub = id_of(place);
    let claims = format!(r#"{{"iss":"https://login.example.com/","sub":"{sub}","scope":"{scope}","iat":1798102800,"exp":{exp}}}"#);
    let signature: Vec<u8> = (0..4).flat_map(|k| mixed(place + 2 + k).to_be_bytes()).collect();
    let mut middle = BASE64_URL_SAFE_NO_PAD.encode(claims);
    if fault == Some(Fault::NotBase64) {
        middle.replace_range(20..21, "!");
    }
    let head = BASE64_URL_SAFE_NO_PAD.encode(r#"{"alg":"HS256","typ":"JWT"}"#);
    format!("{head}.{middle}.{}", BASE64_URL_SAFE_NO_PAD.encode(signature))
}

fn address_of(index: u64, fault: Option<Fault>) -> String {
    let mut shop = id_of(20000 + 2 * index).to_string();
    if fault == Some(Fault::NotShop) {
        shop.replace_range(30..31, "x");
    }
    let last = if fault == Some(Fault::OtherPath) { "refunds" } else { "orders" };
    format!("https://api.example.com/v1/shops/{shop}/{last}?source=web&campaign=spring%20sale&page={index}")
}

fn body_of(index: u64, items: u64, fault: Option<Fault>) -> String {
    // One name in two as a Mac writes it: the letter, and then its mark.
    let customers = [
        "Ayşe Yılmaz",
        "Zoe\u{308} Bronte\u{308}",
        "Łukasz Żółć",
        "Ays\u{327}e C\u{327}elik",
        "Grace Hopper",
        "Ju\u{308}rgen Mu\u{308}ller",
        "Nguyễn Thị Hương",
        "Jose\u{301} Garci\u{301}a",
    ];
    let mails = ["ada", "grace.hopper", "linus", "ken+shop", "barbara", "dennis_r", "margaret", "alan"];
    let products = ["linen shirt", "cam bardak", "Kaffeemühle", "13\\\" screen", "notebook", "日本茶", "desk lamp", "wool socks"];
    let currencies = ["EUR", "GBP", "TRY", "USD"];
    let draw = mixed(index);
    let customer = customers[draw as usize % 8];
    let mail = mails[(draw >> 8) as usize % 8];
    let currency = currencies[(draw >> 16) as usize % 4];
    let coupon = if index % 2 == 0 { "null".to_string() } else { format!("\"SAVE{}\"", 5 + (draw >> 24) % 20) };
    let lines: Vec<String> = (0..items)
        .map(|k| {
            let d = mixed(30000 + index * items + k);
            let last = k == items - 1;
            let quantity = if last && fault == Some(Fault::NoQuantity) { 0 } else { 1 + (d >> 30) % 9 };
            let point = if last && fault == Some(Fault::CommaPrice) { ',' } else { '.' };
            let cents = 100 + (d >> 35) % 99900;
            format!(
                r#"{{"sku":"SKU-{}","name":"{}","quantity":{quantity},"price":"{}{point}{:02}"}}"#,
                d % 100000,
                products[(d >> 20) as usize % 8],
                cents / 100,
                cents % 100
            )
        })
        .collect();
    let end = if fault == Some(Fault::CutBody) { "" } else { "]}" };
    format!(
        r#"{{"customer":"{customer}","email":"{mail}{}@example.com","currency":"{currency}","coupon":{coupon},"items":[{}{end}"#,
        draw >> 54,
        lines.join(",")
    )
}

fn refused(status: u16, error: &str) -> Answer {
    Answer { status, total: Decimal::ZERO, text: serde_json::to_string(&Problem { status, error }).expect("a problem is JSON") }
}

/// The claims of a token of three parts, or `None` for a text that is none.
fn claims_of(token: &str) -> Option<Claims> {
    let mut parts = token.split('.');
    let (_, claims, signature) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || BASE64_URL_SAFE_NO_PAD.decode(signature).ok()?.len() != 32 {
        return None;
    }
    serde_json::from_slice(&BASE64_URL_SAFE_NO_PAD.decode(claims).ok()?).ok()
}

/// The shop of the address `/v1/shops/SHOP/orders`, or `None` for another.
fn shop_of(address: &str) -> Option<Uuid> {
    let url = Url::parse(address).ok()?;
    let mut parts = url.path_segments()?;
    if parts.next()? != "v1" || parts.next()? != "shops" {
        return None;
    }
    let shop = Uuid::parse_str(parts.next()?).ok()?;
    (parts.next()? == "orders" && parts.next().is_none()).then_some(shop)
}

impl Order {
    fn holds(&self, email: &Regex) -> bool {
        self.items.iter().all(|i| !i.sku.is_empty() && (1..=100).contains(&i.quantity) && i.price > Decimal::ZERO)
            && !self.items.is_empty()
            && email.is_match(&self.email)
    }
}

/// The share of the price a coupon takes off, `SAVE10` a tenth.
fn share_of(coupon: Option<&str>) -> Decimal {
    let percent = coupon.and_then(|c| c.strip_prefix("SAVE")).and_then(|n| n.parse().ok());
    Decimal::new(percent.unwrap_or(0), 2)
}

fn accepted(order: &Order, customer_id: Uuid, shop: Uuid, now: DateTime<Utc>) -> Answer {
    let id = Uuid::now_v7();
    let mut net = Decimal::ZERO;
    let mut lines = Vec::with_capacity(order.items.len());
    for item in &order.items {
        let total = item.price * Decimal::from(item.quantity);
        net += total;
        lines.push(Line { sku: &item.sku, name: &item.name, quantity: item.quantity, price: item.price, total });
    }
    let mut discount = (net * share_of(order.coupon.as_deref())).round_dp_with_strategy(2, MidpointNearestEven);
    // A product with nothing is written `0` otherwise.
    discount.rescale(2);
    let taxed = net - discount;
    let tax = (taxed * Decimal::new(20, 2)).round_dp_with_strategy(2, MidpointNearestEven);
    let shipping = if taxed >= Decimal::from(500) { Decimal::new(0, 2) } else { Decimal::new(750, 2) };
    let total = taxed + tax + shipping;
    let reply = Reply {
        id,
        link: format!("https://api.example.com/v1/shops/{shop}/orders/{id}"),
        created_at: now.trunc_subsecs(0),
        shop,
        customer_id,
        customer: ComposingNormalizerBorrowed::new_nfc().normalize(&order.customer),
        email: &order.email,
        currency: &order.currency,
        coupon: order.coupon.as_deref(),
        lines,
        net,
        discount,
        tax,
        shipping,
        total,
    };
    Answer { status: 201, total, text: serde_json::to_string(&reply).expect("a reply is JSON") }
}

fn answered(email: &Regex, request: &Request) -> Answer {
    let now = Utc::now();
    let Some(claims) = claims_of(&request.token).filter(|c| c.exp > now.timestamp()) else {
        return refused(401, "the token is not one, or has ended");
    };
    if !claims.scope.split(' ').any(|scope| scope == "orders:write") {
        return refused(403, "the token does not allow orders");
    }
    let Some(shop) = shop_of(&request.address) else {
        return refused(404, "there is no such address");
    };
    match serde_json::from_slice::<Order>(request.body.as_bytes()) {
        Ok(order) if order.holds(email) => accepted(&order, claims.sub, shop, now),
        Ok(_) => refused(422, "the order is not a whole one"),
        Err(_) => refused(400, "the body is not an order"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let (count, items, some) = match words[..] {
        [count, items, kind @ ("good" | "mixed")] => (count.parse().ok(), items.parse().unwrap_or(0), kind == "mixed"),
        _ => (None, 0, false),
    };
    let Some(count) = count.filter(|_| items > 0) else {
        eprintln!("usage: requests COUNT ITEMS good|mixed");
        exit(2);
    };
    let requests: Vec<Request> = (0..REQUESTS)
        .map(|index| {
            let fault = (some && index % 4 == 3).then(|| FAULTS[(index / 4 % 8) as usize]);
            Request { address: address_of(index, fault), token: token_of(index, fault), body: body_of(index, items, fault) }
        })
        .collect();
    let email = Regex::new(r"^[a-z0-9._+-]{1,64}@([a-z0-9-]+\.)+[a-z]{2,10}$").expect("the pattern is one");
    let statuses = [201, 400, 401, 403, 404, 422];
    let mut answers = [0; 6];
    let (mut bytes, mut sum, mut totals) = (0, 0u64, Decimal::ZERO);
    let count: usize = count;
    for i in 0..count {
        let answer = answered(&email, &requests[i % REQUESTS as usize]);
        answers[statuses.iter().position(|s| *s == answer.status).expect("a status is one of six")] += 1;
        let length = answer.text.len();
        bytes += length;
        sum += answer.text.as_bytes()[length - 1 - i % length.min(200)] as u64;
        totals += answer.total;
    }
    for (status, answers) in statuses.iter().zip(answers) {
        println!("{status} {answers}");
    }
    println!("bytes {bytes}\nsum {sum}\ntotals {totals:.2}");
}
