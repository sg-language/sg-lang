//! The calls of `tokio-postgres`. It sends every command on its way at once, so commands that are not waited for one by one share a trip, and
//! it keeps none prepared: what runs often is prepared once and held, and `deadpool-postgres`, which most servers have around it, keeps by its
//! text what is not known beforehand.

use crate::*;
use deadpool_postgres::ClientWrapper;
use futures_util::{TryStreamExt, future};
use std::pin::pin;
use tokio_postgres::binary_copy::BinaryCopyInWriter;
use tokio_postgres::types::{Json, ToSql, Type};
use tokio_postgres::{Client, Config, Error, IsolationLevel, NoTls, Statement, Transaction};

async fn open(address: &str) -> Result<ClientWrapper, Failure> {
    let mut config: Config = address.parse()?;
    if let Ok(password) = std::env::var("PGPASSWORD") {
        config.password(password);
    }
    let (client, connection) = config.connect(NoTls).await?;
    let task = tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("postgres: the connection ended: {e}");
        }
    });
    Ok(ClientWrapper::new(client, task))
}

pub async fn server(address: &str) -> Result<(), Failure> {
    let client = open(address).await?;
    println!("{}", client.query_one("select version()", &[]).await?.get::<_, &str>(0));
    Ok(())
}

pub async fn one(address: &str, times: i64) -> Result<(), Failure> {
    let client = open(address).await?;
    let select = client.prepare(SELECT_NUMBER).await?;
    let mut drawn = Drawn::from(1);
    let mut seen = Numbers::default();
    for _ in 0..times {
        let row = client.query_one(&select, &[&(drawn.below(10000) as i32 + 1)]).await?;
        seen.add(row.get(0), row.get(1));
    }
    seen.show();
    Ok(())
}

pub async fn limited(address: &str, times: i64) -> Result<(), Failure> {
    let client = open(address).await?;
    let select = client.prepare(SELECT_NUMBER).await?;
    let mut drawn = Drawn::from(1);
    let mut seen = Numbers::default();
    for _ in 0..times {
        let row = tokio::time::timeout(ENOUGH, client.query_one(&select, &[&(drawn.below(10000) as i32 + 1)])).await??;
        seen.add(row.get(0), row.get(1));
    }
    seen.show();
    Ok(())
}

pub async fn statements(address: &str, count: i64, times: i64) -> Result<(), Failure> {
    let client = open(address).await?;
    let mut drawn = Drawn::from(1);
    let mut seen = Numbers::default();
    for _ in 0..times {
        for n in 1..=count {
            let select = client.prepare_cached(&format!("{SELECT_NUMBER} limit {n}")).await?;
            let row = client.query_one(&select, &[&(drawn.below(10000) as i32 + 1)]).await?;
            seen.add(row.get(0), row.get(1));
        }
    }
    seen.show();
    Ok(())
}

pub async fn rows(address: &str, times: i64) -> Result<(), Failure> {
    let client = open(address).await?;
    let select = client.prepare(SELECT_EVENTS).await?;
    let mut seen = Events::default();
    for _ in 0..times {
        let mut rows = pin!(client.query_raw(&select, &[] as &[i32]).await?);
        while let Some(row) = rows.try_next().await? {
            seen.add(row.get(0), row.get(1), row.get(2), row.get(3), row.get(4));
        }
    }
    seen.show();
    Ok(())
}

pub async fn wide(address: &str, times: i64) -> Result<(), Failure> {
    let client = open(address).await?;
    let select = client.prepare(SELECT_ENTRIES).await?;
    let mut seen = Entries::default();
    for _ in 0..times {
        let mut rows = pin!(client.query_raw(&select, &[] as &[i32]).await?);
        while let Some(row) = rows.try_next().await? {
            seen.add(Entry {
                id: row.get(0),
                token: row.get(1),
                amount: row.get(2),
                day: row.get(3),
                at: row.get(4),
                created: row.get(5),
                details: row.get::<_, Option<Json<Details>>>(6).map(|held| held.0),
                marks: row.get(7),
                note: row.get(8),
                paid: row.get(9),
            });
        }
    }
    seen.show();
    Ok(())
}

pub async fn typed(address: &str, times: i64) -> Result<(), Failure> {
    let client = open(address).await?;
    let select = client.prepare(SELECT_PRODUCTS).await?;
    let mut seen = Products::default();
    for _ in 0..times {
        let rows = client.query(&select, &[]).await?;
        let products: Vec<Product> = rows
            .iter()
            .map(|row| Product {
                id: row.get(0),
                name: row.get(1),
                category: row.get(2),
                price: row.get(3),
                stock: row.get(4),
                weight: row.get(5),
                active: row.get(6),
                created: row.get(7),
            })
            .collect();
        products.iter().for_each(|product| seen.add(product));
    }
    seen.show();
    Ok(())
}

pub async fn broad(address: &str, times: i64) -> Result<(), Failure> {
    let client = open(address).await?;
    let select = client.prepare(SELECT_BROAD).await?;
    let mut seen = Broads::default();
    for _ in 0..times {
        let row = client.query_one(&select, &[&1i64]).await?;
        seen.add(&Broad {
            id: row.get(0),
            text_a: row.get(1),
            text_b: row.get(2),
            text_c: row.get(3),
            text_d: row.get(4),
            text_e: row.get(5),
            text_f: row.get(6),
            text_g: row.get(7),
            text_h: row.get(8),
            text_i: row.get(9),
            text_j: row.get(10),
            whole_a: row.get(11),
            whole_b: row.get(12),
            whole_c: row.get(13),
            whole_d: row.get(14),
            whole_e: row.get(15),
            whole_f: row.get(16),
            whole_g: row.get(17),
            whole_h: row.get(18),
            whole_i: row.get(19),
            whole_j: row.get(20),
            part_a: row.get(21),
            part_b: row.get(22),
            part_c: row.get(23),
            part_d: row.get(24),
            part_e: row.get(25),
            part_f: row.get(26),
            part_g: row.get(27),
            part_h: row.get(28),
            part_i: row.get(29),
            part_j: row.get(30),
            flag_a: row.get(31),
            flag_b: row.get(32),
            flag_c: row.get(33),
            flag_d: row.get(34),
            flag_e: row.get(35),
            moment_a: row.get(36),
            moment_b: row.get(37),
            moment_c: row.get(38),
            moment_d: row.get(39),
        });
    }
    seen.show();
    Ok(())
}

async fn put(client: &Client, insert: &Statement, e: Event) -> Result<u64, Error> {
    client.execute(insert, &[&e.id, &e.customer, &e.amount, &e.note, &e.created]).await
}

pub async fn insert(address: &str, count: i64) -> Result<(), Failure> {
    let mut client = open(address).await?;
    let insert = client.prepare(INSERT_EVENT).await?;
    let tx = client.transaction().await?;
    let mut rows = 0;
    for id in 1..=count {
        rows += put(tx.client(), &insert, Event::of(id)).await?;
    }
    tx.commit().await?;
    println!("rows {rows}");
    Ok(())
}

pub async fn insert_each(address: &str, count: i64) -> Result<(), Failure> {
    let client = open(address).await?;
    let insert = client.prepare(INSERT_ORDER).await?;
    let mut ids = 0;
    for id in 1..=count {
        let e = Event::of(id);
        ids += client.query_one(&insert, &[&e.customer, &e.amount, &e.note, &e.created]).await?.get::<_, i64>(0);
    }
    println!("ids {ids}");
    Ok(())
}

pub async fn batch(address: &str, count: i64, size: i64) -> Result<(), Failure> {
    let client = open(address).await?;
    let insert = client.prepare(INSERT_EVENT).await?;
    let mut rows = 0;
    let mut next = 1;
    while next <= count {
        let end = (next + size).min(count + 1);
        // The transaction begins and ends in the trip of its commands.
        let commands = future::try_join_all((next..end).map(|id| put(&client, &insert, Event::of(id))));
        let (_, changed, _) = tokio::try_join!(biased; client.batch_execute("begin"), commands, client.batch_execute("commit"))?;
        rows += changed.iter().sum::<u64>();
        next = end;
    }
    println!("rows {rows}");
    Ok(())
}

pub async fn copy_in(address: &str, count: i64) -> Result<(), Failure> {
    let client = open(address).await?;
    let sink = client.copy_in("copy events (id, customer, amount, note, created) from stdin binary").await?;
    let mut writer = pin!(BinaryCopyInWriter::new(sink, &[Type::INT8, Type::INT4, Type::FLOAT8, Type::TEXT, Type::TIMESTAMPTZ]));
    for id in 1..=count {
        let e = Event::of(id);
        writer.as_mut().write(&[&e.id, &e.customer, &e.amount, &e.note, &e.created]).await?;
    }
    println!("rows {}", writer.finish().await?);
    Ok(())
}

/// The commands on the tables of `pgbench`, prepared.
struct Commands {
    account: Statement,
    balance: Statement,
    teller: Statement,
    branch: Statement,
    history: Statement,
}

impl Commands {
    async fn prepared(client: &Client) -> Result<Commands, Error> {
        Ok(Commands {
            account: client.prepare(UPDATE_ACCOUNT).await?,
            balance: client.prepare(SELECT_ACCOUNT).await?,
            teller: client.prepare(UPDATE_TELLER).await?,
            branch: client.prepare(UPDATE_BRANCH).await?,
            history: client.prepare(INSERT_HISTORY).await?,
        })
    }
}

async fn branches_of(client: &Client) -> Result<i64, Error> {
    Ok(client.query_one(COUNT_BRANCHES, &[]).await?.get(0))
}

pub async fn mixed(address: &str, batches: i64) -> Result<(), Failure> {
    let client = open(address).await?;
    let branches = branches_of(&client).await?;
    let commands = Commands::prepared(&client).await?;
    let insert = client.prepare(INSERT_EVENT).await?;
    let update = client.prepare("update events set note = $1 where id = $2").await?;
    let delete = client.prepare("delete from events where id = $1").await?;
    let mut drawn = Drawn::from(1);
    let mut rows = 0;
    for batch in 0..batches {
        let first = batch * 4 + 1;
        let delta = drawn.below(10001) as i32 - 5000;
        let teller = drawn.below(branches * TELLERS) as i32 + 1;
        let branch = drawn.below(branches) as i32 + 1;
        let account = drawn.below(branches * ACCOUNTS) as i32 + 1;
        let changed: [&(dyn ToSql + Sync); 2] = [&"changed", &first];
        let (_, a, b, c, d, e, f, g, h, i, j, _) = tokio::try_join!(
            biased;
            client.batch_execute("begin"),
            put(&client, &insert, Event::of(first)),
            put(&client, &insert, Event::of(first + 1)),
            put(&client, &insert, Event::of(first + 2)),
            put(&client, &insert, Event::of(first + 3)),
            client.execute_raw(&commands.account, [delta, account]),
            client.execute_raw(&commands.teller, [delta, teller]),
            client.execute_raw(&commands.branch, [delta, branch]),
            client.execute_raw(&commands.history, [teller, branch, account, delta]),
            client.execute(&update, &changed),
            client.execute_raw(&delete, [first + 1]),
            client.batch_execute("commit"),
        )?;
        rows += a + b + c + d + e + f + g + h + i + j;
    }
    println!("rows {rows}");
    Ok(())
}

/// The five commands of `pgbench`, each waiting for the answer of the one before; gives the balance the account has then.
async fn carry(tx: Transaction<'_>, commands: &Commands, t: Transfer) -> Result<i64, Error> {
    tx.execute(&commands.account, &[&t.delta, &t.account]).await?;
    let balance: i32 = tx.query_one(&commands.balance, &[&t.account]).await?.get(0);
    tx.execute(&commands.teller, &[&t.delta, &t.teller]).await?;
    tx.execute(&commands.branch, &[&t.delta, &t.branch]).await?;
    tx.execute(&commands.history, &[&t.teller, &t.branch, &t.account, &t.delta]).await?;
    tx.commit().await?;
    Ok(balance as i64)
}

pub async fn transfers(address: &str, times: i64) -> Result<(), Failure> {
    let mut client = open(address).await?;
    let client: &mut Client = &mut client;
    let branches = branches_of(client).await?;
    let commands = Commands::prepared(client).await?;
    let mut drawn = Drawn::from(1);
    let mut balances = 0;
    for _ in 0..times {
        let transfer = Transfer::drawn(&mut drawn, branches);
        balances += carry(client.transaction().await?, &commands, transfer).await?;
    }
    println!("done {times}\nbalances {balances}");
    Ok(())
}

pub async fn moves(address: String, seed: i64, times: i64) -> Result<i64, Failure> {
    let mut client = open(&address).await?;
    let client: &mut Client = &mut client;
    client.batch_execute("set synchronous_commit = on").await?;
    let branches = branches_of(client).await?;
    let commands = Commands::prepared(client).await?;
    let mut drawn = Drawn::from(seed);
    let mut moved = 0;
    for _ in 0..times {
        let transfer = Transfer::drawn(&mut drawn, branches);
        for tried in 0.. {
            let tx = client.build_transaction().isolation_level(IsolationLevel::Serializable).start().await?;
            match carry(tx, &commands, transfer).await {
                Ok(_) => break,
                Err(e) if e.code().is_some_and(|code| met(code.code())) => pause(tried).await,
                Err(e) => return Err(e.into()),
            }
        }
        moved += transfer.delta as i64;
    }
    Ok(moved)
}

pub async fn texts(address: &str, times: i64) -> Result<(), Failure> {
    let client = open(address).await?;
    let count: i64 = client.query_one("select count(*) from texts", &[]).await?.get(0);
    let select = client.prepare(SELECT_TEXT).await?;
    let (mut bytes, mut sum) = (0, 0);
    for n in 0..times {
        let body: String = client.query_one(&select, &[&(n % count + 1)]).await?.get(0);
        bytes += body.len();
        sum += body.as_bytes()[0] as i64 + body.as_bytes()[body.len() - 1] as i64;
    }
    println!("bytes {bytes}\nsum {sum}");
    Ok(())
}

pub async fn documents(address: &str, times: i64) -> Result<(), Failure> {
    let client = open(address).await?;
    let count: i64 = client.query_one("select count(*) from documents", &[]).await?.get(0);
    let select = client.prepare(SELECT_DOCUMENT).await?;
    let mut seen = Orders::default();
    for n in 0..times {
        let Json(order) = client.query_one(&select, &[&(n % count + 1)]).await?.get::<_, Json<Order>>(0);
        seen.add(&order);
    }
    seen.show();
    Ok(())
}

pub async fn cut(address: &str, times: i64) -> Result<(), Failure> {
    let client = open(address).await?;
    let stop = client.cancel_token();
    let slow = client.prepare("select $1::bigint from pg_sleep(30)").await?;
    let quick = client.prepare("select $1::bigint * 2").await?;
    let (mut cut, mut answers) = (0, 0);
    for n in 1..=times {
        match tokio::time::timeout(Duration::from_millis(20), client.query_one(&slow, &[&n])).await {
            Ok(answer) => _ = answer?,
            Err(_) => {
                // The time is over here; the server is told so on a connection of its own.
                stop.cancel_query(NoTls).await?;
                cut += 1;
            }
        }
        let row = tokio::time::timeout(ENOUGH, client.query_one(&quick, &[&n])).await??;
        answers += (row.get::<_, i64>(0) == n * 2) as i64;
    }
    println!("cut {cut}\nanswers {answers}");
    Ok(())
}
