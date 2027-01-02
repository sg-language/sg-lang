//! `sql` in Rust: SQLite through `rusqlite` (choice 4503), linked with the SQLite the other two have. See ../sg/main.sg for
//! what each command does and prints. A command that runs many times is prepared once, and one whose text is written anew
//! goes through `prepare_cached`, as the documentation of `rusqlite` shows.

use std::error::Error;
use std::process::exit;
use std::thread;
use std::time::Duration;

use chrono::{DateTime, Days, NaiveDate, TimeDelta, Utc};
use rusqlite::{Connection, Params, Row, Statement, Transaction, params};
use uuid::Uuid;

const USAGE: &str = "usage: sql library | insert OUT USERS | users DB TIMES | insert-wide OUT ROWS | wide DB TIMES | insert-posts OUT USERS ARTICLES COMMENTS plain|other | posts DB USERS TIMES | insert-tree OUT USERS ARTICLES COMMENTS | tree DB TIMES | typed DB TIMES | statements DB COUNT TIMES | blobs DB TIMES | held DB CONNECTIONS | together DB TASKS | beside DB TASKS TIMES TRANSACTIONS";

// 2023-10-01T10:00:00Z and 2025-08-17T00:00:00Z, where the moments of the rows begin.
const START: i64 = 1_696_154_400_000;
const POSTS_START: i64 = 1_755_388_800_000;
const WIDE_START: i64 = 1_700_000_000_000;

const PLAIN_TEXT: &str = "text text text text text text text text text text text text";
const OTHER_TEXT: &str = "Dün akşam yağmur vardı, 東京は晴れ, а в Москве снег 🙂 çok şükür";

/// How many users one transaction of `beside` puts in.
const TOGETHER: i64 = 10;

const INSERT_USER: &str = "insert into users (id, created, email, active) values (?, ?, ?, ?)";
const INSERT_ARTICLE: &str = "insert into articles (id, created, userId, text) values (?, ?, ?, ?)";
const INSERT_COMMENT: &str = "insert into comments (id, created, articleId, text) values (?, ?, ?, ?)";
const SELECT_USERS: &str = "select id, created, email, active from users order by id";
const JOIN: &str = "select users.id, users.created, users.email, users.active, articles.id, articles.created, articles.userId, articles.text, comments.id, comments.created, comments.articleId, comments.text from users left join articles on articles.userId = users.id left join comments on comments.articleId = articles.id";
const ORDER: &str = "order by users.created, articles.created, comments.created";

type Failure = Box<dyn Error + Send + Sync>;

struct User {
    id: i64,
    created: DateTime<Utc>,
    email: String,
    active: bool,
}

struct Article {
    id: i64,
    created: DateTime<Utc>,
    user: i64,
    text: String,
}

struct Comment {
    id: i64,
    created: DateTime<Utc>,
    article: i64,
    text: String,
}

fn moment(milliseconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp_millis(milliseconds).expect("a moment chrono holds")
}

/// The user `id`, counted from 1, made a minute after the one before it.
fn user_of(id: i64) -> User {
    User { id, created: moment(START + (id - 1) * 60000), email: email_of(id), active: true }
}

fn email_of(id: i64) -> String {
    format!("user{id:08}@example.com")
}

fn seconds_of(moment: DateTime<Utc>) -> i64 {
    (moment.timestamp_millis() - START) / 1000
}

/// What was read, added up.
#[derive(Default)]
struct Seen {
    rows: i64,
    ids: i64,
    seconds: i64,
    bytes: i64,
    active: i64,
}

impl Seen {
    fn user(&mut self, user: &User) {
        self.rows += 1;
        self.ids += user.id;
        self.seconds += seconds_of(user.created);
        self.bytes += user.email.len() as i64;
        self.active += i64::from(user.active);
    }

    fn add(&mut self, other: &Seen) {
        self.rows += other.rows;
        self.ids += other.ids;
        self.seconds += other.seconds;
        self.bytes += other.bytes;
        self.active += other.active;
    }

    fn show(&self) {
        println!("rows {}\nids {}\nseconds {}\nbytes {}\nactive {}", self.rows, self.ids, self.seconds, self.bytes, self.active);
    }
}

// ---- the file

/// A connection that holds its foreign keys, waits a minute for a lock and does not wait for the disk.
fn open(path: &str) -> rusqlite::Result<Connection> {
    let db = Connection::open(path)?;
    db.pragma_update(None, "foreign_keys", 1)?;
    db.pragma_update(None, "synchronous", "off")?;
    db.busy_timeout(Duration::from_secs(60))?;
    Ok(db)
}

fn create(path: &str) -> rusqlite::Result<Connection> {
    let db = open(path)?;
    db.execute_batch(
        "create table users (id integer primary key not null, created integer not null, email text not null, active integer not null);
         create index users_created on users(created);
         create table articles (id integer primary key not null, created integer not null, userId integer not null references users(id), text text not null);
         create index articles_created on articles(created);
         create index articles_userId on articles(userId);
         create table comments (id integer primary key not null, created integer not null, articleId integer not null references articles(id), text text not null);
         create index comments_created on comments(created);
         create index comments_articleId on comments(articleId);",
    )?;
    Ok(db)
}

fn library() -> Result<(), Failure> {
    let db = Connection::open_in_memory()?;
    println!("{}", db.query_row("select sqlite_version() || ' ' || sqlite_source_id()", [], |row| row.get::<_, String>(0))?);
    let mut stmt = db.prepare("pragma compile_options")?;
    for option in stmt.query_map([], |row| row.get::<_, String>(0))? {
        println!("{}", option?);
    }
    Ok(())
}

// ---- users

fn add_user(stmt: &mut Statement, user: &User) -> rusqlite::Result<usize> {
    stmt.execute(params![user.id, user.created.timestamp_millis(), user.email, user.active])
}

fn add_article(stmt: &mut Statement, article: &Article) -> rusqlite::Result<usize> {
    stmt.execute(params![article.id, article.created.timestamp_millis(), article.user, article.text])
}

fn add_comment(stmt: &mut Statement, comment: &Comment) -> rusqlite::Result<usize> {
    stmt.execute(params![comment.id, comment.created.timestamp_millis(), comment.article, comment.text])
}

fn insert(path: &str, users: i64) -> Result<(), Failure> {
    let mut db = create(path)?;
    let tx = db.transaction()?;
    {
        let mut stmt = tx.prepare(INSERT_USER)?;
        for id in 1..=users {
            add_user(&mut stmt, &user_of(id))?;
        }
    }
    tx.commit()?;
    println!("rows {users}");
    Ok(())
}

/// The user of a row of `id`, `created`, `email` and `active`.
fn user_from(row: &Row) -> rusqlite::Result<User> {
    Ok(User { id: row.get(0)?, created: moment(row.get(1)?), email: row.get(2)?, active: row.get(3)? })
}

fn read_users(path: &str, times: i64) -> Result<Seen, Failure> {
    let db = open(path)?;
    let mut stmt = db.prepare(SELECT_USERS)?;
    let mut seen = Seen::default();
    for _ in 0..times {
        let users = stmt.query_map([], user_from)?.collect::<rusqlite::Result<Vec<User>>>()?;
        for user in &users {
            seen.user(user);
        }
    }
    Ok(seen)
}

// ---- rows of many kinds

struct Entry {
    id: i64,
    account: i64,
    name: String,
    note: Option<String>,
    price: Option<f64>,
    rate: Option<f64>,
    paid: Option<bool>,
    photo: Option<Vec<u8>>,
    created: Option<DateTime<Utc>>,
    shipped: Option<DateTime<Utc>>,
    day: Option<NaiveDate>,
    token: Option<Uuid>,
}

/// The entry `id`, counted from 1: a number that looks drawn says what it holds, and its bits which columns are null.
fn entry_of(id: i64) -> Entry {
    let drawn = (id - 1) * 2_654_435_761 % 4_294_967_296;
    let there = |column: u32| drawn >> column & 1 == 0;
    let photo = (0..64).map(|k| (drawn + k * 31) as u8).collect();
    let mut token: [u8; 16] = std::array::from_fn(|k| (drawn >> (8 * (k % 4))) as u8 ^ (k * 17) as u8);
    token[6] = token[6] & 0x0F | 0x40;
    token[8] = token[8] & 0x3F | 0x80;
    let created = moment(WIDE_START + drawn);
    Entry {
        id,
        account: drawn * 1000 + 7,
        name: format!("Customer {id}"),
        note: there(4).then(|| format!("Çağrı {id}: ödeme bekliyor, 注文 {}", drawn % 1000)),
        price: there(5).then(|| (drawn % 1_000_000) as f64 / 100.0),
        rate: there(6).then(|| (drawn % 997) as f64 / 997.0),
        paid: there(7).then_some(drawn % 3 == 0),
        photo: there(8).then_some(photo),
        created: there(9).then_some(created),
        shipped: there(10).then(|| created + TimeDelta::days(drawn % 30)),
        day: there(11).then(|| NaiveDate::default() + Days::new((19000 + drawn % 3000) as u64)),
        token: there(12).then(|| Uuid::from_bytes(token)),
    }
}

fn insert_wide(path: &str, count: i64) -> Result<(), Failure> {
    let mut db = open(path)?;
    db.execute(
        "create table entries (id integer primary key not null, account integer not null, name text not null, note text, price real, rate real, paid boolean, photo blob, created datetime, shipped datetime, day date, token text)",
        [],
    )?;
    let tx = db.transaction()?;
    {
        let mut stmt = tx.prepare(
            "insert into entries (id, account, name, note, price, rate, paid, photo, created, shipped, day, token) values (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )?;
        for id in 1..=count {
            let e = entry_of(id);
            // SQLite has no kind for an id, so it goes as its text.
            let token = e.token.map(|token| token.to_string());
            stmt.execute(params![e.id, e.account, e.name, e.note, e.price, e.rate, e.paid, e.photo, e.created, e.shipped, e.day, token])?;
        }
    }
    tx.commit()?;
    println!("rows {count}");
    Ok(())
}

fn wide(path: &str, times: i64) -> Result<(), Failure> {
    let db = open(path)?;
    let mut stmt = db.prepare("select id, account, name, note, price, rate, paid, photo, created, shipped, day, token from entries order by id")?;
    let (mut count, mut nulls, mut ids, mut accounts, mut texts, mut cents, mut parts) = (0i64, 0i64, 0i64, 0i64, 0i64, 0i64, 0i64);
    let (mut paid, mut photos, mut created, mut shipped, mut days, mut tokens) = (0i64, 0i64, 0i64, 0i64, 0i64, 0i64);
    for _ in 0..times {
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            count += 1;
            ids += row.get::<_, i64>(0)?;
            accounts += row.get::<_, i64>(1)?;
            texts += row.get::<_, String>(2)?.len() as i64;
            match row.get::<_, Option<String>>(3)? {
                None => nulls += 1,
                Some(note) => texts += note.len() as i64,
            }
            match row.get::<_, Option<f64>>(4)? {
                None => nulls += 1,
                Some(price) => cents += (price * 100.0 + 0.5) as i64,
            }
            match row.get::<_, Option<f64>>(5)? {
                None => nulls += 1,
                Some(rate) => parts += (rate * 997.0 + 0.5) as i64,
            }
            match row.get::<_, Option<bool>>(6)? {
                None => nulls += 1,
                Some(yes) => paid += i64::from(yes),
            }
            match row.get::<_, Option<Vec<u8>>>(7)? {
                None => nulls += 1,
                Some(photo) => photos += photo.len() as i64 + i64::from(photo[0]) + i64::from(photo[photo.len() - 1]),
            }
            match row.get::<_, Option<DateTime<Utc>>>(8)? {
                None => nulls += 1,
                Some(moment) => created += moment.timestamp_millis() - WIDE_START,
            }
            match row.get::<_, Option<DateTime<Utc>>>(9)? {
                None => nulls += 1,
                Some(moment) => shipped += moment.timestamp_millis() - WIDE_START,
            }
            match row.get::<_, Option<NaiveDate>>(10)? {
                None => nulls += 1,
                Some(day) => days += (day - NaiveDate::default()).num_days(),
            }
            match row.get::<_, Option<String>>(11)? {
                None => nulls += 1,
                Some(text) => {
                    let token = Uuid::parse_str(&text)?.into_bytes();
                    tokens += i64::from(token[0]) + i64::from(token[15]);
                }
            }
        }
    }
    println!(
        "rows {count}\nnulls {nulls}\nids {ids}\naccounts {accounts}\ntexts {texts}\ncents {cents}\nparts {parts}\npaid {paid}\nphotos {photos}\ncreated {created}\nshipped {shipped}\ndays {days}\ntokens {tokens}"
    );
    Ok(())
}

// ---- users with their articles and comments

fn insert_posts(path: &str, users: i64, articles: i64, comments: i64, text: &str) -> Result<(), Failure> {
    let mut db = create(path)?;
    let (mut made, mut article, mut comment) = (0, 0, 0);
    // The moment of the next row, a second after the one before it.
    let mut next = || {
        made += 1;
        moment(POSTS_START + (made - 1) * 1000)
    };
    for id in 1..=users {
        let tx: Transaction = db.transaction()?;
        {
            let mut of_users = tx.prepare_cached(INSERT_USER)?;
            let mut of_articles = tx.prepare_cached(INSERT_ARTICLE)?;
            let mut of_comments = tx.prepare_cached(INSERT_COMMENT)?;
            add_user(&mut of_users, &User { id, created: next(), email: email_of(id), active: true })?;
            for _ in 0..articles {
                article += 1;
                add_article(&mut of_articles, &Article { id: article, created: next(), user: id, text: text.to_string() })?;
                for _ in 0..comments {
                    comment += 1;
                    add_comment(&mut of_comments, &Comment { id: comment, created: next(), article, text: text.to_string() })?;
                }
            }
        }
        tx.commit()?;
    }
    println!("rows {made}");
    Ok(())
}

fn minute_of(id: i64) -> DateTime<Utc> {
    moment(START + id * 60000)
}

fn insert_tree(path: &str, users: i64, articles: i64, comments: i64) -> Result<(), Failure> {
    let mut db = create(path)?;
    let tx = db.transaction()?;
    {
        let mut stmt = tx.prepare(INSERT_USER)?;
        for id in 1..=users {
            add_user(&mut stmt, &User { id, created: minute_of(id), email: email_of(id), active: id % 2 == 0 })?;
        }
    }
    tx.commit()?;
    let tx = db.transaction()?;
    {
        let mut stmt = tx.prepare(INSERT_ARTICLE)?;
        for id in 1..=users * articles {
            add_article(&mut stmt, &Article { id, created: minute_of(id), user: (id - 1) / articles + 1, text: "article text".to_string() })?;
        }
    }
    tx.commit()?;
    let tx = db.transaction()?;
    {
        let mut stmt = tx.prepare(INSERT_COMMENT)?;
        for id in 1..=users * articles * comments {
            add_comment(&mut stmt, &Comment { id, created: minute_of(id), article: (id - 1) / comments + 1, text: "comment text".to_string() })?;
        }
    }
    tx.commit()?;
    println!("rows {}", users + users * articles + users * articles * comments);
    Ok(())
}

/// Users, articles and comments, each in the order they came.
#[derive(Default)]
struct Tree {
    users: Vec<User>,
    articles: Vec<Article>,
    comments: Vec<Comment>,
}

impl Tree {
    /// The rows of a join, each a comment beside its article and its user, taken apart. They come in the order of their
    /// users and articles, so a new one is one that is not the last.
    fn joined(&mut self, stmt: &mut Statement, values: impl Params) -> rusqlite::Result<()> {
        let (mut last_user, mut last_article) = (0, 0);
        let mut rows = stmt.query(values)?;
        while let Some(row) = rows.next()? {
            let user = user_from(row)?;
            let article = Article { id: row.get(4)?, created: moment(row.get(5)?), user: row.get(6)?, text: row.get(7)? };
            self.comments.push(Comment { id: row.get(8)?, created: moment(row.get(9)?), article: row.get(10)?, text: row.get(11)? });
            if user.id != last_user {
                last_user = user.id;
                self.users.push(user);
            }
            if article.id != last_article {
                last_article = article.id;
                self.articles.push(article);
            }
        }
        Ok(())
    }
}

/// What of a tree is printed.
#[derive(Default)]
struct Grown {
    users: usize,
    articles: usize,
    comments: usize,
    ids: i64,
    seconds: i64,
    bytes: usize,
}

impl Grown {
    fn tree(&mut self, tree: &Tree) {
        self.users += tree.users.len();
        self.articles += tree.articles.len();
        self.comments += tree.comments.len();
        for user in &tree.users {
            self.ids += user.id;
            self.seconds += seconds_of(user.created);
            self.bytes += user.email.len();
        }
        for article in &tree.articles {
            self.ids += article.id + article.user;
            self.seconds += seconds_of(article.created);
            self.bytes += article.text.len();
        }
        for comment in &tree.comments {
            self.ids += comment.id + comment.article;
            self.seconds += seconds_of(comment.created);
            self.bytes += comment.text.len();
        }
    }

    fn show(&self) {
        println!(
            "users {}\narticles {}\ncomments {}\nids {}\nseconds {}\nbytes {}",
            self.users, self.articles, self.comments, self.ids, self.seconds, self.bytes
        );
    }
}

fn posts(path: &str, users: i64, times: i64) -> Result<(), Failure> {
    let db = open(path)?;
    let mut stmt = db.prepare(&format!("{JOIN} where users.email = ? {ORDER}"))?;
    let mut grown = Grown::default();
    for _ in 0..times {
        let mut tree = Tree::default();
        for id in 1..=users {
            tree.joined(&mut stmt, [email_of(id)])?;
        }
        grown.tree(&tree);
    }
    grown.show();
    Ok(())
}

fn tree(path: &str, times: i64) -> Result<(), Failure> {
    let db = open(path)?;
    let mut stmt = db.prepare(&format!("{JOIN} {ORDER}"))?;
    let mut grown = Grown::default();
    for _ in 0..times {
        let mut tree = Tree::default();
        tree.joined(&mut stmt, [])?;
        grown.tree(&tree);
    }
    grown.show();
    Ok(())
}

/// A row of the join as one struct.
struct Line {
    user_id: i64,
    user_created: i64,
    user_email: String,
    user_active: bool,
    article_id: i64,
    article_created: i64,
    article_user_id: i64,
    article_text: String,
    comment_id: i64,
    comment_created: i64,
    comment_article_id: i64,
    comment_text: String,
}

fn line_from(row: &Row) -> rusqlite::Result<Line> {
    Ok(Line {
        user_id: row.get(0)?,
        user_created: row.get(1)?,
        user_email: row.get(2)?,
        user_active: row.get(3)?,
        article_id: row.get(4)?,
        article_created: row.get(5)?,
        article_user_id: row.get(6)?,
        article_text: row.get(7)?,
        comment_id: row.get(8)?,
        comment_created: row.get(9)?,
        comment_article_id: row.get(10)?,
        comment_text: row.get(11)?,
    })
}

fn typed(path: &str, times: i64) -> Result<(), Failure> {
    let db = open(path)?;
    let mut stmt = db.prepare(&format!("{JOIN} {ORDER}"))?;
    let mut seen = Seen::default();
    for _ in 0..times {
        let lines = stmt.query_map([], line_from)?.collect::<rusqlite::Result<Vec<Line>>>()?;
        for line in &lines {
            seen.rows += 1;
            seen.ids += line.user_id + line.article_id + line.article_user_id + line.comment_id + line.comment_article_id;
            seen.seconds += (line.user_created + line.article_created + line.comment_created - 3 * START) / 1000;
            seen.bytes += (line.user_email.len() + line.article_text.len() + line.comment_text.len()) as i64;
            seen.active += i64::from(line.user_active);
        }
    }
    seen.show();
    Ok(())
}

// ---- texts that differ

fn statements(path: &str, count: i64, times: i64) -> Result<(), Failure> {
    let db = open(path)?;
    let users: i64 = db.query_row("select count(*) from users", [], |row| row.get(0))?;
    // A program that writes a number into its text, as many do, has a text for each number.
    let texts: Vec<String> = (1..=count).map(|n| format!("select id, created, email, active from users where id = ? limit {n}")).collect();
    let mut seen = Seen::default();
    for _ in 0..times {
        for (n, text) in (0..).zip(&texts) {
            let mut stmt = db.prepare_cached(text)?;
            for user in stmt.query_map([n % users + 1], user_from)? {
                seen.user(&user?);
            }
        }
    }
    seen.show();
    Ok(())
}

// ---- large bytes

fn blobs(path: &str, times: i64) -> Result<(), Failure> {
    let db = open(path)?;
    let mut stmt = db.prepare("select id, data from files order by id")?;
    let (mut count, mut bytes, mut sum) = (0i64, 0i64, 0i64);
    for _ in 0..times {
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            // The bytes of the row, lent until the next one.
            let data = row.get_ref(1)?.as_blob()?;
            count += 1;
            bytes += data.len() as i64;
            sum += i64::from(data[0]) + i64::from(data[data.len() / 2]) + i64::from(data[data.len() - 1]);
        }
    }
    println!("rows {count}\nbytes {bytes}\nsum {sum}");
    Ok(())
}

fn held(path: &str, connections: i64) -> Result<(), Failure> {
    let mut kept = Vec::new();
    let mut bytes = 0;
    for _ in 0..connections {
        let db = open(path)?;
        let data: Vec<u8> = db.query_row("select data from files where id = 1", [], |row| row.get(0))?;
        bytes += data.len();
        kept.push(db);
    }
    println!("connections {}\nbytes {bytes}", kept.len());
    Ok(())
}

// ---- many at once

/// Runs each of `works` in a thread and adds up what they saw, or gives the first error.
fn each(works: Vec<Box<dyn FnOnce() -> Result<Seen, Failure> + Send>>) -> Result<Seen, Failure> {
    let running: Vec<_> = works.into_iter().map(thread::spawn).collect();
    let mut all = Seen::default();
    for one in running {
        all.add(&one.join().expect("a thread that did not panic")?);
    }
    Ok(all)
}

fn together(path: &str, tasks: i64) -> Result<(), Failure> {
    let mut works: Vec<Box<dyn FnOnce() -> Result<Seen, Failure> + Send>> = Vec::new();
    for _ in 0..tasks {
        let path = path.to_string();
        works.push(Box::new(move || read_users(&path, 1)));
    }
    each(works)?.show();
    Ok(())
}

/// All users read `times` times, those that were there before the writer began added up. Each reading sees the file as it
/// was at one moment: a whole number of transactions, and no fewer than the reading before it.
fn reads_beside(path: &str, there: i64, times: i64) -> Result<Seen, Failure> {
    let db = open(path)?;
    let mut stmt = db.prepare(SELECT_USERS)?;
    let mut seen = Seen::default();
    let mut before = 0;
    for _ in 0..times {
        let mut later = 0;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let user = user_from(row)?;
            if user.id > there {
                later += 1;
            } else {
                seen.user(&user);
            }
        }
        if later % TOGETHER != 0 || later < before {
            return Err(format!("{later} users of the writer were seen after {before}, which is no moment of the file").into());
        }
        before = later;
    }
    Ok(seen)
}

fn writes_beside(path: &str, there: i64, transactions: i64) -> Result<Seen, Failure> {
    let mut db = open(path)?;
    let mut id = there;
    for _ in 0..transactions {
        let tx = db.transaction()?;
        {
            let mut stmt = tx.prepare_cached(INSERT_USER)?;
            for _ in 0..TOGETHER {
                id += 1;
                add_user(&mut stmt, &user_of(id))?;
            }
        }
        tx.commit()?;
    }
    Ok(Seen::default())
}

fn beside(path: &str, tasks: i64, times: i64, transactions: i64) -> Result<(), Failure> {
    let db = open(path)?;
    let count = || db.query_row("select count(*) from users", [], |row| row.get::<_, i64>(0));
    let there = count()?;
    let writer = path.to_string();
    let mut works: Vec<Box<dyn FnOnce() -> Result<Seen, Failure> + Send>> = vec![Box::new(move || writes_beside(&writer, there, transactions))];
    for _ in 0..tasks {
        let path = path.to_string();
        works.push(Box::new(move || reads_beside(&path, there, times)));
    }
    each(works)?.show();
    println!("written {}", count()? - there);
    Ok(())
}

// ---- the command line

fn usage() -> ! {
    eprintln!("{USAGE}");
    exit(2)
}

fn number(text: &str, most: i64) -> i64 {
    match text.parse() {
        Ok(value) if (1..=most).contains(&value) => value,
        _ => usage(),
    }
}

fn main() {
    const MANY: i64 = 1_000_000_000;
    const FEW: i64 = 1_000_000;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match words[..] {
        ["library"] => library(),
        ["insert", path, users] => insert(path, number(users, MANY)),
        ["users", path, times] => read_users(path, number(times, MANY)).map(|seen| seen.show()),
        ["insert-wide", path, count] => insert_wide(path, number(count, MANY)),
        ["wide", path, times] => wide(path, number(times, MANY)),
        ["insert-posts", path, users, articles, comments, kind @ ("plain" | "other")] => {
            let text = if kind == "plain" { PLAIN_TEXT } else { OTHER_TEXT };
            insert_posts(path, number(users, FEW), number(articles, FEW), number(comments, FEW), text)
        }
        ["posts", path, users, times] => posts(path, number(users, FEW), number(times, MANY)),
        ["insert-tree", path, users, articles, comments] => insert_tree(path, number(users, FEW), number(articles, FEW), number(comments, FEW)),
        ["tree", path, times] => tree(path, number(times, MANY)),
        ["typed", path, times] => typed(path, number(times, MANY)),
        ["statements", path, count, times] => statements(path, number(count, FEW), number(times, MANY)),
        ["blobs", path, times] => blobs(path, number(times, MANY)),
        ["held", path, connections] => held(path, number(connections, 1000)),
        ["together", path, tasks] => together(path, number(tasks, 1000)),
        ["beside", path, tasks, times, transactions] => beside(path, number(tasks, 1000), number(times, MANY), number(transactions, MANY)),
        _ => usage(),
    };
    if let Err(cause) = done {
        eprintln!("sql: {cause}");
        exit(1);
    }
}
