//! The pool of `sqlx`. It asks a connection whether it is there before it gives it and when it comes back, a trip each, and waits 30 s for one
//! unless it is told otherwise.

use crate::*;
use sqlx::pool::{PoolConnection, PoolOptions};
use sqlx::{Error, Postgres};

/// What `deadpool-postgres` sends to put a session back, which `sqlx` leaves to the program.
const AS_NEW: &str = "close all; set session authorization default; reset all; unlisten *; select pg_advisory_unlock_all(); discard temp; discard sequences";

#[derive(Clone)]
pub struct Pool(sqlx::Pool<Postgres>);

pub struct Taken(PoolConnection<Postgres>);

impl Pool {
    /// A pool of `most` connections, each waited for `patience` at most; with `clean` a session is put back before it is given again, which says
    /// too that the connection is there.
    pub async fn open(address: &str, most: usize, patience: Option<Duration>, clean: bool) -> Result<Pool, Failure> {
        let mut options = PoolOptions::new().max_connections(most as u32);
        if let Some(patience) = patience {
            options = options.acquire_timeout(patience);
        }
        if clean {
            options = options.test_before_acquire(false).before_acquire(|conn, _| {
                Box::pin(async move {
                    sqlx::raw_sql(AS_NEW).execute(conn).await?;
                    Ok(true)
                })
            });
        }
        Ok(Pool(options.connect(address).await?))
    }

    pub fn opened(&self) -> usize {
        self.0.size() as usize
    }

    pub async fn take(&self) -> Result<Taken, Failure> {
        Ok(Taken(self.0.acquire().await?))
    }

    /// None where no connection came back in time.
    pub async fn take_in_time(&self) -> Result<Option<Taken>, Failure> {
        match self.0.acquire().await {
            Ok(conn) => Ok(Some(Taken(conn))),
            Err(Error::PoolTimedOut) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub async fn number(&self, key: i32) -> Result<(i32, i32), Failure> {
        Ok(sqlx::query_as(SELECT_NUMBER).bind(key).fetch_one(&self.0).await?)
    }

    pub async fn value(&self, text: &'static str, value: i64) -> Result<i64, Failure> {
        Ok(sqlx::query_scalar(text).bind(value).fetch_one(&self.0).await?)
    }

    pub async fn moved(&self, first: i32, second: i32, delta: i32) -> Result<u64, Failure> {
        let mut tx = self.0.begin().await?;
        let _: i32 = sqlx::query_scalar(SELECT_CURRENT).bind(first).fetch_one(&mut *tx).await?;
        sqlx::query(TAKE_AWAY).bind(delta).bind(first).execute(&mut *tx).await?;
        let moved = sqlx::query(ADD_TO).bind(delta).bind(second).execute(&mut *tx).await?.rows_affected();
        tx.commit().await?;
        Ok(moved)
    }
}

impl Taken {
    pub async fn value(&mut self, text: &'static str, value: i64) -> Result<i64, Failure> {
        Ok(sqlx::query_scalar(text).bind(value).fetch_one(&mut *self.0).await?)
    }

    pub async fn found(&mut self, key: i32) -> Result<(i32, String), Failure> {
        Ok(sqlx::query_as(SELECT_FOUND).bind(key).fetch_one(&mut *self.0).await?)
    }

    pub async fn text(&mut self, key: i64) -> Result<String, Failure> {
        Ok(sqlx::query_scalar(SELECT_TEXT).bind(key).fetch_one(&mut *self.0).await?)
    }

    pub async fn run(&mut self, text: &'static str) -> Result<(), Failure> {
        sqlx::raw_sql(text).execute(&mut *self.0).await?;
        Ok(())
    }
}
