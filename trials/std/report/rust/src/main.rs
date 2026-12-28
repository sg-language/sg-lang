//! `report` in Rust: `tokio-postgres`, `rust_decimal`, `chrono`, `csv` and `flate2`. What it does is told in `../../sg/main.sg`
//! (choice 4510).
//!
//!     report DB FROM TO FILE

use chrono::{DateTime, Utc};
use flate2::{Compression, write::GzEncoder};
use futures_util::TryStreamExt;
use rust_decimal::{Decimal, RoundingStrategy::MidpointAwayFromZero};
use std::collections::HashMap;
use std::fs::File;
use std::pin::pin;
use tokio_postgres::{Client, Config, NoTls};

#[cfg(feature = "fast")]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

type Failure = Box<dyn std::error::Error + Send + Sync>;

const USAGE: &str = "usage: report DB FROM TO FILE";

struct Customer {
    id: i32,
    name: String,
    country: String,
    sales: u64,
    net: Decimal,
    tax: Decimal,
    last: DateTime<Utc>,
}

async fn read_customers(client: &Client) -> Result<HashMap<i32, Customer>, Failure> {
    let mut customers = HashMap::new();
    let mut rows = pin!(client.query_raw("select id, name, country from customers", &[] as &[i32]).await?);
    while let Some(row) = rows.try_next().await? {
        let id = row.get(0);
        let customer = Customer {
            id,
            name: row.get(1),
            country: row.get(2),
            sales: 0,
            net: Decimal::ZERO,
            tax: Decimal::ZERO,
            last: DateTime::UNIX_EPOCH,
        };
        customers.insert(id, customer);
    }
    Ok(customers)
}

async fn add_sales(client: &Client, customers: &mut HashMap<i32, Customer>, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<u64, Failure> {
    let select = "select customer, quantity, price, rate, sold_at from sales where sold_at >= $1 and sold_at < $2";
    let mut rows = pin!(client.query_raw(select, &[from, to]).await?);
    let mut count = 0;
    while let Some(row) = rows.try_next().await? {
        count += 1;
        let id: i32 = row.get(0);
        let customer = customers.get_mut(&id).ok_or_else(|| format!("a sale is of the customer {id}, whom nobody knows"))?;
        let net = row.get::<_, Decimal>(2) * Decimal::from(row.get::<_, i32>(1));
        customer.sales += 1;
        customer.net += net;
        customer.tax += (net * row.get::<_, Decimal>(3) / Decimal::ONE_HUNDRED).round_dp_with_strategy(2, MidpointAwayFromZero);
        customer.last = customer.last.max(row.get(4));
    }
    Ok(count)
}

fn write(path: &str, served: &[Customer]) -> Result<(Decimal, Decimal), Failure> {
    // The writer of CSV has a buffer before it.
    let mut lines = csv::Writer::from_writer(GzEncoder::new(File::create(path)?, Compression::new(6)));
    let (mut net, mut tax) = (Decimal::ZERO, Decimal::ZERO);
    lines.write_record(["customer", "name", "country", "sales", "net", "tax", "gross", "last"])?;
    for customer in served {
        net += customer.net;
        tax += customer.tax;
        lines.write_record([
            &customer.id.to_string(),
            &customer.name,
            &customer.country,
            &customer.sales.to_string(),
            &format!("{:.2}", customer.net),
            &format!("{:.2}", customer.tax),
            &format!("{:.2}", customer.net + customer.tax),
            &customer.last.date_naive().to_string(),
        ])?;
    }
    lines.into_inner().map_err(|e| e.into_error())?.finish()?;
    Ok((net, tax))
}

async fn open(address: &str) -> Result<Client, Failure> {
    let mut config: Config = address.parse()?;
    if let Ok(password) = std::env::var("PGPASSWORD") {
        config.password(password);
    }
    let (client, connection) = config.connect(NoTls).await?;
    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("report: the connection ended: {e}");
        }
    });
    Ok(client)
}

async fn run(address: &str, from: DateTime<Utc>, to: DateTime<Utc>, path: &str) -> Result<(), Failure> {
    let client = open(address).await?;
    let mut customers = read_customers(&client).await?;
    let count = add_sales(&client, &mut customers, from, to).await?;
    let mut served: Vec<Customer> = customers.into_values().filter(|customer| customer.sales > 0).collect();
    served.sort_unstable_by_key(|customer| customer.id);
    let (net, tax) = write(path, &served)?;
    println!("sales {count}\ncustomers {}\nnet {net:.2}\ntax {tax:.2}\ngross {:.2}", served.len(), net + tax);
    Ok(())
}

fn moment(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text).unwrap_or_else(|_| fail()).to_utc()
}

fn fail() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [address, from, to, path] = &args[..] else { fail() };
    if let Err(e) = run(address, moment(from), moment(to), path).await {
        eprintln!("report: {e}");
        std::process::exit(1);
    }
}
