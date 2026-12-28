//! `net`: the network measured against `std::net` and `tokio` (choices 1553, 1629-1637, 1678-1682, 4400).
//! Everything runs in one program, over the loopback: the server and its clients are tasks of it.
//! MODE is `async` (`tokio`, with the runtime of several threads `#[tokio::main]` makes) or
//! `blocking` (`std::net`, a thread for each task):
//!
//!     net echo MODE SIZE CLIENTS ROUNDS    CLIENTS connections, each sending SIZE bytes and waiting
//!                                          for them to come back, ROUNDS times
//!     net connect MODE COUNT CLIENTS SIZE  COUNT connections, opened by CLIENTS tasks one after another,
//!                                          each sending SIZE bytes, taking them back and seeing the
//!                                          server close
//!     net stream MODE MEGABYTES BUFFER     MEGABYTES megabytes sent one way, BUFFER bytes at a time,
//!                                          and received BUFFER bytes at a time
//!     net both MODE MEGABYTES BUFFER CONNECTIONS   the same both ways at once on each connection
//!     net lines MODE FILE                  FILE sent over a connection in pieces of 64 KB and read
//!                                          on the other side line by line
//!     net udp MODE SIZE CLIENTS ROUNDS     CLIENTS sockets, each sending datagrams of SIZE bytes to
//!                                          one that sends each back, ROUNDS times
//!     net limit SIZE CLIENTS ROUNDS HOW    `echo`, async, with a limit of time on each read: HOW is
//!                                          `kept`, 30 s that nobody needs, or `passed`, where a client
//!                                          says nothing every other round, until the server has waited
//!                                          for 10 ms and asks with a byte whether it is there
//!     net work CLIENTS ROUNDS TURNS        `echo` of 64 bytes, async, where the server computes TURNS
//!                                          steps for each message, and answers with what came of them
//!     net idle CONNECTIONS BYTES           CONNECTIONS connections, async, opened by 16 tasks, each sent
//!                                          BYTES bytes and then silent, all of them open at once
//!     net address FILE                     each line of FILE read as an address with its port and
//!                                          written back into a text kept from one to the next
//!     net print FILE OUT                   the same, each address written into OUT on a line
//!
//! The connections of `echo`, `limit` and `work` are all open before the first of them says a word. The server
//! closes each connection once it has sent back all that a client sends, and the client sees it close, so the
//! wait of TCP after a close (TIME_WAIT) is on the server's side and the ports of the clients are
//! free again (choice 1684). What is printed is counted from what came back: the last byte of each
//! message is the number of its round, so the sums say that every message came back whole and in
//! order. A wrong use is told on the standard
//! error, with exit code 2; a failure of the network, with exit code 1.

use std::fmt::Write as _;
use std::io::{self, BufRead, BufReader, BufWriter, ErrorKind, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::process::exit;
use std::thread;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt};
use tokio::task::JoinSet;
use tokio::time::timeout;

const USAGE: &str = "usage: net echo MODE SIZE CLIENTS ROUNDS | connect MODE COUNT CLIENTS SIZE | stream MODE MEGABYTES BUFFER | both MODE MEGABYTES BUFFER CONNECTIONS | lines MODE FILE | udp MODE SIZE CLIENTS ROUNDS | limit SIZE CLIENTS ROUNDS kept|passed | work CLIENTS ROUNDS TURNS | idle CONNECTIONS BYTES | address FILE | print FILE OUT\n       MODE is async or blocking";

const KEPT: Duration = Duration::from_secs(30);
const PASSED: Duration = Duration::from_millis(10);

fn ended() -> io::Error {
    io::Error::from(ErrorKind::ConnectionReset)
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Runtime::new().expect("a runtime")
}

/// How many of `count` the client `at` of `clients` has.
fn part(count: usize, clients: usize, at: usize) -> usize {
    count / clients + (at < count % clients) as usize
}

// ---- echo and connect, async

/// What a client sends, `total` bytes, sent back; then the connection is let go.
async fn echo_back(mut conn: tokio::net::TcpStream, size: usize, total: usize) -> io::Result<()> {
    conn.set_nodelay(true)?;
    let mut buffer = vec![0u8; size];
    let mut left = total;
    while left > 0 {
        let n = conn.read(&mut buffer).await?;
        if n == 0 {
            return Err(ended());
        }
        conn.write_all(&buffer[..n]).await?;
        left -= n;
    }
    Ok(())
}

/// Each connection has a task of its own, and those that have ended are let go as others come.
async fn serve_echo(
    listener: tokio::net::TcpListener,
    connections: usize,
    size: usize,
    rounds: usize,
) -> io::Result<()> {
    let mut tasks = JoinSet::new();
    for _ in 0..connections {
        let (conn, _) = listener.accept().await?;
        tasks.spawn(echo_back(conn, size, size * rounds));
        while let Some(done) = tasks.try_join_next() {
            done??;
        }
    }
    while let Some(done) = tasks.join_next().await {
        done??;
    }
    Ok(())
}

async fn opened(address: SocketAddr) -> io::Result<tokio::net::TcpStream> {
    let conn = tokio::net::TcpStream::connect(address).await?;
    conn.set_nodelay(true)?;
    Ok(conn)
}

async fn ask(mut conn: tokio::net::TcpStream, size: usize, rounds: usize) -> io::Result<i64> {
    let mut message = vec![7u8; size];
    let mut back = vec![0u8; size];
    let mut sum = 0i64;
    for round in 0..rounds {
        message[size - 1] = (round & 255) as u8;
        conn.write_all(&message).await?;
        conn.read_exact(&mut back).await?;
        sum += back[size - 1] as i64;
    }
    // The end: the server has let the connection go.
    if conn.read(&mut back).await? != 0 {
        return Err(ended());
    }
    Ok(sum)
}

/// All are open before the first one says a word, so that they are open at once.
async fn open_all(address: SocketAddr, clients: usize) -> io::Result<Vec<tokio::net::TcpStream>> {
    let mut open = Vec::with_capacity(clients);
    for _ in 0..clients {
        open.push(opened(address).await?);
    }
    Ok(open)
}

async fn echo_async(size: usize, clients: usize, rounds: usize) -> io::Result<i64> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let server = tokio::spawn(serve_echo(listener, clients, size, rounds));
    let mut asking = JoinSet::new();
    for conn in open_all(address, clients).await? {
        asking.spawn(ask(conn, size, rounds));
    }
    let mut sum = 0;
    while let Some(one) = asking.join_next().await {
        sum += one??;
    }
    server.await??;
    Ok(sum)
}

async fn connect_async(count: usize, clients: usize, size: usize) -> io::Result<i64> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let server = tokio::spawn(serve_echo(listener, count, size, 1));
    let mut visiting = JoinSet::new();
    for i in 0..clients {
        visiting.spawn(async move {
            let mut bytes = 0i64;
            for _ in 0..part(count, clients, i) {
                ask(opened(address).await?, size, 1).await?;
                bytes += size as i64;
            }
            Ok::<i64, io::Error>(bytes)
        });
    }
    let mut bytes = 0;
    while let Some(one) = visiting.join_next().await {
        bytes += one??;
    }
    server.await??;
    Ok(bytes)
}

// ---- echo and connect, blocking

fn echo_back_blocking(mut conn: TcpStream, size: usize, total: usize) -> io::Result<()> {
    conn.set_nodelay(true)?;
    let mut buffer = vec![0u8; size];
    let mut left = total;
    while left > 0 {
        let n = conn.read(&mut buffer)?;
        if n == 0 {
            return Err(ended());
        }
        conn.write_all(&buffer[..n])?;
        left -= n;
    }
    Ok(())
}

/// Each connection has a thread of its own, which the scope waits for.
fn serve_echo_blocking(listener: TcpListener, connections: usize, size: usize, rounds: usize) -> io::Result<()> {
    thread::scope(|scope| {
        for _ in 0..connections {
            let (conn, _) = listener.accept()?;
            scope.spawn(move || {
                if let Err(cause) = echo_back_blocking(conn, size, size * rounds) {
                    fail(cause);
                }
            });
        }
        Ok(())
    })
}

fn opened_blocking(address: SocketAddr) -> io::Result<TcpStream> {
    let conn = TcpStream::connect(address)?;
    conn.set_nodelay(true)?;
    Ok(conn)
}

fn ask_blocking(mut conn: TcpStream, size: usize, rounds: usize) -> io::Result<i64> {
    let mut message = vec![7u8; size];
    let mut back = vec![0u8; size];
    let mut sum = 0i64;
    for round in 0..rounds {
        message[size - 1] = (round & 255) as u8;
        conn.write_all(&message)?;
        conn.read_exact(&mut back)?;
        sum += back[size - 1] as i64;
    }
    if conn.read(&mut back)? != 0 {
        return Err(ended());
    }
    Ok(sum)
}

fn echo_blocking(size: usize, clients: usize, rounds: usize) -> io::Result<i64> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    let server = thread::spawn(move || serve_echo_blocking(listener, clients, size, rounds));
    let open = (0..clients).map(|_| opened_blocking(address)).collect::<io::Result<Vec<_>>>()?;
    let asking: Vec<_> =
        open.into_iter().map(|conn| thread::spawn(move || ask_blocking(conn, size, rounds))).collect();
    let mut sum = 0;
    for t in asking {
        sum += t.join().unwrap()?;
    }
    server.join().unwrap()?;
    Ok(sum)
}

fn connect_blocking(count: usize, clients: usize, size: usize) -> io::Result<i64> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    let server = thread::spawn(move || serve_echo_blocking(listener, count, size, 1));
    let visiting: Vec<_> = (0..clients)
        .map(|i| {
            thread::spawn(move || -> io::Result<i64> {
                let mut bytes = 0i64;
                for _ in 0..part(count, clients, i) {
                    ask_blocking(opened_blocking(address)?, size, 1)?;
                    bytes += size as i64;
                }
                Ok(bytes)
            })
        })
        .collect();
    let mut bytes = 0;
    for t in visiting {
        bytes += t.join().unwrap()?;
    }
    server.join().unwrap()?;
    Ok(bytes)
}

// ---- stream and both: what was received, and the sum of every 64th byte of it.

/// The bytes sent: byte `i` of the buffer, sent again and again.
fn pattern(size: usize) -> Vec<u8> {
    (0..size).map(|i| ((i * 31 + 7) & 255) as u8).collect()
}

#[derive(Default)]
struct Streamed {
    bytes: i64,
    sum: i64,
}

impl Streamed {
    /// `got` is what came next.
    fn add(&mut self, got: &[u8]) {
        let mut at = ((64 - self.bytes % 64) % 64) as usize;
        while at < got.len() {
            self.sum += got[at] as i64;
            at += 64;
        }
        self.bytes += got.len() as i64;
    }

    fn join(&mut self, one: Streamed) {
        self.bytes += one.bytes;
        self.sum += one.sum;
    }
}

fn send_blocking(conn: &mut TcpStream, pieces: usize, size: usize) -> io::Result<()> {
    let buffer = pattern(size);
    for _ in 0..pieces {
        conn.write_all(&buffer)?;
    }
    conn.shutdown(Shutdown::Write)
}

fn receive_blocking(conn: &mut TcpStream, size: usize) -> io::Result<Streamed> {
    let mut buffer = vec![0u8; size];
    let mut all = Streamed::default();
    loop {
        let n = conn.read(&mut buffer)?;
        if n == 0 {
            return Ok(all);
        }
        all.add(&buffer[..n]);
    }
}

async fn send(conn: &mut (impl AsyncWriteExt + Unpin), pieces: usize, size: usize) -> io::Result<()> {
    let buffer = pattern(size);
    for _ in 0..pieces {
        conn.write_all(&buffer).await?;
    }
    conn.shutdown().await
}

async fn receive(conn: &mut (impl AsyncReadExt + Unpin), size: usize) -> io::Result<Streamed> {
    let mut buffer = vec![0u8; size];
    let mut all = Streamed::default();
    loop {
        let n = conn.read(&mut buffer).await?;
        if n == 0 {
            return Ok(all);
        }
        all.add(&buffer[..n]);
    }
}

fn stream_blocking(pieces: usize, size: usize) -> io::Result<Streamed> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    let sender = thread::spawn(move || send_blocking(&mut TcpStream::connect(address)?, pieces, size));
    let (mut conn, _) = listener.accept()?;
    let all = receive_blocking(&mut conn, size)?;
    sender.join().unwrap()?;
    Ok(all)
}

async fn stream_async(pieces: usize, size: usize) -> io::Result<Streamed> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let sender = tokio::spawn(async move {
        send(&mut tokio::net::TcpStream::connect(address).await?, pieces, size).await
    });
    let (mut conn, _) = listener.accept().await?;
    let all = receive(&mut conn, size).await?;
    sender.await??;
    Ok(all)
}

/// One side of a connection: a thread of its own sends while this one reads what the other side sends.
fn side_blocking(mut conn: TcpStream, pieces: usize, size: usize) -> io::Result<Streamed> {
    let mut writer = conn.try_clone()?;
    let sending = thread::spawn(move || send_blocking(&mut writer, pieces, size));
    let all = receive_blocking(&mut conn, size)?;
    sending.join().unwrap()?;
    Ok(all)
}

fn both_blocking(pieces: usize, size: usize, connections: usize) -> io::Result<Streamed> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    let mut sides = Vec::new();
    for _ in 0..connections {
        let one = TcpStream::connect(address)?;
        let (other, _) = listener.accept()?;
        sides.push(thread::spawn(move || side_blocking(other, pieces, size)));
        sides.push(thread::spawn(move || side_blocking(one, pieces, size)));
    }
    let mut all = Streamed::default();
    for t in sides {
        all.join(t.join().unwrap()?);
    }
    Ok(all)
}

/// One side of a connection: a task of its own sends while this one reads what the other side sends.
async fn side(conn: tokio::net::TcpStream, pieces: usize, size: usize) -> io::Result<Streamed> {
    let (mut reader, mut writer) = conn.into_split();
    let sending = tokio::spawn(async move { send(&mut writer, pieces, size).await });
    let all = receive(&mut reader, size).await?;
    sending.await??;
    Ok(all)
}

async fn both_async(pieces: usize, size: usize, connections: usize) -> io::Result<Streamed> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let mut sides = JoinSet::new();
    for _ in 0..connections {
        let one = tokio::net::TcpStream::connect(address).await?;
        let (other, _) = listener.accept().await?;
        sides.spawn(side(other, pieces, size));
        sides.spawn(side(one, pieces, size));
    }
    let mut all = Streamed::default();
    while let Some(one) = sides.join_next().await {
        all.join(one??);
    }
    Ok(all)
}

// ---- limit: an echo with a limit of time on each read

async fn echo_within(mut conn: tokio::net::TcpStream, size: usize, rounds: usize, passing: bool) -> io::Result<()> {
    conn.set_nodelay(true)?;
    let mut buffer = vec![0u8; size];
    for round in 0..rounds {
        if passing && round % 2 == 1 {
            if timeout(PASSED, conn.read(&mut buffer)).await.is_ok() {
                return Err(io::Error::from(ErrorKind::InvalidData));
            }
            conn.write_all(&[1]).await?;
            continue;
        }
        let mut left = size;
        while left > 0 {
            let n = timeout(KEPT, conn.read(&mut buffer[..left])).await??;
            if n == 0 {
                return Err(ended());
            }
            conn.write_all(&buffer[..n]).await?;
            left -= n;
        }
    }
    Ok(())
}

#[derive(Default)]
struct Limited {
    messages: i64,
    sum: i64,
    passed: i64,
}

async fn ask_within(
    mut conn: tokio::net::TcpStream,
    size: usize,
    rounds: usize,
    passing: bool,
) -> io::Result<Limited> {
    let mut message = vec![7u8; size];
    let mut back = vec![0u8; size];
    let mut all = Limited::default();
    for round in 0..rounds {
        // Nothing is said in a round whose limit passes: the server asks, with one byte.
        let silent = passing && round % 2 == 1;
        let wanted = if silent { 1 } else { size };
        if !silent {
            message[size - 1] = (round & 255) as u8;
            conn.write_all(&message).await?;
        }
        let mut got = 0;
        while got < wanted {
            let n = timeout(KEPT, conn.read(&mut back[got..wanted])).await??;
            if n == 0 {
                return Err(ended());
            }
            got += n;
        }
        if silent {
            all.passed += back[0] as i64;
        } else {
            all.messages += 1;
            all.sum += back[size - 1] as i64;
        }
    }
    if conn.read(&mut back).await? != 0 {
        return Err(ended());
    }
    Ok(all)
}

async fn limit(size: usize, clients: usize, rounds: usize, passing: bool) -> io::Result<Limited> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let server = tokio::spawn(async move {
        let mut tasks = JoinSet::new();
        for _ in 0..clients {
            let (conn, _) = listener.accept().await?;
            tasks.spawn(echo_within(conn, size, rounds, passing));
        }
        while let Some(done) = tasks.join_next().await {
            done??;
        }
        Ok::<(), io::Error>(())
    });
    let mut asking = JoinSet::new();
    for conn in open_all(address, clients).await? {
        asking.spawn(ask_within(conn, size, rounds, passing));
    }
    let mut all = Limited::default();
    while let Some(done) = asking.join_next().await {
        let one = done??;
        all.messages += one.messages;
        all.sum += one.sum;
        all.passed += one.passed;
    }
    server.await??;
    Ok(all)
}

// ---- work: an echo whose server computes for each message

const QUESTION: usize = 64;

/// `turns` steps of a xorshift from `seed`, each of which needs the one before it.
fn computed(seed: u8, turns: usize) -> u8 {
    let mut value = seed as u64 | 1;
    for _ in 0..turns {
        value ^= value << 13;
        value ^= value >> 7;
        value ^= value << 17;
    }
    (value >> 56) as u8
}

async fn work_back(mut conn: tokio::net::TcpStream, rounds: usize, turns: usize) -> io::Result<()> {
    conn.set_nodelay(true)?;
    let mut buffer = [0u8; QUESTION];
    for _ in 0..rounds {
        conn.read_exact(&mut buffer).await?;
        buffer[QUESTION - 1] = computed(buffer[QUESTION - 1], turns);
        conn.write_all(&buffer).await?;
    }
    Ok(())
}

async fn serve_work(listener: tokio::net::TcpListener, clients: usize, rounds: usize, turns: usize) -> io::Result<()> {
    let mut tasks = JoinSet::new();
    for _ in 0..clients {
        let (conn, _) = listener.accept().await?;
        tasks.spawn(work_back(conn, rounds, turns));
    }
    while let Some(done) = tasks.join_next().await {
        done??;
    }
    Ok(())
}

async fn work(clients: usize, rounds: usize, turns: usize) -> io::Result<i64> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let server = tokio::spawn(serve_work(listener, clients, rounds, turns));
    let mut asking = JoinSet::new();
    for conn in open_all(address, clients).await? {
        asking.spawn(ask(conn, QUESTION, rounds));
    }
    let mut sum = 0;
    while let Some(one) = asking.join_next().await {
        sum += one??;
    }
    server.await??;
    Ok(sum)
}

// ---- idle: many connections that say nothing

/// What a client asked for, `size` bytes. The buffer is gone before the connection is silent.
async fn answer(conn: &mut tokio::net::TcpStream, size: usize) -> io::Result<()> {
    let buffer = vec![7u8; 16384];
    let mut left = size;
    while left > 0 {
        let n = left.min(buffer.len());
        conn.write_all(&buffer[..n]).await?;
        left -= n;
    }
    Ok(())
}

/// One client: a byte of it is answered, and at the next, when all the others have come, it goes.
async fn hold(mut conn: tokio::net::TcpStream, size: usize) -> io::Result<()> {
    let mut asked = [0u8; 1];
    conn.read_exact(&mut asked).await?;
    answer(&mut conn, size).await?;
    conn.read_exact(&mut asked).await?;
    Ok(())
}

async fn open_held(address: SocketAddr, count: usize, size: usize) -> io::Result<Vec<tokio::net::TcpStream>> {
    let mut open = Vec::with_capacity(count);
    let mut buffer = vec![0u8; 16384];
    for _ in 0..count {
        let mut conn = tokio::net::TcpStream::connect(address).await?;
        conn.write_all(&[1]).await?;
        let mut got = 0;
        while got < size {
            let n = conn.read(&mut buffer).await?;
            if n == 0 {
                return Err(ended());
            }
            got += n;
        }
        open.push(conn);
    }
    Ok(open)
}

async fn idle(connections: usize, size: usize) -> io::Result<usize> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let server = tokio::spawn(async move {
        let mut tasks = JoinSet::new();
        for _ in 0..connections {
            let (conn, _) = listener.accept().await?;
            tasks.spawn(hold(conn, size));
        }
        while let Some(done) = tasks.join_next().await {
            done??;
        }
        Ok::<(), io::Error>(())
    });
    let mut opening = JoinSet::new();
    for i in 0..16 {
        opening.spawn(open_held(address, part(connections, 16, i), size));
    }
    let mut open = Vec::with_capacity(connections);
    while let Some(held) = opening.join_next().await {
        open.append(&mut held??);
    }
    // All of them are open here, and none has anything to say.
    let counted = open.len();
    let mut bye = [2u8; 1];
    for mut conn in open {
        conn.write_all(&bye).await?;
        if conn.read(&mut bye).await? != 0 {
            return Err(ended());
        }
    }
    server.await??;
    Ok(counted)
}

// ---- lines: the file is read whole first, then sent in pieces of 64 KB.

#[derive(Default)]
struct Lines {
    lines: i64,
    bytes: i64,
    longest: i64,
}

impl Lines {
    /// Counts a line read with its end, which is not counted (`\n` or `\r\n`).
    fn add(&mut self, line: &str) {
        let line = line.strip_suffix('\n').unwrap_or(line);
        let line = line.strip_suffix('\r').unwrap_or(line);
        self.lines += 1;
        let length = line.len() as i64;
        self.bytes += length;
        self.longest = self.longest.max(length);
    }
}

fn lines_blocking(text: Vec<u8>) -> io::Result<Lines> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    let sender = thread::spawn(move || -> io::Result<()> {
        let mut conn = TcpStream::connect(address)?;
        for piece in text.chunks(65536) {
            conn.write_all(piece)?;
        }
        Ok(())
    });
    let (conn, _) = listener.accept()?;
    let mut reader = BufReader::with_capacity(65536, conn);
    let mut line = String::new();
    let mut counts = Lines::default();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        counts.add(&line);
    }
    sender.join().unwrap()?;
    Ok(counts)
}

async fn lines_async(text: Vec<u8>) -> io::Result<Lines> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let sender = tokio::spawn(async move {
        let mut conn = tokio::net::TcpStream::connect(address).await?;
        for piece in text.chunks(65536) {
            conn.write_all(piece).await?;
        }
        Ok::<(), io::Error>(())
    });
    let (conn, _) = listener.accept().await?;
    let mut reader = tokio::io::BufReader::with_capacity(65536, conn);
    let mut line = String::new();
    let mut counts = Lines::default();
    loop {
        line.clear();
        if reader.read_line(&mut line).await? == 0 {
            break;
        }
        counts.add(&line);
    }
    sender.await.unwrap()?;
    Ok(counts)
}

// ---- udp: one socket sends each datagram back where it came from.

fn udp_blocking(size: usize, clients: usize, rounds: usize) -> io::Result<i64> {
    let socket = UdpSocket::bind("127.0.0.1:0")?;
    let to = socket.local_addr()?;
    let count = clients * rounds;
    let server = thread::spawn(move || -> io::Result<()> {
        let mut buffer = vec![0u8; size];
        for _ in 0..count {
            let (n, from) = socket.recv_from(&mut buffer)?;
            socket.send_to(&buffer[..n], from)?;
        }
        Ok(())
    });
    let mut asking = Vec::new();
    for _ in 0..clients {
        asking.push(thread::spawn(move || -> io::Result<i64> {
            let socket = UdpSocket::bind("127.0.0.1:0")?;
            let mut message = vec![7u8; size];
            let mut back = vec![0u8; size];
            let mut sum = 0i64;
            for round in 0..rounds {
                message[size - 1] = (round & 255) as u8;
                socket.send_to(&message, to)?;
                let (n, _) = socket.recv_from(&mut back)?;
                sum += back[n - 1] as i64;
            }
            Ok(sum)
        }));
    }
    let mut sum = 0;
    for t in asking {
        sum += t.join().unwrap()?;
    }
    server.join().unwrap()?;
    Ok(sum)
}

async fn udp_async(size: usize, clients: usize, rounds: usize) -> io::Result<i64> {
    let socket = tokio::net::UdpSocket::bind("127.0.0.1:0").await?;
    let to = socket.local_addr()?;
    let count = clients * rounds;
    let server = tokio::spawn(async move {
        let mut buffer = vec![0u8; size];
        for _ in 0..count {
            let (n, from) = socket.recv_from(&mut buffer).await?;
            socket.send_to(&buffer[..n], from).await?;
        }
        Ok::<(), io::Error>(())
    });
    let mut asking = Vec::new();
    for _ in 0..clients {
        asking.push(tokio::spawn(async move {
            let socket = tokio::net::UdpSocket::bind("127.0.0.1:0").await?;
            let mut message = vec![7u8; size];
            let mut back = vec![0u8; size];
            let mut sum = 0i64;
            for round in 0..rounds {
                message[size - 1] = (round & 255) as u8;
                socket.send_to(&message, to).await?;
                let (n, _) = socket.recv_from(&mut back).await?;
                sum += back[n - 1] as i64;
            }
            Ok::<i64, io::Error>(sum)
        }));
    }
    let mut sum = 0;
    for t in asking {
        sum += t.await.unwrap()?;
    }
    server.await.unwrap()?;
    Ok(sum)
}

// ---- addresses

fn addresses(path: &str) -> io::Result<()> {
    let mut reader = BufReader::with_capacity(65536, std::fs::File::open(path)?);
    let mut line = String::new();
    let mut text = String::with_capacity(64);
    let (mut count, mut v6, mut ports, mut characters, mut invalid) = (0i64, 0i64, 0i64, 0i64, 0i64);
    let mut sum = 0u64;
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let trimmed = line.strip_suffix('\n').unwrap_or(&line);
        let trimmed = trimmed.strip_suffix('\r').unwrap_or(trimmed);
        match trimmed.parse::<SocketAddr>() {
            Ok(address) => {
                text.clear();
                write!(text, "{address}").unwrap();
                if address.is_ipv6() {
                    v6 += 1;
                }
                ports += address.port() as i64;
                characters += text.len() as i64;
                sum += text.as_bytes()[(count as usize) % text.len()] as u64;
                count += 1;
            }
            Err(_) => invalid += 1,
        }
    }
    println!("addresses {count}\nv6 {v6}\nports {ports}\ncharacters {characters}\nsum {sum}\ninvalid {invalid}");
    Ok(())
}

fn print_addresses(path: &str, out: &str) -> io::Result<()> {
    let mut reader = BufReader::with_capacity(65536, std::fs::File::open(path)?);
    let mut writer = BufWriter::with_capacity(65536, std::fs::File::create(out)?);
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let trimmed = line.strip_suffix('\n').unwrap_or(&line);
        let trimmed = trimmed.strip_suffix('\r').unwrap_or(trimmed);
        match trimmed.parse::<SocketAddr>() {
            Ok(address) => writeln!(writer, "{address}")?,
            Err(_) => writeln!(writer, "invalid")?,
        }
    }
    writer.flush()
}

// ---- the command line

fn usage() -> ! {
    eprintln!("{USAGE}");
    exit(2);
}

fn number(text: &str, most: usize) -> usize {
    match text.parse::<usize>() {
        Ok(value) if value >= 1 && value <= most => value,
        _ => usage(),
    }
}

fn fail(cause: io::Error) -> ! {
    eprintln!("net: {cause}");
    exit(1);
}

fn done<T>(result: io::Result<T>) -> T {
    result.unwrap_or_else(|cause| fail(cause))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        ["address", file] => return done(addresses(file)),
        ["print", file, out] => return done(print_addresses(file, out)),
        ["limit", size, clients, rounds, how @ ("kept" | "passed")] => {
            let (size, clients, rounds) = (number(size, 16777216), number(clients, 10000), number(rounds, 1000000000));
            let all = done(runtime().block_on(limit(size, clients, rounds, how == "passed")));
            let (messages, passed) = (all.messages, all.passed);
            let bytes = messages * size as i64;
            println!("connections {clients}\nmessages {messages}\nbytes {bytes}\nsum {}\npassed {passed}", all.sum);
            return;
        }
        ["work", clients, rounds, turns] => {
            let (clients, rounds, turns) = (number(clients, 10000), number(rounds, 1000000000), number(turns, 1000000000));
            let sum = done(runtime().block_on(work(clients, rounds, turns)));
            let messages = clients * rounds;
            println!("connections {clients}\nmessages {messages}\nbytes {}\nsum {sum}", messages * QUESTION);
            return;
        }
        ["idle", connections, size] => {
            let (connections, size) = (number(connections, 10000), number(size, 1000000000));
            let counted = done(runtime().block_on(idle(connections, size)));
            println!("connections {counted}\nbytes {}", counted * size);
            return;
        }
        _ => {}
    }
    let awaited = match words[..] {
        [_, "async", ..] => true,
        [_, "blocking", ..] => false,
        _ => usage(),
    };
    match words[..] {
        [command @ ("echo" | "udp"), _, size, clients, rounds] => {
            let size = number(size, if command == "udp" { 8192 } else { 16777216 });
            let (clients, rounds) = (number(clients, 10000), number(rounds, 1000000000));
            let sum = done(match (command, awaited) {
                ("echo", true) => runtime().block_on(echo_async(size, clients, rounds)),
                ("echo", false) => echo_blocking(size, clients, rounds),
                (_, true) => runtime().block_on(udp_async(size, clients, rounds)),
                (_, false) => udp_blocking(size, clients, rounds),
            });
            let messages = clients * rounds;
            let name = if command == "echo" { "connections" } else { "sockets" };
            println!("{name} {clients}\nmessages {messages}\nbytes {}\nsum {sum}", messages * size);
        }
        ["connect", _, count, clients, size] => {
            let (count, clients, size) = (number(count, 1000000000), number(clients, 1000), number(size, 16777216));
            let bytes = done(if awaited {
                runtime().block_on(connect_async(count, clients, size))
            } else {
                connect_blocking(count, clients, size)
            });
            println!("connections {count}\nbytes {bytes}");
        }
        ["stream", _, megabytes, size] => {
            let size = number(size, 1048576);
            let pieces = number(megabytes, 1000000) * 1048576 / size;
            let all = done(if awaited {
                runtime().block_on(stream_async(pieces, size))
            } else {
                stream_blocking(pieces, size)
            });
            println!("bytes {}\nsum {}", all.bytes, all.sum);
        }
        ["both", _, megabytes, size, connections] => {
            let (size, connections) = (number(size, 1048576), number(connections, 1000));
            let pieces = number(megabytes, 1000000) * 1048576 / size;
            let all = done(if awaited {
                runtime().block_on(both_async(pieces, size, connections))
            } else {
                both_blocking(pieces, size, connections)
            });
            println!("bytes {}\nsum {}", all.bytes, all.sum);
        }
        ["lines", _, file] => {
            let text = done(std::fs::read(file));
            let counted = done(if awaited { runtime().block_on(lines_async(text)) } else { lines_blocking(text) });
            println!("lines {}\nbytes {}\nlongest {}", counted.lines, counted.bytes, counted.longest);
        }
        _ => usage(),
    }
}
