// `tunnel` in Rust, on `rustls` and `tokio` (choice 4350). See ../sg/tunnel.sg for what it does and
// prints.

use std::error::Error;
use std::future::Future;
use std::net::SocketAddr;
use std::process::exit;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinSet;
use tokio_rustls::rustls::client::Resumption;
use tokio_rustls::rustls::crypto::{CryptoProvider, aws_lc_rs as provider};
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName, pem::PemObject};
use tokio_rustls::rustls::{CipherSuite, ClientConfig, NamedGroup, ProtocolVersion, RootCertStore, ServerConfig, version::TLS13};
use tokio_rustls::{TlsAcceptor, TlsConnector};

const USAGE: &str = "usage: tunnel CERTS CONNECTIONS CLIENTS ROUNDS REQUEST ANSWER";

type Outcome<T> = Result<T, Box<dyn Error + Send + Sync>>;

fn usage() -> ! {
    eprintln!("{USAGE}");
    exit(2);
}

/// What the visitors do on each connection.
#[derive(Clone, Copy)]
struct Work {
    rounds: usize,
    request: usize,
    answer: usize,
}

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

// ---- the tunnel

async fn tunnel(tcp: TcpStream, acceptor: TlsAcceptor, service: SocketAddr) -> Outcome<()> {
    let mut visitor = acceptor.accept(tcp).await?;
    let mut inside = TcpStream::connect(service).await?;
    inside.set_nodelay(true)?;
    // Both ways, and the end of each after it, with rooms as large as a record of TLS.
    tokio::io::copy_bidirectional_with_sizes(&mut visitor, &mut inside, 16384, 16384).await?;
    Ok(())
}

// ---- the service behind it, which knows nothing of TLS

async fn answer(mut tcp: TcpStream, work: Work) -> Outcome<()> {
    let mut asked = vec![0u8; work.request];
    let mut page: Vec<u8> = (0..work.answer).map(|i| (i * 31 + 7) as u8).collect();
    for _ in 0..work.rounds {
        tcp.read_exact(&mut asked).await?;
        page[0] = asked[work.request - 1];
        tcp.write_all(&page).await?;
    }
    tcp.shutdown().await?;
    // The visitor asks for no more: what comes now is its end.
    match tcp.read(&mut asked).await? {
        0 => Ok(()),
        _ => Err("more was asked".into()),
    }
}

// ---- those who listen

async fn listen<F: Future<Output = Outcome<()>> + Send + 'static>(
    listener: TcpListener, connections: usize, take: impl Fn(TcpStream) -> F,
) -> Outcome<()> {
    let mut tasks = JoinSet::new();
    for _ in 0..connections {
        let (tcp, _) = listener.accept().await?;
        tcp.set_nodelay(true)?;
        tasks.spawn(take(tcp));
        while let Some(done) = tasks.try_join_next() {
            done??;
        }
    }
    while let Some(done) = tasks.join_next().await {
        done??;
    }
    Ok(())
}

// ---- the visitors

async fn visit(address: SocketAddr, connector: TlsConnector, connections: usize, work: Work) -> Outcome<Counts> {
    let mut all = Counts { bytes: 0, sum: 0, agreed: true };
    let mut question = vec![7u8; work.request];
    let mut page = vec![0u8; work.answer];
    for _ in 0..connections {
        let tcp = TcpStream::connect(address).await?;
        tcp.set_nodelay(true)?;
        let mut tls = connector.connect(ServerName::try_from("server.example.com")?, tcp).await?;
        let state = tls.get_ref().1;
        all.agreed &= state.protocol_version() == Some(ProtocolVersion::TLSv1_3)
            && state.negotiated_cipher_suite().map(|s| s.suite()) == Some(CipherSuite::TLS13_AES_128_GCM_SHA256)
            && state.negotiated_key_exchange_group().map(|g| g.name()) == Some(NamedGroup::X25519);
        for round in 0..work.rounds {
            question[work.request - 1] = round as u8;
            tls.write_all(&question).await?;
            tls.flush().await?;
            tls.read_exact(&mut page).await?;
            all.sum += page[0] as u64 + page[work.answer - 1] as u64;
            all.bytes += work.answer;
        }
        if tls.read(&mut page).await? != 0 {
            return Err("more than was asked for came".into());
        }
        tls.shutdown().await?;
    }
    Ok(all)
}

async fn run(certs: &str, connections: usize, clients: usize, work: Work) -> Outcome<Counts> {
    let chain = CertificateDer::pem_file_iter(format!("{certs}/chain.pem"))?.collect::<Result<Vec<_>, _>>()?;
    let key = PrivateKeyDer::from_pem_file(format!("{certs}/key.pem"))?;
    let mut server = ServerConfig::builder_with_provider(arithmetic())
        .with_protocol_versions(&[&TLS13])?
        .with_no_client_auth()
        .with_single_cert(chain, key)?;
    // Nobody resumes here, so no ticket is made for it.
    server.send_tls13_tickets = 0;
    let acceptor = TlsAcceptor::from(Arc::new(server));
    let mut roots = RootCertStore::empty();
    roots.add(CertificateDer::from_pem_file(format!("{certs}/root.pem"))?)?;
    let mut client = ClientConfig::builder_with_provider(arithmetic())
        .with_protocol_versions(&[&TLS13])?
        .with_root_certificates(roots)
        .with_no_client_auth();
    client.resumption = Resumption::disabled();
    let connector = TlsConnector::from(Arc::new(client));

    let inside = TcpListener::bind("127.0.0.1:0").await?;
    let door = TcpListener::bind("127.0.0.1:0").await?;
    let (service, address) = (inside.local_addr()?, door.local_addr()?);
    let serving = tokio::spawn(listen(inside, connections, move |tcp| answer(tcp, work)));
    let tunnels = tokio::spawn(listen(door, connections, move |tcp| tunnel(tcp, acceptor.clone(), service)));
    let mut visiting = JoinSet::new();
    for i in 0..clients {
        let mine = connections / clients + (i < connections % clients) as usize;
        visiting.spawn(visit(address, connector.clone(), mine, work));
    }
    let mut all = Counts { bytes: 0, sum: 0, agreed: true };
    while let Some(one) = visiting.join_next().await {
        let one = one??;
        all.bytes += one.bytes;
        all.sum += one.sum;
        all.agreed &= one.agreed;
    }
    tunnels.await??;
    serving.await??;
    Ok(all)
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |text: &str, most: usize| match text.parse::<usize>() {
        Ok(n) if n >= 1 && n <= most => n,
        _ => usage(),
    };
    let [certs, connections, clients, rounds, request, answer] = &args[..] else { usage() };
    let work = Work { rounds: number(rounds, 1000000000), request: number(request, 16777216), answer: number(answer, 16777216) };
    match run(certs, number(connections, 1000000000), number(clients, 1000), work).await {
        Ok(all) => println!("bytes {}\nsum {}\nTLS 1.3, AES-128-GCM, X25519 {}", all.bytes, all.sum, all.agreed),
        Err(e) => {
            eprintln!("tunnel: {e}");
            exit(1);
        }
    }
}
