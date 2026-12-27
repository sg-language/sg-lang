//! The calls of `sqlx`, which reads a row into a struct by its columns and keeps a hundred commands prepared by their text. It has no call that
//! sends several commands together, nor one that asks the server to stop a command.

use crate::*;
use futures_util::TryStreamExt;
use sqlx::types::Json;
use sqlx::{AssertSqlSafe, Connection, PgConnection, Postgres, Row, Transaction};

pub async fn server(address: &str) -> Result<(), Failure> {
    let mut conn = PgConnection::connect(address).await?;
    let version: String = sqlx::query_scalar("select version()").fetch_one(&mut conn).await?;
    println!("{version}");
    Ok(())
}

pub async fn one(address: &str, times: i64) -> Result<(), Failure> {
    let mut conn = PgConnection::connect(address).await?;
    let mut drawn = Drawn::from(1);
    let mut seen = Numbers::default();
    for _ in 0..times {
        let (id, number) = sqlx::query_as(SELECT_NUMBER).bind(drawn.below(10000) as i32 + 1).fetch_one(&mut conn).await?;
        seen.add(id, number);
    }
    seen.show();
    Ok(())
}

pub async fn limited(address: &str, times: i64) -> Result<(), Failure> {
    let mut conn = PgConnection::connect(address).await?;
    let mut drawn = Drawn::from(1);
    let mut seen = Numbers::default();
    for _ in 0..times {
        let asked = sqlx::query_as(SELECT_NUMBER).bind(drawn.below(10000) as i32 + 1).fetch_one(&mut conn);
        let (id, number) = tokio::time::timeout(ENOUGH, asked).await??;
        seen.add(id, number);
    }
    seen.show();
    Ok(())
}

pub async fn statements(address: &str, count: i64, times: i64) -> Result<(), Failure> {
    let mut conn = PgConnection::connect(address).await?;
    let mut drawn = Drawn::from(1);
    let mut seen = Numbers::default();
    for _ in 0..times {
        for n in 1..=count {
            let text = AssertSqlSafe(format!("{SELECT_NUMBER} limit {n}"));
            let (id, number) = sqlx::query_as(text).bind(drawn.below(10000) as i32 + 1).fetch_one(&mut conn).await?;
            seen.add(id, number);
        }
    }
    seen.show();
    Ok(())
}

pub async fn rows(address: &str, times: i64) -> Result<(), Failure> {
    let mut conn = PgConnection::connect(address).await?;
    let mut seen = Events::default();
    for _ in 0..times {
        let mut rows = sqlx::query(SELECT_EVENTS).fetch(&mut conn);
        while let Some(row) = rows.try_next().await? {
            seen.add(row.try_get(0)?, row.try_get(1)?, row.try_get(2)?, row.try_get(3)?, row.try_get(4)?);
        }
    }
    seen.show();
    Ok(())
}

pub async fn wide(address: &str, times: i64) -> Result<(), Failure> {
    let mut conn = PgConnection::connect(address).await?;
    let mut seen = Entries::default();
    for _ in 0..times {
        let mut rows = sqlx::query(SELECT_ENTRIES).fetch(&mut conn);
        while let Some(row) = rows.try_next().await? {
            seen.add(Entry {
                id: row.try_get(0)?,
                token: row.try_get(1)?,
                amount: row.try_get(2)?,
                day: row.try_get(3)?,
                at: row.try_get(4)?,
                created: row.try_get(5)?,
                details: row.try_get::<Option<Json<Details>>, _>(6)?.map(|held| held.0),
                marks: row.try_get(7)?,
                note: row.try_get(8)?,
                paid: row.try_get(9)?,
            });
        }
    }
    seen.show();
    Ok(())
}

pub async fn typed(address: &str, times: i64) -> Result<(), Failure> {
    let mut conn = PgConnection::connect(address).await?;
    let mut seen = Products::default();
    for _ in 0..times {
        let products: Vec<Product> = sqlx::query_as(SELECT_PRODUCTS).fetch_all(&mut conn).await?;
        products.iter().for_each(|product| seen.add(product));
    }
    seen.show();
    Ok(())
}

pub async fn broad(address: &str, times: i64) -> Result<(), Failure> {
    let mut conn = PgConnection::connect(address).await?;
    let mut seen = Broads::default();
    for _ in 0..times {
        let found: Broad = sqlx::query_as(SELECT_BROAD).bind(1i64).fetch_one(&mut conn).await?;
        seen.add(&found);
    }
    seen.show();
    Ok(())
}

pub async fn insert(address: &str, count: i64) -> Result<(), Failure> {
    let mut conn = PgConnection::connect(address).await?;
    let mut tx = conn.begin().await?;
    let mut rows = 0;
    for id in 1..=count {
        let e = Event::of(id);
        let put = sqlx::query(INSERT_EVENT).bind(e.id).bind(e.customer).bind(e.amount).bind(e.note).bind(e.created);
        rows += put.execute(&mut *tx).await?.rows_affected();
    }
    tx.commit().await?;
    println!("rows {rows}");
    Ok(())
}

pub async fn insert_each(address: &str, count: i64) -> Result<(), Failure> {
    let mut conn = PgConnection::connect(address).await?;
    let mut ids = 0;
    for id in 1..=count {
        let e = Event::of(id);
        ids += sqlx::query_scalar::<_, i64>(INSERT_ORDER).bind(e.customer).bind(e.amount).bind(e.note).bind(e.created).fetch_one(&mut conn).await?;
    }
    println!("ids {ids}");
    Ok(())
}

pub async fn batch(_: &str, _: i64, _: i64) -> Result<(), Failure> {
    Err("sqlx has no call for this".into())
}

pub async fn copy_in(_: &str, _: i64) -> Result<(), Failure> {
    Err("this is done with the other library".into())
}

pub async fn mixed(_: &str, _: i64) -> Result<(), Failure> {
    Err("sqlx has no call for this".into())
}

pub async fn cut(_: &str, _: i64) -> Result<(), Failure> {
    Err("sqlx has no call for this".into())
}

/// The five commands of `pgbench`, each waiting for the answer of the one before; gives the balance the account has then.
async fn carry(mut tx: Transaction<'_, Postgres>, t: Transfer) -> Result<i64, sqlx::Error> {
    sqlx::query(UPDATE_ACCOUNT).bind(t.delta).bind(t.account).execute(&mut *tx).await?;
    let balance: i32 = sqlx::query_scalar(SELECT_ACCOUNT).bind(t.account).fetch_one(&mut *tx).await?;
    sqlx::query(UPDATE_TELLER).bind(t.delta).bind(t.teller).execute(&mut *tx).await?;
    sqlx::query(UPDATE_BRANCH).bind(t.delta).bind(t.branch).execute(&mut *tx).await?;
    sqlx::query(INSERT_HISTORY).bind(t.teller).bind(t.branch).bind(t.account).bind(t.delta).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(balance as i64)
}

pub async fn transfers(address: &str, times: i64) -> Result<(), Failure> {
    let mut conn = PgConnection::connect(address).await?;
    let branches = sqlx::query_scalar(COUNT_BRANCHES).fetch_one(&mut conn).await?;
    let mut drawn = Drawn::from(1);
    let mut balances = 0;
    for _ in 0..times {
        let transfer = Transfer::drawn(&mut drawn, branches);
        balances += carry(conn.begin().await?, transfer).await?;
    }
    println!("done {times}\nbalances {balances}");
    Ok(())
}

pub async fn moves(address: String, seed: i64, times: i64) -> Result<i64, Failure> {
    let mut conn = PgConnection::connect(&address).await?;
    sqlx::query("set synchronous_commit = on").execute(&mut conn).await?;
    let branches = sqlx::query_scalar(COUNT_BRANCHES).fetch_one(&mut conn).await?;
    let mut drawn = Drawn::from(seed);
    let mut moved = 0;
    for _ in 0..times {
        let transfer = Transfer::drawn(&mut drawn, branches);
        for tried in 0.. {
            match carry(conn.begin_with("begin isolation level serializable").await?, transfer).await {
                Ok(_) => break,
                Err(sqlx::Error::Database(e)) if e.code().is_some_and(|code| met(&code)) => pause(tried).await,
                Err(e) => return Err(e.into()),
            }
        }
        moved += transfer.delta as i64;
    }
    Ok(moved)
}

pub async fn texts(address: &str, times: i64) -> Result<(), Failure> {
    let mut conn = PgConnection::connect(address).await?;
    let count: i64 = sqlx::query_scalar("select count(*) from texts").fetch_one(&mut conn).await?;
    let (mut bytes, mut sum) = (0, 0);
    for n in 0..times {
        let body: String = sqlx::query_scalar(SELECT_TEXT).bind(n % count + 1).fetch_one(&mut conn).await?;
        bytes += body.len();
        sum += body.as_bytes()[0] as i64 + body.as_bytes()[body.len() - 1] as i64;
    }
    println!("bytes {bytes}\nsum {sum}");
    Ok(())
}

pub async fn documents(address: &str, times: i64) -> Result<(), Failure> {
    let mut conn = PgConnection::connect(address).await?;
    let count: i64 = sqlx::query_scalar("select count(*) from documents").fetch_one(&mut conn).await?;
    let mut seen = Orders::default();
    for n in 0..times {
        let Json(order) = sqlx::query_scalar::<_, Json<Order>>(SELECT_DOCUMENT).bind(n % count + 1).fetch_one(&mut conn).await?;
        seen.add(&order);
    }
    seen.show();
    Ok(())
}
