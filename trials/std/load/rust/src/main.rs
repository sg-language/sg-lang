//! `load` in Rust: `csv`, `tokio-postgres`, `rust_decimal`, `chrono` and `uuid`. What it does is told in `../../sg/main.sg` (choice 4510).
//!
//!     load DB FILE

use chrono::{DateTime, FixedOffset};
use futures_util::future::{self, Either};
use rust_decimal::Decimal;
use tokio_postgres::{Client, Config, NoTls, Statement};
use uuid::Uuid;

#[cfg(feature = "fast")]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

type Failure = Box<dyn std::error::Error + Send + Sync>;

const USAGE: &str = "usage: load DB FILE";
const FIELDS: usize = 11;
const TRIP: usize = 1000;
const INSERT_ORDER: &str = "insert into orders (id, ordered_at, customer, email, address, sku, quantity, price, amount, currency, note)
    values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) on conflict (id) do nothing";
const INSERT_REFUSED: &str = "insert into refused (number, id, reason) values ($1, $2, $3)";
const CURRENCIES: [&str; 4] = ["EUR", "GBP", "TRY", "USD"];

/// What a row is refused for, in the order they are looked at.
#[derive(Clone, Copy)]
enum Reason {
    Fields,
    Id,
    Moment,
    Email,
    Quantity,
    Price,
    Amount,
    Currency,
    Repeated,
}

const REASONS: [&str; 9] = ["fields", "id", "moment", "email", "quantity", "price", "amount", "currency", "repeated"];

struct Order {
    number: i64,
    id: Uuid,
    ordered_at: DateTime<FixedOffset>,
    customer: String,
    email: String,
    address: String,
    sku: String,
    quantity: i32,
    price: Decimal,
    amount: Decimal,
    currency: usize,
    note: Option<String>,
}

fn is_email(text: &str) -> bool {
    text.split_once('@').is_some_and(|(name, host)| !name.is_empty() && !host.is_empty())
}

/// Reads the order of a row.
fn order_of(number: i64, row: &csv::StringRecord) -> Result<Order, Reason> {
    if row.len() != FIELDS {
        return Err(Reason::Fields);
    }
    let id = Uuid::try_parse(&row[0]).map_err(|_| Reason::Id)?;
    let ordered_at = DateTime::parse_from_rfc3339(&row[1]).map_err(|_| Reason::Moment)?;
    if !is_email(&row[3]) {
        return Err(Reason::Email);
    }
    let quantity: i32 = row[6].parse().map_err(|_| Reason::Quantity)?;
    if quantity < 1 {
        return Err(Reason::Quantity);
    }
    let price: Decimal = row[7].parse().map_err(|_| Reason::Price)?;
    let amount: Decimal = row[8].parse().map_err(|_| Reason::Amount)?;
    if amount != price * Decimal::from(quantity) {
        return Err(Reason::Amount);
    }
    let currency = CURRENCIES.iter().position(|one| *one == &row[9]).ok_or(Reason::Currency)?;
    Ok(Order {
        number,
        id,
        ordered_at,
        customer: row[2].to_owned(),
        email: row[3].to_owned(),
        address: row[4].to_owned(),
        sku: row[5].to_owned(),
        quantity,
        price,
        amount,
        currency,
        note: Some(&row[10]).filter(|text| !text.is_empty()).map(str::to_owned),
    })
}

struct Refused {
    number: i64,
    id: String,
    reason: Reason,
}

struct Load {
    client: Client,
    insert_order: Statement,
    insert_refused: Statement,
    /// What the next trip holds: the orders, and the rows that are refused in between.
    trip: Vec<Result<Order, Refused>>,
    taken: u64,
    refused: [u64; REASONS.len()],
    amounts: [Decimal; CURRENCIES.len()],
}

impl Load {
    fn refuse(&mut self, number: i64, id: String, reason: Reason) {
        self.refused[reason as usize] += 1;
        self.trip.push(Err(Refused { number, id, reason }));
    }

    /// Sends what is there in one trip. An order that changed no row has the id of one that is there: it is refused, with the next trip.
    async fn send(&mut self) -> Result<(), Failure> {
        let trip = std::mem::replace(&mut self.trip, Vec::with_capacity(TRIP));
        let (client, insert_order, insert_refused) = (&self.client, &self.insert_order, &self.insert_refused);
        let commands = future::try_join_all(trip.iter().map(|one| match one {
            Ok(o) => Either::Left(async move {
                let values: [&(dyn tokio_postgres::types::ToSql + Sync); FIELDS] = [
                    &o.id, &o.ordered_at, &o.customer, &o.email, &o.address, &o.sku, &o.quantity, &o.price, &o.amount, &CURRENCIES[o.currency], &o.note,
                ];
                client.execute(insert_order, &values).await
            }),
            Err(r) => Either::Right(async move { client.execute(insert_refused, &[&r.number, &r.id, &REASONS[r.reason as usize]]).await }),
        }));
        // The transaction begins and ends in the trip of its commands.
        let (_, changed, _) = tokio::try_join!(biased; client.batch_execute("begin"), commands, client.batch_execute("commit"))?;
        for (one, changed) in trip.into_iter().zip(changed) {
            let Ok(o) = one else { continue };
            if changed == 1 {
                self.taken += 1;
                self.amounts[o.currency] += o.amount;
            } else {
                self.refuse(o.number, o.id.to_string(), Reason::Repeated);
            }
        }
        Ok(())
    }
}

async fn open(address: &str) -> Result<Client, Failure> {
    let mut config: Config = address.parse()?;
    if let Ok(password) = std::env::var("PGPASSWORD") {
        config.password(password);
    }
    let (client, connection) = config.connect(NoTls).await?;
    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("load: the connection ended: {e}");
        }
    });
    Ok(client)
}

async fn run(address: &str, path: &str) -> Result<(), Failure> {
    // A row that lacks fields is refused, and is no error of the file.
    let mut reader = csv::ReaderBuilder::new().flexible(true).from_path(path)?;
    let client = open(address).await?;
    client.batch_execute("delete from refused").await?;
    let mut load = Load {
        insert_order: client.prepare(INSERT_ORDER).await?,
        insert_refused: client.prepare(INSERT_REFUSED).await?,
        client,
        trip: Vec::with_capacity(TRIP),
        taken: 0,
        refused: Default::default(),
        amounts: Default::default(),
    };
    let mut rows = 0;
    let mut row = csv::StringRecord::new();
    while reader.read_record(&mut row)? {
        rows += 1;
        match order_of(rows, &row) {
            Ok(order) => load.trip.push(Ok(order)),
            Err(reason) => load.refuse(rows, row[0].to_owned(), reason),
        }
        if load.trip.len() >= TRIP {
            load.send().await?;
        }
    }
    // The last trip may leave orders that were there already, whose refusal is a trip of its own.
    while !load.trip.is_empty() {
        load.send().await?;
    }
    println!("rows {rows}\ntaken {}", load.taken);
    for (reason, count) in REASONS.iter().zip(load.refused) {
        println!("refused {reason} {count}");
    }
    for (currency, amount) in CURRENCIES.iter().zip(load.amounts) {
        println!("amount {currency} {amount:.2}");
    }
    Ok(())
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [address, path] = &args[..] else {
        eprintln!("{USAGE}");
        std::process::exit(2);
    };
    if let Err(e) = run(address, path).await {
        eprintln!("load: {e}");
        std::process::exit(1);
    }
}
