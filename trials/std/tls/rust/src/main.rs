// `tls` in Rust, on `rustls` and `tokio` (choices 4042 to 4046). See ../sg/tls.sg for what it
// prints.

use std::error::Error;
use std::net::SocketAddr;
use std::process::exit;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::rustls::client::Resumption;
use tokio_rustls::rustls::crypto::{CryptoProvider, aws_lc_rs as provider};
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName, pem::PemObject};
use tokio_rustls::rustls::{
    CipherSuite, ClientConfig, CommonState, NamedGroup, ProtocolVersion, RootCertStore, ServerConfig, version::TLS13,
};
use tokio_rustls::{TlsAcceptor, TlsConnector, client, server};

const USAGE: &str =
    "usage: tls handshakes CERTS COUNT CLIENTS | echo CERTS SIZE CLIENTS ROUNDS | stream CERTS MEGABYTES SIZE";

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
    let config = ServerConfig::builder_with_provider(arithmetic())
        .with_protocol_versions(&[&TLS13])?
        .with_no_client_auth()
        .with_single_cert(chain, key)?;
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
    let mut asking = tokio::task::JoinSet::new();
    for _ in 0..clients {
        let tls = opened(address, &connector).await?;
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

async fn stream(certs: &str, megabytes: usize, size: usize) -> Outcome<Counts> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let connector = connector(certs)?;
    let sender = tokio::spawn(async move {
        let mut tls = opened(address, &connector).await?;
        let buffer: Vec<u8> = (0..size).map(|i| (i * 31 + 7) as u8).collect();
        for _ in 0..megabytes * 1048576 / size {
            tls.write_all(&buffer).await?;
        }
        tls.shutdown().await?;
        tls.read_to_end(&mut Vec::new()).await?;
        Ok::<(), Box<dyn Error + Send + Sync>>(())
    });
    let mut tls = accepted(listener.accept().await?.0, &acceptor(certs)?).await?;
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
    sender.await??;
    Ok(all)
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
        ["stream", certs, megabytes, size] if 1048576 % number(size, 1048576) == 0 => {
            stream(certs, number(megabytes, 1000000), number(size, 1048576)).await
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
