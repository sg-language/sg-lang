//! The database: what a request asks of it has 5 seconds, the wait for a connection with it.

use crate::answers::Failure;
use deadpool_postgres::{Client, GenericClient, Manager, Object, Pool, Runtime};
use futures_util::stream::Fuse;
use futures_util::{StreamExt, TryStreamExt};
use std::pin::Pin;
use std::time::Duration;
use tokio::time::timeout;
use tokio_postgres::types::ToSql;
use tokio_postgres::{Config, NoTls, Row, RowStream};

const LIMIT: Duration = Duration::from_secs(5);

pub type Values<'a> = &'a [&'a (dyn ToSql + Sync)];

pub struct Database(Pool);

impl Database {
    pub fn open(address: &str, most: usize) -> Result<Database, Box<dyn std::error::Error>> {
        let mut config: Config = address.parse()?;
        if let Ok(password) = std::env::var("PGPASSWORD") {
            config.password(password);
        }
        Ok(Database(Pool::builder(Manager::new(config, NoTls)).max_size(most).runtime(Runtime::Tokio1).build()?))
    }

    /// Gives `work` a connection, and what it needs of time.
    pub async fn within<T>(&self, work: impl AsyncFnOnce(&mut Client) -> Result<T, Failure>) -> Result<T, Failure> {
        self.in_time(LIMIT, work).await
    }

    pub async fn in_time<T>(&self, limit: Duration, work: impl AsyncFnOnce(&mut Client) -> Result<T, Failure>) -> Result<T, Failure> {
        timeout(limit, async {
            let mut taken = Taken(Some(self.0.get().await?));
            let made = work(taken.client()).await;
            taken.give_back();
            made
        })
        .await?
    }

    /// The first row of a command.
    pub async fn first<T: From<Row>>(&self, command: &str, values: Values<'_>) -> Result<Option<T>, Failure> {
        self.within(async |db| first(db, command, values).await).await
    }

    /// The rows of a command.
    pub async fn all<T: From<Row>>(&self, command: &str, values: Values<'_>) -> Result<Vec<T>, Failure> {
        self.within(async |db| all(db, command, values).await).await
    }

    /// Runs a command, and gives how many rows it changed.
    pub async fn run(&self, command: &str, values: Values<'_>) -> Result<u64, Failure> {
        self.within(async |db| run(db, command, values).await).await
    }

    /// The rows of a command as they are read. The first is waited for here, so that a database that does not give it is an error before the answer
    /// begins; the others take as long as whoever reads them.
    pub async fn rows(&self, command: &str, values: Values<'_>) -> Result<Rows, Failure> {
        timeout(LIMIT, async {
            let mut taken = Taken(Some(self.0.get().await?));
            let client = taken.client();
            let mut more = Box::pin(client.query_raw(&client.prepare_cached(command).await?, values.iter().copied()).await?.fuse());
            let first = more.try_next().await?;
            Ok(Rows { first, more, taken })
        })
        .await?
    }
}

pub async fn first<T: From<Row>>(db: &impl GenericClient, command: &str, values: Values<'_>) -> Result<Option<T>, Failure> {
    Ok(db.query_opt(&db.prepare_cached(command).await?, values).await?.map(T::from))
}

pub async fn all<T: From<Row>>(db: &impl GenericClient, command: &str, values: Values<'_>) -> Result<Vec<T>, Failure> {
    Ok(db.query(&db.prepare_cached(command).await?, values).await?.into_iter().map(T::from).collect())
}

pub async fn run(db: &impl GenericClient, command: &str, values: Values<'_>) -> Result<u64, Failure> {
    Ok(db.execute(&db.prepare_cached(command).await?, values).await?)
}

/// Runs two commands, the second sent before the first is answered.
pub async fn both(db: &impl GenericClient, first: (&str, Values<'_>), second: (&str, Values<'_>)) -> Result<(), Failure> {
    let (one, other) = (db.prepare_cached(first.0).await?, db.prepare_cached(second.0).await?);
    tokio::try_join!(biased; db.execute(&one, first.1), db.execute(&other, second.1))?;
    Ok(())
}

/// A connection of the pool, until it is given back. One whose work was given up halfway, at its limit or with its client, would let the next request
/// wait for an answer nobody wants: it is closed, and PostgreSQL told to stop.
struct Taken(Option<Client>);

impl Taken {
    fn client(&mut self) -> &mut Client {
        self.0.as_mut().expect("it is given back once, at the end")
    }

    fn give_back(&mut self) {
        self.0 = None;
    }
}

impl Drop for Taken {
    fn drop(&mut self) {
        if let Some(client) = self.0.take() {
            let running = client.cancel_token();
            drop(Object::take(client));
            tokio::spawn(timeout(LIMIT, async move { running.cancel_query(NoTls).await }));
        }
    }
}

/// The rows of `Database::rows`.
pub struct Rows {
    first: Option<Row>,
    more: Pin<Box<Fuse<RowStream>>>,
    taken: Taken,
}

impl Rows {
    pub async fn next(&mut self) -> Result<Option<Row>, Failure> {
        let row = match self.first.take() {
            Some(first) => Some(first),
            None => self.more.try_next().await?,
        };
        if row.is_none() {
            self.taken.give_back();
        }
        Ok(row)
    }
}
