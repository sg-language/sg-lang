//! The pool of `sqlx`. It asks a connection whether it is there before it gives it and when it comes back, a trip each.

use crate::*;
use sqlx::Postgres;
use sqlx::pool::PoolOptions;

#[derive(Clone)]
pub struct Pool(sqlx::Pool<Postgres>);

impl Pool {
    pub async fn open(address: &str, most: usize) -> Result<Pool, Failure> {
        Ok(Pool(PoolOptions::new().max_connections(most as u32).connect(address).await?))
    }

    pub async fn balance(&self, id: i64) -> Result<Option<i64>, Failure> {
        Ok(sqlx::query_scalar(SELECT_BALANCE).bind(id).fetch_optional(&self.0).await?)
    }

    pub async fn total(&self, ms: i64) -> Result<i64, Failure> {
        Ok(sqlx::query_scalar(SELECT_TOTAL).bind(ms).fetch_one(&self.0).await?)
    }

    pub async fn transfer(&self, asked: &Transfer) -> Result<(), Failure> {
        let mut tx = self.0.begin().await?;
        sqlx::query(TAKE_AWAY).bind(asked.amount).bind(asked.from).execute(&mut *tx).await?;
        if asked.panic.is_some() {
            panic!("asked to, in the middle of a transfer");
        }
        sqlx::query(ADD_TO).bind(asked.amount).bind(asked.to).bind(asked.ms).execute(&mut *tx).await?;
        sqlx::query(WRITE_DOWN).bind(asked.key).bind(asked.from).bind(asked.to).bind(asked.amount).execute(&mut *tx).await?;
        Ok(tx.commit().await?)
    }
}
