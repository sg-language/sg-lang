//! The pool of `deadpool-postgres` around `tokio-postgres`. Each connection keeps by their text the commands it has prepared.

use crate::*;
use deadpool_postgres::{Manager, Runtime};
use tokio_postgres::{Config, NoTls};

#[derive(Clone)]
pub struct Pool(deadpool_postgres::Pool);

impl Pool {
    pub async fn open(address: &str, most: usize) -> Result<Pool, Failure> {
        let mut config: Config = address.parse()?;
        if let Ok(password) = std::env::var("PGPASSWORD") {
            config.password(password);
        }
        let pool = deadpool_postgres::Pool::builder(Manager::new(config, NoTls)).max_size(most).runtime(Runtime::Tokio1).build()?;
        drop(pool.get().await?);
        Ok(Pool(pool))
    }

    pub async fn balance(&self, id: i64) -> Result<Option<i64>, Failure> {
        let conn = self.0.get().await?;
        Ok(conn.query_opt(&conn.prepare_cached(SELECT_BALANCE).await?, &[&id]).await?.map(|row| row.get(0)))
    }

    pub async fn total(&self, ms: i64) -> Result<i64, Failure> {
        let conn = self.0.get().await?;
        Ok(conn.query_one(&conn.prepare_cached(SELECT_TOTAL).await?, &[&ms]).await?.get(0))
    }

    pub async fn transfer(&self, asked: &Transfer) -> Result<(), Failure> {
        let mut conn = self.0.get().await?;
        let tx = conn.transaction().await?;
        tx.execute(&tx.prepare_cached(TAKE_AWAY).await?, &[&asked.amount, &asked.from]).await?;
        if asked.panic.is_some() {
            panic!("asked to, in the middle of a transfer");
        }
        tx.execute(&tx.prepare_cached(ADD_TO).await?, &[&asked.amount, &asked.to, &asked.ms]).await?;
        tx.execute(&tx.prepare_cached(WRITE_DOWN).await?, &[&asked.key, &asked.from, &asked.to, &asked.amount]).await?;
        Ok(tx.commit().await?)
    }
}
