// `tls` in Rust, on `rustls` and `tokio` (choices 4042 to 4046, 4334). See ../sg/tls.sg for what it
// prints.

use std::error::Error;
use std::net::SocketAddr;
use std::process::exit;
use std::sync::Arc;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::rustls::client::Resumption;
use tokio_rustls::rustls::crypto::{CryptoProvider, aws_lc_rs as provider};
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName, pem::PemObject};
use tokio_rustls::rustls::{
    CipherSuite, ClientConfig, CommonState, NamedGroup, ProtocolVersion, RootCertStore, ServerConfig, version::TLS13,
};
use tokio_rustls::{TlsAcceptor, TlsConnector, client, server};

const USAGE: &str = "usage: tls handshakes CERTS COUNT CLIENTS | echo CERTS SIZE CLIENTS ROUNDS | \
stream CERTS MEGABYTES SIZE CONNECTIONS | idle CERTS CONNECTIONS BYTES [ASKED] | refused CERTS COUNT CLIENTS http|protocol";

type Outcome<T> = Result<T, Box<dyn Error + Send + Sync>>;

fn usage() -> ! {
    eprintln!("{USAGE}");
    exit(2);
}

#[derive(Default)]
struct Counts {
    bytes: usize,
    sum: u64,
    agreed: bool,
}

/// The provider with the one cipher and the one group of the trial.
fn arithmetic() -> Arc<CryptoProvider> {
    Arc::new(CryptoProvider {
        cipher_suites: vec![provider::cipher_suite::TLS13_AES_128_GCM_SHA256],
        kx_groups: vec![provider::kx_group::X25519],
        ..provider::default_provider()
    })
}

fn acceptor(certs: &str) -> Outcome<TlsAcceptor> {
    let chain = CertificateDer::pem_file_iter(format!("{certs}/chain.pem"))?.collect::<Result<Vec<_>, _>>()?;
    let key = PrivateKeyDer::from_pem_file(format!("{certs}/key.pem"))?;
    let mut config = ServerConfig::builder_with_provider(arithmetic())
        .with_protocol_versions(&[&TLS13])?
        .with_no_client_auth()
        .with_single_cert(chain, key)?;
    // Nobody resumes here, so no ticket is made for it.
    config.send_tls13_tickets = 0;
    Ok(TlsAcceptor::from(Arc::new(config)))
}

fn connector(certs: &str) -> Outcome<TlsConnector> {
    let mut roots = RootCertStore::empty();
    roots.add(CertificateDer::from_pem_file(format!("{certs}/root.pem"))?)?;
    let mut config = ClientConfig::builder_with_provider(arithmetic())
        .with_protocol_versions(&[&TLS13])?
        .with_root_certificates(roots)
        .with_no_client_auth();
    config.resumption = Resumption::disabled();
    Ok(TlsConnector::from(Arc::new(config)))
}

async fn opened(address: SocketAddr, connector: &TlsConnector) -> Outcome<client::TlsStream<TcpStream>> {
    let tcp = TcpStream::connect(address).await?;
    tcp.set_nodelay(true)?;
    Ok(connector.connect(ServerName::try_from("server.example.com")?, tcp).await?)
}

async fn accepted(tcp: TcpStream, acceptor: &TlsAcceptor) -> Outcome<server::TlsStream<TcpStream>> {
    tcp.set_nodelay(true)?;
    Ok(acceptor.accept(tcp).await?)
}

fn as_meant(state: &CommonState) -> bool {
    state.protocol_version() == Some(ProtocolVersion::TLSv1_3)
        && state.negotiated_cipher_suite().map(|s| s.suite()) == Some(CipherSuite::TLS13_AES_128_GCM_SHA256)
        && state.negotiated_key_exchange_group().map(|g| g.name()) == Some(NamedGroup::X25519)
}

async fn echo_back(tcp: TcpStream, acceptor: TlsAcceptor, size: usize, total: usize) -> Outcome<()> {
    let mut tls = accepted(tcp, &acceptor).await?;
    let mut buffer = vec![0u8; size];
    let mut left = total;
    while left > 0 {
        let n = tls.read(&mut buffer).await?;
        if n == 0 {
            return Err("the client went".into());
        }
        tls.write_all(&buffer[..n]).await?;
        tls.flush().await?;
        left -= n;
    }
    tls.shutdown().await?;
    Ok(())
}

async fn serve(
    listener: TcpListener, acceptor: TlsAcceptor, connections: usize, size: usize, rounds: usize,
) -> Outcome<()> {
    let mut tasks = tokio::task::JoinSet::new();
    for _ in 0..connections {
        let (tcp, _) = listener.accept().await?;
        tasks.spawn(echo_back(tcp, acceptor.clone(), size, size * rounds));
        while let Some(done) = tasks.try_join_next() {
            done??;
        }
    }
    while let Some(done) = tasks.join_next().await {
        done??;
    }
    Ok(())
}

async fn ask(mut tls: client::TlsStream<TcpStream>, size: usize, rounds: usize) -> Outcome<Counts> {
    let mut message = vec![7u8; size];
    let mut back = vec![0u8; size];
    let mut counts = Counts { agreed: as_meant(tls.get_ref().1), ..Counts::default() };
    for round in 0..rounds {
        message[size - 1] = round as u8;
        tls.write_all(&message).await?;
        tls.flush().await?;
        tls.read_exact(&mut back).await?;
        counts.sum += back[size - 1] as u64;
        counts.bytes += size;
    }
    if tls.read(&mut back).await? != 0 {
        return Err("more than was sent came back".into());
    }
    tls.shutdown().await?;
    Ok(counts)
}

async fn gathered(mut asking: tokio::task::JoinSet<Outcome<Counts>>) -> Outcome<Counts> {
    let mut all = Counts { agreed: true, ..Counts::default() };
    while let Some(one) = asking.join_next().await {
        let one = one??;
        all.bytes += one.bytes;
        all.sum += one.sum;
        all.agreed &= one.agreed;
    }
    Ok(all)
}

async fn echo(certs: &str, size: usize, clients: usize, rounds: usize) -> Outcome<Counts> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let server = tokio::spawn(serve(listener, acceptor(certs)?, clients, size, rounds));
    let connector = connector(certs)?;
    // All are open before the first one says a word, so that they are open at once; 16 tasks open them.
    let mut opening = tokio::task::JoinSet::new();
    for i in 0..16 {
        let connector = connector.clone();
        opening.spawn(async move {
            let mut open = Vec::new();
            for _ in 0..clients / 16 + (i < clients % 16) as usize {
                open.push(opened(address, &connector).await?);
            }
            Outcome::Ok(open)
        });
    }
    let mut open = Vec::with_capacity(clients);
    while let Some(some) = opening.join_next().await {
        open.extend(some??);
    }
    let mut asking = tokio::task::JoinSet::new();
    for tls in open {
        asking.spawn(ask(tls, size, rounds));
    }
    let all = gathered(asking).await?;
    server.await??;
    Ok(all)
}

async fn handshakes(certs: &str, count: usize, clients: usize) -> Outcome<Counts> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let server = tokio::spawn(serve(listener, acceptor(certs)?, count, 1, 1));
    let connector = connector(certs)?;
    let mut asking = tokio::task::JoinSet::new();
    for i in 0..clients {
        let connector = connector.clone();
        asking.spawn(async move {
            let mut all = Counts { agreed: true, ..Counts::default() };
            for _ in 0..count / clients + (i < count % clients) as usize {
                let one = ask(opened(address, &connector).await?, 1, 1).await?;
                all.bytes += one.bytes;
                all.agreed &= one.agreed;
            }
            Ok(all)
        });
    }
    let all = gathered(asking).await?;
    server.await??;
    Ok(all)
}

async fn send(address: SocketAddr, connector: TlsConnector, pieces: usize, size: usize) -> Outcome<()> {
    let mut tls = opened(address, &connector).await?;
    let buffer: Vec<u8> = (0..size).map(|i| (i * 31 + 7) as u8).collect();
    for _ in 0..pieces {
        tls.write_all(&buffer).await?;
    }
    tls.shutdown().await?;
    tls.read_to_end(&mut Vec::new()).await?;
    Ok(())
}

async fn take(tcp: TcpStream, acceptor: TlsAcceptor, size: usize) -> Outcome<Counts> {
    let mut tls = accepted(tcp, &acceptor).await?;
    let mut all = Counts { agreed: as_meant(tls.get_ref().1), ..Counts::default() };
    let mut buffer = vec![0u8; size];
    loop {
        let n = tls.read(&mut buffer).await?;
        if n == 0 {
            break;
        }
        all.sum += buffer[..n].iter().skip((64 - all.bytes % 64) % 64).step_by(64).map(|b| *b as u64).sum::<u64>();
        all.bytes += n;
    }
    tls.shutdown().await?;
    Ok(all)
}

async fn stream(certs: &str, megabytes: usize, size: usize, connections: usize) -> Outcome<Counts> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let (acceptor, connector) = (acceptor(certs)?, connector(certs)?);
    let mut sending = tokio::task::JoinSet::new();
    let mut taking = tokio::task::JoinSet::new();
    for _ in 0..connections {
        sending.spawn(send(address, connector.clone(), megabytes * 1048576 / size, size));
        taking.spawn(take(listener.accept().await?.0, acceptor.clone(), size));
    }
    let all = gathered(taking).await?;
    while let Some(done) = sending.join_next().await {
        done??;
    }
    Ok(all)
}

/// What a client asked for, `size` bytes. The buffer is gone before the connection is silent.
async fn answer(tls: &mut server::TlsStream<TcpStream>, size: usize) -> Outcome<()> {
    let buffer = vec![7u8; 16384];
    let mut left = size;
    while left > 0 {
        let n = left.min(buffer.len());
        tls.write_all(&buffer[..n]).await?;
        left -= n;
    }
    tls.flush().await?;
    Ok(())
}

/// One client: the `asked` bytes of it are answered, and at the next, when all the others have come, it goes.
async fn hold(tcp: TcpStream, acceptor: TlsAcceptor, size: usize, asked: usize) -> Outcome<()> {
    let mut tls = accepted(tcp, &acceptor).await?;
    let mut one = [0u8; 1];
    tls.read_exact(&mut one).await?;
    if asked > 1 {
        received(&mut tls, asked - 1).await?;
    }
    answer(&mut tls, size).await?;
    tls.read_exact(&mut one).await?;
    tls.shutdown().await?;
    Ok(())
}

async fn received(tls: &mut (impl AsyncRead + Unpin), size: usize) -> Outcome<()> {
    let mut buffer = vec![0u8; 16384];
    let mut got = 0;
    while got < size {
        match tls.read(&mut buffer).await? {
            0 => return Err("the server went".into()),
            n => got += n,
        }
    }
    Ok(())
}

async fn idle(certs: &str, connections: usize, size: usize, asked: usize) -> Outcome<Counts> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let (acceptor, connector) = (acceptor(certs)?, connector(certs)?);
    let server = tokio::spawn(async move {
        let mut tasks = tokio::task::JoinSet::new();
        for _ in 0..connections {
            tasks.spawn(hold(listener.accept().await?.0, acceptor.clone(), size, asked));
        }
        while let Some(done) = tasks.join_next().await {
            done??;
        }
        Outcome::Ok(())
    });
    let mut opening = tokio::task::JoinSet::new();
    for i in 0..16 {
        let connector = connector.clone();
        opening.spawn(async move {
            let hello = vec![1u8; asked];
            let mut open = Vec::new();
            let mut all = Counts { agreed: true, ..Counts::default() };
            for _ in 0..connections / 16 + (i < connections % 16) as usize {
                let mut tls = opened(address, &connector).await?;
                tls.write_all(&hello).await?;
                tls.flush().await?;
                received(&mut tls, size).await?;
                all.bytes += size;
                all.agreed &= as_meant(tls.get_ref().1);
                open.push(tls);
            }
            Outcome::Ok((open, all))
        });
    }
    let mut all = Counts { agreed: true, ..Counts::default() };
    let mut open = Vec::new();
    while let Some(held) = opening.join_next().await {
        let (streams, one) = held??;
        all.bytes += one.bytes;
        all.agreed &= one.agreed;
        open.extend(streams);
    }
    // All of them are open here, and none has anything to say.
    all.sum = open.len() as u64;
    let mut bye = [2u8; 1];
    for mut tls in open {
        tls.write_all(&bye).await?;
        tls.flush().await?;
        if tls.read(&mut bye).await? != 0 {
            return Err("more than was sent came back".into());
        }
        tls.shutdown().await?;
    }
    server.await??;
    Ok(all)
}

/// A request as a browser or a bot sends it to the port of HTTPS, with no TLS; what comes back is read to its end.
async fn ask_plain(address: SocketAddr) -> Outcome<()> {
    let mut tcp = TcpStream::connect(address).await?;
    tcp.write_all(b"GET / HTTP/1.1\r\nHost: server.example.com\r\n\r\n").await?;
    let mut buffer = [0u8; 1024];
    while tcp.read(&mut buffer).await.unwrap_or(0) > 0 {}
    Ok(())
}

async fn ask_strange(address: SocketAddr, connector: &TlsConnector) -> Outcome<()> {
    let tcp = TcpStream::connect(address).await?;
    tcp.set_nodelay(true)?;
    match connector.connect(ServerName::try_from("server.example.com")?, tcp).await {
        Ok(_) => Err("it was not refused".into()),
        Err(_) => Ok(()),
    }
}

async fn refused(certs: &str, count: usize, clients: usize, plain: bool) -> Outcome<usize> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let mut spoken = (**acceptor(certs)?.config()).clone();
    spoken.alpn_protocols = vec![b"http/1.1".to_vec()];
    let acceptor = TlsAcceptor::from(Arc::new(spoken));
    let mut strange = (**connector(certs)?.config()).clone();
    strange.alpn_protocols = vec![b"acme-tls/1".to_vec()];
    let connector = TlsConnector::from(Arc::new(strange));
    let server = tokio::spawn(async move {
        let mut tasks = tokio::task::JoinSet::new();
        let mut turned = 0;
        for _ in 0..count {
            let (tcp, _) = listener.accept().await?;
            let acceptor = acceptor.clone();
            tasks.spawn(async move { accepted(tcp, &acceptor).await.is_err() });
            while let Some(one) = tasks.try_join_next() {
                turned += one? as usize;
            }
        }
        while let Some(one) = tasks.join_next().await {
            turned += one? as usize;
        }
        Outcome::Ok(turned)
    });
    let mut asking = tokio::task::JoinSet::new();
    for i in 0..clients {
        let connector = connector.clone();
        asking.spawn(async move {
            for _ in 0..count / clients + (i < count % clients) as usize {
                if plain { ask_plain(address).await? } else { ask_strange(address, &connector).await? }
            }
            Outcome::Ok(())
        });
    }
    while let Some(done) = asking.join_next().await {
        done??;
    }
    server.await?
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let number = |text: &str, most: usize| match text.parse::<usize>() {
        Ok(n) if n >= 1 && n <= most => n,
        _ => usage(),
    };
    let result = match words[..] {
        ["handshakes", certs, count, clients] => {
            handshakes(certs, number(count, 1000000000), number(clients, 1000)).await
        }
        ["echo", certs, size, clients, rounds] => {
            echo(certs, number(size, 16777216), number(clients, 10000), number(rounds, 1000000000)).await
        }
        ["stream", certs, megabytes, size, connections] => {
            stream(certs, number(megabytes, 1000000), number(size, 1048576), number(connections, 1000)).await
        }
        ["idle", certs, connections, size] => idle(certs, number(connections, 10000), number(size, 1000000000), 1).await,
        ["idle", certs, connections, size, asked] => {
            idle(certs, number(connections, 10000), number(size, 1000000000), number(asked, 1000000)).await
        }
        ["refused", certs, count, clients, how @ ("http" | "protocol")] => {
            let count = number(count, 1000000000);
            match refused(certs, count, number(clients, 1000), how == "http").await {
                Ok(turned) => println!("connections {count}\nrefused {turned}"),
                Err(e) => {
                    eprintln!("tls: {e}");
                    exit(1);
                }
            }
            return;
        }
        _ => usage(),
    };
    match result {
        Ok(all) => println!("bytes {}\nsum {}\nTLS 1.3, AES-128-GCM, X25519 {}", all.bytes, all.sum, all.agreed),
        Err(e) => {
            eprintln!("tls: {e}");
            exit(1);
        }
    }
}
