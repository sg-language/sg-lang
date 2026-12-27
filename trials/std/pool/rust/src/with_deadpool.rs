//! The pool of `deadpool-postgres` around `tokio-postgres`. Each connection keeps by their text the commands it has prepared; a session stays as
//! its owner left it unless the pool is told to clean it.

use crate::*;
use deadpool_postgres::{Manager, ManagerConfig, Object, PoolError, RecyclingMethod, Runtime, TimeoutType};
use tokio_postgres::{Config, NoTls};

#[derive(Clone)]
pub struct Pool(deadpool_postgres::Pool);

pub struct Taken(Object);

impl Pool {
    /// A pool of `most` connections, each waited for `patience` at most; with `clean` a session is put back before it is given again.
    pub async fn open(address: &str, most: usize, patience: Option<Duration>, clean: bool) -> Result<Pool, Failure> {
        let mut config: Config = address.parse()?;
        if let Ok(password) = std::env::var("PGPASSWORD") {
            config.password(password);
        }
        let recycling_method = if clean { RecyclingMethod::Clean } else { RecyclingMethod::Fast };
        let manager = Manager::from_config(config, NoTls, ManagerConfig { recycling_method });
        Ok(Pool(deadpool_postgres::Pool::builder(manager).max_size(most).wait_timeout(patience).runtime(Runtime::Tokio1).build()?))
    }

    pub fn opened(&self) -> usize {
        self.0.status().size
    }

    pub async fn take(&self) -> Result<Taken, Failure> {
        Ok(Taken(self.0.get().await?))
    }

    /// None where no connection came back in time.
    pub async fn take_in_time(&self) -> Result<Option<Taken>, Failure> {
        match self.0.get().await {
            Ok(conn) => Ok(Some(Taken(conn))),
            Err(PoolError::Timeout(TimeoutType::Wait)) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub async fn number(&self, key: i32) -> Result<(i32, i32), Failure> {
        let conn = self.0.get().await?;
        let row = conn.query_one(&conn.prepare_cached(SELECT_NUMBER).await?, &[&key]).await?;
        Ok((row.get(0), row.get(1)))
    }

    pub async fn value(&self, text: &str, value: i64) -> Result<i64, Failure> {
        self.take().await?.value(text, value).await
    }

    pub async fn moved(&self, first: i32, second: i32, delta: i32) -> Result<u64, Failure> {
        let mut conn = self.0.get().await?;
        let tx = conn.transaction().await?;
        let _: i32 = tx.query_one(&tx.prepare_cached(SELECT_CURRENT).await?, &[&first]).await?.get(0);
        tx.execute(&tx.prepare_cached(TAKE_AWAY).await?, &[&delta, &first]).await?;
        let moved = tx.execute(&tx.prepare_cached(ADD_TO).await?, &[&delta, &second]).await?;
        tx.commit().await?;
        Ok(moved)
    }
}

impl Taken {
    pub async fn value(&mut self, text: &str, value: i64) -> Result<i64, Failure> {
        Ok(self.0.query_one(&self.0.prepare_cached(text).await?, &[&value]).await?.get(0))
    }

    pub async fn found(&mut self, key: i32) -> Result<(i32, String), Failure> {
        let row = self.0.query_one(&self.0.prepare_cached(SELECT_FOUND).await?, &[&key]).await?;
        Ok((row.get(0), row.get(1)))
    }

    pub async fn text(&mut self, key: i64) -> Result<String, Failure> {
        Ok(self.0.query_one(&self.0.prepare_cached(SELECT_TEXT).await?, &[&key]).await?.get(0))
    }

    pub async fn run(&mut self, text: &str) -> Result<(), Failure> {
        Ok(self.0.batch_execute(text).await?)
    }
}
