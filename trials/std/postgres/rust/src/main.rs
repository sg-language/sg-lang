//! `postgres` in Rust: a server of PostgreSQL asked over one connection (choice 4505). See ../sg/main.sg for what each command does and
//! prints. `with_tokio.rs` asks with `tokio-postgres`, and `with_sqlx.rs`, built with the feature `sqlx`, with `sqlx`. Here is what the
//! two share: what a row is read into, what is added up of it, and the command line.

use chrono::{DateTime, NaiveDate, NaiveTime, Timelike, Utc};
use rust_decimal::{Decimal, prelude::ToPrimitive};
use serde::Deserialize;
use std::time::Duration;
use uuid::Uuid;

#[cfg(not(feature = "sqlx"))]
mod with_tokio;
#[cfg(not(feature = "sqlx"))]
use with_tokio as library;
#[cfg(feature = "sqlx")]
mod with_sqlx;
#[cfg(feature = "sqlx")]
use with_sqlx as library;

const USAGE: &str = "usage: postgres server DB | one DB TIMES | statements DB COUNT TIMES | rows DB TIMES | wide DB TIMES | typed DB TIMES | broad DB TIMES | insert DB ROWS | insert-each DB ROWS | batch DB ROWS SIZE | mixed DB BATCHES | transfer DB TIMES | conflicts DB TASKS TIMES | texts DB TIMES | documents DB TIMES | limit DB TIMES | cut DB TIMES";

pub type Failure = Box<dyn std::error::Error + Send + Sync>;

/// 2023-11-14T22:13:20Z, where the moments of the rows begin.
pub const START: i64 = 1_700_000_000_000;
/// How many accounts and tellers a branch of `pgbench` has.
pub const ACCOUNTS: i64 = 100_000;
pub const TELLERS: i64 = 10;

pub const SELECT_NUMBER: &str = "select id, number from numbers where id = $1";
pub const SELECT_EVENTS: &str = "select id, customer, amount, note, created from events";
pub const SELECT_ENTRIES: &str = "select id, token, amount, day, at, created, details, marks, note, paid from entries";
pub const SELECT_PRODUCTS: &str = "select id, name, category, price, stock, weight, active, created from products order by id";
pub const SELECT_BROAD: &str = "select * from broad where id = $1";
pub const INSERT_EVENT: &str = "insert into events (id, customer, amount, note, created) values ($1, $2, $3, $4, $5)";
pub const INSERT_ORDER: &str = "insert into orders (customer, amount, note, created) values ($1, $2, $3, $4) returning id";
pub const COUNT_BRANCHES: &str = "select count(*) from pgbench_branches";
pub const UPDATE_ACCOUNT: &str = "update pgbench_accounts set abalance = abalance + $1 where aid = $2";
pub const SELECT_ACCOUNT: &str = "select abalance from pgbench_accounts where aid = $1";
pub const UPDATE_TELLER: &str = "update pgbench_tellers set tbalance = tbalance + $1 where tid = $2";
pub const UPDATE_BRANCH: &str = "update pgbench_branches set bbalance = bbalance + $1 where bid = $2";
pub const INSERT_HISTORY: &str = "insert into pgbench_history (tid, bid, aid, delta, mtime) values ($1, $2, $3, $4, current_timestamp)";
pub const SELECT_TEXT: &str = "select body from texts where id = $1";
pub const SELECT_DOCUMENT: &str = "select body from documents where id = $1";

/// How long a command may take where the case asks for a limit.
pub const ENOUGH: Duration = Duration::from_secs(5);

/// Numbers that look drawn, the same in each language: those of Park and Miller.
pub struct Drawn(i64);

impl Drawn {
    pub fn from(seed: i64) -> Drawn {
        Drawn(seed * 7919 + 1)
    }

    /// One from 0 to `most`, without it.
    pub fn below(&mut self, most: i64) -> i64 {
        self.0 = self.0 * 48271 % 2147483647;
        self.0 % most
    }
}

#[derive(Default)]
pub struct Numbers {
    rows: i64,
    sum: i64,
}

impl Numbers {
    pub fn add(&mut self, id: i32, number: i32) {
        self.rows += 1;
        self.sum += id as i64 + number as i64;
    }

    pub fn show(&self) {
        println!("rows {}\nsum {}", self.rows, self.sum);
    }
}

pub struct Event {
    pub id: i64,
    pub customer: i32,
    pub amount: f64,
    pub note: String,
    pub created: DateTime<Utc>,
}

impl Event {
    /// The event `id`, counted from 1, as the server's own have it.
    pub fn of(id: i64) -> Event {
        let drawn = (id - 1) * 2654435761 % 4294967296;
        Event {
            id,
            customer: (drawn % 100000) as i32,
            amount: (drawn % 1000000) as f64 / 100.0,
            note: format!("order {id} of a customer"),
            created: DateTime::from_timestamp_millis(START + drawn).expect("a moment of this century"),
        }
    }
}

#[derive(Default)]
pub struct Events {
    rows: i64,
    ids: i64,
    customers: i64,
    cents: i64,
    bytes: usize,
    moments: i64,
}

impl Events {
    pub fn add(&mut self, id: i64, customer: i32, amount: f64, note: &str, created: DateTime<Utc>) {
        self.rows += 1;
        self.ids += id;
        self.customers += customer as i64;
        self.cents += (amount * 100.0 + 0.5) as i64;
        self.bytes += note.len();
        self.moments += created.timestamp_millis() - START;
    }

    pub fn show(&self) {
        println!("rows {}\nids {}\ncustomers {}\ncents {}\nbytes {}\nmoments {}", self.rows, self.ids, self.customers, self.cents, self.bytes, self.moments);
    }
}

#[derive(Deserialize)]
pub struct Details {
    kind: String,
    size: i64,
    ready: bool,
}

/// A row of `entries`, its note left in the row it was read from.
pub struct Entry<'a> {
    pub id: i64,
    pub token: Option<Uuid>,
    pub amount: Option<Decimal>,
    pub day: Option<NaiveDate>,
    pub at: Option<NaiveTime>,
    pub created: Option<DateTime<Utc>>,
    pub details: Option<Details>,
    pub marks: Option<Vec<i32>>,
    pub note: Option<&'a str>,
    pub paid: Option<bool>,
}

#[derive(Default)]
pub struct Entries {
    rows: i64,
    nulls: i64,
    ids: i64,
    tokens: i64,
    amounts: Decimal,
    days: i64,
    clocks: i64,
    moments: i64,
    sizes: i64,
    marks: i64,
    bytes: usize,
    paid: i64,
}

impl Entries {
    pub fn add(&mut self, e: Entry) {
        self.rows += 1;
        self.ids += e.id;
        match e.token {
            None => self.nulls += 1,
            Some(token) => self.tokens += token.as_bytes()[0] as i64 + token.as_bytes()[15] as i64,
        }
        match e.amount {
            None => self.nulls += 1,
            Some(amount) => self.amounts += amount,
        }
        match e.day {
            None => self.nulls += 1,
            Some(day) => self.days += (day - NaiveDate::default()).num_days(),
        }
        match e.at {
            None => self.nulls += 1,
            Some(at) => self.clocks += at.num_seconds_from_midnight() as i64 * 1000 + at.nanosecond() as i64 / 1_000_000,
        }
        match e.created {
            None => self.nulls += 1,
            Some(created) => self.moments += created.timestamp_millis() - START,
        }
        match e.details {
            None => self.nulls += 1,
            Some(details) => self.sizes += details.kind.len() as i64 + details.size + details.ready as i64,
        }
        match e.marks {
            None => self.nulls += 1,
            Some(marks) => self.marks += marks.iter().map(|&mark| mark as i64).sum::<i64>(),
        }
        match e.note {
            None => self.nulls += 1,
            Some(note) => self.bytes += note.len(),
        }
        match e.paid {
            None => self.nulls += 1,
            Some(paid) => self.paid += paid as i64,
        }
    }

    pub fn show(&self) {
        println!(
            "rows {}\nnulls {}\nids {}\ntokens {}\namounts {}\ndays {}\nclocks {}\nmoments {}\nsizes {}\nmarks {}\nbytes {}\npaid {}",
            self.rows, self.nulls, self.ids, self.tokens, whole(self.amounts, 10000), self.days, self.clocks, self.moments, self.sizes, self.marks, self.bytes, self.paid
        );
    }
}

fn whole(amount: Decimal, times: i64) -> i64 {
    (amount * Decimal::from(times)).to_i64().expect("a sum within an i64")
}

#[cfg_attr(feature = "sqlx", derive(sqlx::FromRow))]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub category: Option<String>,
    pub price: Decimal,
    pub stock: i32,
    pub weight: f64,
    pub active: bool,
    pub created: DateTime<Utc>,
}

#[derive(Default)]
pub struct Products {
    rows: i64,
    ids: i64,
    bytes: usize,
    prices: Decimal,
    stock: i64,
    weight: f64,
    active: i64,
    moments: i64,
}

impl Products {
    pub fn add(&mut self, p: &Product) {
        self.rows += 1;
        self.ids += p.id;
        self.bytes += p.name.len() + p.category.as_ref().map_or(0, String::len);
        self.prices += p.price;
        self.stock += p.stock as i64;
        self.weight += p.weight;
        self.active += p.active as i64;
        self.moments += p.created.timestamp_millis() - START;
    }

    pub fn show(&self) {
        println!(
            "rows {}\nids {}\nbytes {}\nprices {}\nstock {}\nweight {}\nactive {}\nmoments {}",
            self.rows, self.ids, self.bytes, whole(self.prices, 100), self.stock, (self.weight * 8.0) as i64, self.active, self.moments
        );
    }
}

/// Every field is read from the row, as the struct of a program is, and not each is added up.
#[allow(dead_code)]
#[cfg_attr(feature = "sqlx", derive(sqlx::FromRow))]
pub struct Broad {
    pub id: i64,
    pub text_a: String,
    pub text_b: String,
    pub text_c: String,
    pub text_d: String,
    pub text_e: String,
    pub text_f: String,
    pub text_g: String,
    pub text_h: String,
    pub text_i: String,
    pub text_j: String,
    pub whole_a: i64,
    pub whole_b: i64,
    pub whole_c: i64,
    pub whole_d: i64,
    pub whole_e: i64,
    pub whole_f: i64,
    pub whole_g: i64,
    pub whole_h: i64,
    pub whole_i: i64,
    pub whole_j: i64,
    pub part_a: f64,
    pub part_b: f64,
    pub part_c: f64,
    pub part_d: f64,
    pub part_e: f64,
    pub part_f: f64,
    pub part_g: f64,
    pub part_h: f64,
    pub part_i: f64,
    pub part_j: f64,
    pub flag_a: bool,
    pub flag_b: bool,
    pub flag_c: bool,
    pub flag_d: bool,
    pub flag_e: bool,
    pub moment_a: DateTime<Utc>,
    pub moment_b: DateTime<Utc>,
    pub moment_c: DateTime<Utc>,
    pub moment_d: DateTime<Utc>,
}

#[derive(Default)]
pub struct Broads {
    rows: i64,
    bytes: usize,
    wholes: i64,
    parts: f64,
    flags: i64,
    moments: i64,
}

impl Broads {
    pub fn add(&mut self, b: &Broad) {
        self.rows += b.id;
        self.bytes += b.text_a.len() + b.text_e.len() + b.text_j.len();
        self.wholes += b.whole_a + b.whole_e + b.whole_j;
        self.parts += b.part_a + b.part_e + b.part_j;
        self.flags += b.flag_a as i64 + b.flag_b as i64 + b.flag_e as i64;
        self.moments += b.moment_a.timestamp() + b.moment_d.timestamp() - 2 * START / 1000;
    }

    pub fn show(&self) {
        println!("rows {}\nbytes {}\nwholes {}\nparts {}\nflags {}\nmoments {}", self.rows, self.bytes, self.wholes, (self.parts * 8.0) as i64, self.flags, self.moments);
    }
}

#[derive(Clone, Copy)]
pub struct Transfer {
    pub account: i32,
    pub teller: i32,
    pub branch: i32,
    pub delta: i32,
}

impl Transfer {
    pub fn drawn(drawn: &mut Drawn, branches: i64) -> Transfer {
        Transfer {
            account: drawn.below(branches * ACCOUNTS) as i32 + 1,
            teller: drawn.below(branches * TELLERS) as i32 + 1,
            branch: drawn.below(branches) as i32 + 1,
            delta: drawn.below(10001) as i32 - 5000,
        }
    }
}

#[derive(Deserialize)]
struct Customer {
    name: String,
    city: String,
    since: i64,
}

#[derive(Deserialize)]
struct Line {
    sku: String,
    title: String,
    quantity: i64,
    price: f64,
    gift: bool,
    note: Option<String>,
}

#[derive(Deserialize)]
pub struct Order {
    number: i64,
    paid: bool,
    customer: Customer,
    lines: Vec<Line>,
}

#[derive(Default)]
pub struct Orders {
    numbers: i64,
    lines: i64,
    bytes: usize,
    quantity: i64,
    prices: f64,
    gifts: i64,
}

impl Orders {
    pub fn add(&mut self, order: &Order) {
        self.numbers += order.number + order.customer.since + order.paid as i64;
        self.bytes += order.customer.name.len() + order.customer.city.len();
        for line in &order.lines {
            self.lines += 1;
            self.bytes += line.sku.len() + line.title.len() + line.note.as_ref().map_or(0, String::len);
            self.quantity += line.quantity;
            self.prices += line.price;
            self.gifts += line.gift as i64;
        }
    }

    pub fn show(&self) {
        println!("numbers {}\nlines {}\nbytes {}\nquantity {}\nprices {}\ngifts {}", self.numbers, self.lines, self.bytes, self.quantity, (self.prices * 8.0) as i64, self.gifts);
    }
}

/// Whether the database ended a transaction for a conflict with another, which a second try may not meet.
pub fn met(code: &str) -> bool {
    code == "40001" || code == "40P01"
}

/// The pause before a try after the one numbered `tried` from 0, those of SG's `transactionAsync`: from up to 10 ms to up to 80 ms, drawn.
pub async fn pause(tried: u32) {
    if tried % 5 < 4 {
        tokio::time::sleep(Duration::from_millis(rand::random_range(0..=10 << (tried % 5)))).await;
    }
}

/// TASKS tasks, each with a connection of its own.
async fn conflicts(address: &str, tasks: i64, times: i64) -> Result<(), Failure> {
    let working: Vec<_> = (1..=tasks).map(|seed| tokio::spawn(library::moves(address.to_string(), seed, times))).collect();
    let mut moved = 0;
    for one in working {
        moved += one.await??;
    }
    println!("done {}\nmoved {moved}", tasks * times);
    Ok(())
}

fn fail() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn number(text: &str, most: i64) -> i64 {
    match text.parse() {
        Ok(value) if (1..=most).contains(&value) => value,
        _ => fail(),
    }
}

async fn run(args: &[&str], copied: bool) -> Result<(), Failure> {
    const MOST: i64 = 1_000_000_000;
    match *args {
        ["server", db] => library::server(db).await,
        ["one", db, times] => library::one(db, number(times, MOST)).await,
        ["limit", db, times] => library::limited(db, number(times, MOST)).await,
        ["statements", db, count, times] => library::statements(db, number(count, 1_000_000), number(times, MOST)).await,
        ["rows", db, times] => library::rows(db, number(times, MOST)).await,
        ["wide", db, times] => library::wide(db, number(times, MOST)).await,
        ["typed", db, times] => library::typed(db, number(times, MOST)).await,
        ["broad", db, times] => library::broad(db, number(times, MOST)).await,
        ["insert", db, rows] => library::insert(db, number(rows, MOST)).await,
        ["insert-each", db, rows] => library::insert_each(db, number(rows, MOST)).await,
        ["batch", db, rows, _] if copied => library::copy_in(db, number(rows, MOST)).await,
        ["batch", db, rows, size] => library::batch(db, number(rows, MOST), number(size, MOST)).await,
        ["mixed", db, batches] => library::mixed(db, number(batches, MOST)).await,
        ["transfer", db, times] => library::transfers(db, number(times, MOST)).await,
        ["conflicts", db, tasks, times] => conflicts(db, number(tasks, 1000), number(times, MOST)).await,
        ["texts", db, times] => library::texts(db, number(times, MOST)).await,
        ["documents", db, times] => library::documents(db, number(times, MOST)).await,
        ["cut", db, times] => library::cut(db, number(times, MOST)).await,
        _ => fail(),
    }
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let copied = words.first() == Some(&"--copy");
    if let Err(e) = run(&words[copied as usize..], copied).await {
        eprintln!("postgres: {e}");
        std::process::exit(1);
    }
}
