//! The network in the interpreter: what parses an address, binds a listener and connects,
//! and the wait for sockets (`poll(2)`, `WSAPoll` on Windows) that the scheduler does when no
//! fiber can run. What Windows does differently is in `sys::net`.
//!
//! Sockets do not block: a call that would wait gives the turn away, and the fiber is woken
//! when its socket is ready. What has to block (looking a name up, connecting, reading the
//! input of the program) runs on a thread of its own, which tells the scheduler through a
//! socket of its own when it is done.

use std::io;
#[cfg(unix)]
use std::net::ToSocketAddrs;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV6, TcpListener, TcpStream, UdpSocket};
#[cfg(unix)]
use std::os::unix::io::AsRawFd;
#[cfg(unix)]
use std::os::unix::net::UnixStream;
#[cfg(windows)]
use std::os::windows::io::AsRawSocket;

use crate::sys::RawFd;

/// What the scheduler hears a thread through: a pair of connected sockets of the machine
/// (`UnixStream`), and on Windows, which has none, a datagram socket of `127.0.0.1` connected to
/// itself.
#[cfg(unix)]
type Bell = UnixStream;
#[cfg(windows)]
type Bell = UdpSocket;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// `host:port`, `[v6]:port`, `:port`: the host and the port; `None` when the address is not
/// `host:port`, or the port is not a number up to 65535. An empty host stays empty.
fn split(address: &str) -> Option<(&str, u16)> {
    let (host, port) = address.rsplit_once(':')?;
    if port.is_empty() || port.len() > 5 || !port.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let port = u16::try_from(port.parse::<u32>().ok()?).ok()?;
    let host = match host.strip_prefix('[') {
        Some(inner) => inner.strip_suffix(']')?,
        // A v6 host is written in brackets: `::1:80` would not say where the port starts.
        None if host.contains(':') => return None,
        None => host,
    };
    Some((host, port))
}

/// The address a listener binds to: a number, `localhost`, or nothing for every address of
/// the machine. No name is looked up, so binding never waits for the network.
pub fn bind_address(address: &str) -> Option<SocketAddr> {
    let (host, port) = split(address)?;
    let ip = match host {
        "" => IpAddr::V4(Ipv4Addr::UNSPECIFIED),
        "localhost" => IpAddr::V4(Ipv4Addr::LOCALHOST),
        _ => host.parse::<IpAddr>().ok()?,
    };
    Some(SocketAddr::new(ip, port))
}

/// `TcpListener.bind(address)`: the listener does not block.
pub fn bind(at: SocketAddr) -> io::Result<TcpListener> {
    #[cfg(unix)]
    let listener = match at.ip() {
        // SAFETY: the socket was just made, and is owned by the listener from here, which closes it.
        IpAddr::V6(ip) if ip.is_unspecified() => unsafe { std::os::unix::io::FromRawFd::from_raw_fd(crate::sys::bind_every_v6(true, at.port())?) },
        _ => TcpListener::bind(at)?,
    };
    #[cfg(unix)]
    crate::sys::longest_queue(std::os::unix::io::AsRawFd::as_raw_fd(&listener))?;
    #[cfg(windows)]
    let listener = crate::sys::net::listener(at)?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

/// What a connect gives: the stream, or why there is none. `None` as the error is a host
/// that could not be found, or an address that is not `host:port`.
pub type Connected = Result<TcpStream, Option<io::Error>>;

/// `TcpStream.connect(address)` on a thread of its own: the host is looked up, and each
/// address it has is tried in turn until one takes the connection. The stream does not block.
pub fn connect(address: &str) -> Connected {
    let (host, port) = split(address).ok_or(None)?;
    if host.is_empty() {
        return Err(None);
    }
    #[cfg(unix)]
    let addresses: Vec<SocketAddr> = (host, port).to_socket_addrs().map_err(|_| None)?.collect();
    #[cfg(windows)]
    let addresses = crate::sys::net::lookup(host, port).ok_or(None)?;
    let mut last = None;
    for at in addresses {
        match TcpStream::connect(at) {
            Ok(stream) => {
                stream.set_nonblocking(true).map_err(Some)?;
                // A small piece goes out at once (`TCP_NODELAY`, 1966), as compiled code sends it.
                let _ = stream.set_nodelay(true);
                return Ok(stream);
            }
            Err(error) => last = Some(error),
        }
    }
    Err(last)
}

/// Why a path is not one a socket of the machine can be at: one with a zero byte, or none, names no
/// file (`NotFound`, as for a file); one longer than the system's address holds is `TooLong` (1961).
pub enum UnixPath {
    NotFound,
    TooLong,
}

/// The bytes of a path of a socket of the machine, as its address holds them: at most 103 on macOS
/// (`sun_path` is 104 bytes, with the zero byte at the end), 107 on Linux and Windows.
fn unix_path(path: &str) -> Result<std::ffi::OsString, UnixPath> {
    const MOST: usize = if cfg!(target_os = "macos") { 103 } else { 107 };
    if path.is_empty() || path.contains('\0') {
        return Err(UnixPath::NotFound);
    }
    let os = crate::names::os_of(path);
    #[cfg(unix)]
    let len = std::os::unix::ffi::OsStrExt::as_bytes(os.as_os_str()).len();
    #[cfg(windows)]
    let len = path.len();
    match len > MOST {
        true => Err(UnixPath::TooLong),
        false => Ok(os),
    }
}

/// What a bind or a connect at a path gives: the socket, or why there is none.
pub type AtPath<T> = Result<T, Result<UnixPath, io::Error>>;

/// `UnixListener.bind(path)`: a listener at a path of the machine, which does not block. Its file is
/// taken away where it ends, if it is still the one it made (1962); one there already is
/// `AddressInUse`, as the system says.
#[derive(Debug)]
pub struct UnixListening {
    #[cfg(unix)]
    listener: std::os::unix::net::UnixListener,
    #[cfg(windows)]
    listener: crate::sys::net::UnixSocket,
    path: std::ffi::OsString,
    /// What the file was when the bind made it: its device and number on Linux and macOS, the
    /// time it was made on Windows.
    made: Option<(u64, u64)>,
}

/// What a file is, to tell whether the file at the path is still the socket's.
fn file_id(path: &std::ffi::OsStr) -> Option<(u64, u64)> {
    let info = std::fs::symlink_metadata(path).ok()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Some((info.dev(), info.ino()))
    }
    #[cfg(windows)]
    {
        let made = info.created().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
        Some((made.as_secs(), u64::from(made.subsec_nanos())))
    }
}

impl UnixListening {
    pub fn bind(path: &str) -> AtPath<UnixListening> {
        let os = unix_path(path).map_err(Ok)?;
        #[cfg(unix)]
        let listener = std::os::unix::net::UnixListener::bind(&os).map_err(Err)?;
        #[cfg(unix)]
        crate::sys::longest_queue(std::os::unix::io::AsRawFd::as_raw_fd(&listener)).map_err(Err)?;
        #[cfg(windows)]
        let listener = crate::sys::net::UnixSocket::bind(path).map_err(Err)?;
        listener.set_nonblocking(true).map_err(Err)?;
        let made = file_id(&os);
        Ok(UnixListening { listener, path: os, made })
    }

    /// The next connection, if one is there: a stream of the machine, held as std's `TcpStream`,
    /// whose calls (`recv`, `send`, `shutdown`) are those of any connection.
    pub fn accept(&self) -> io::Result<TcpStream> {
        #[cfg(unix)]
        let stream = {
            let (stream, _) = self.listener.accept()?;
            // SAFETY: the socket was just taken and is owned by the stream from here.
            unsafe { std::os::unix::io::FromRawFd::from_raw_fd(std::os::unix::io::IntoRawFd::into_raw_fd(stream)) }
        };
        #[cfg(windows)]
        let stream = self.listener.accept()?;
        Ok(stream)
    }

    pub fn fd(&self) -> RawFd {
        #[cfg(unix)]
        let fd = self.listener.as_raw_fd();
        #[cfg(windows)]
        let fd = self.listener.number();
        fd
    }
}

impl Drop for UnixListening {
    fn drop(&mut self) {
        if self.made.is_some() && file_id(&self.path) == self.made {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// `UnixStream.connect(path)`: a connection to the listener at a path, which does not block. Nothing
/// is looked up and nothing goes over the network, so it is done at once; a listener with no room
/// left for one more is `ConnectionRefused` on every system, where Linux would wait.
pub fn unix_connect(path: &str) -> AtPath<TcpStream> {
    let os = unix_path(path).map_err(Ok)?;
    #[cfg(unix)]
    let stream: TcpStream = {
        let stream = crate::sys::unix_connect(&os).map_err(Err)?;
        // SAFETY: as in `accept`.
        unsafe { std::os::unix::io::FromRawFd::from_raw_fd(stream) }
    };
    // Winsock takes the path as the bytes of its text; `os` was made only to check it.
    #[cfg(windows)]
    let stream = {
        let _ = os;
        crate::sys::net::UnixSocket::connect(path).map_err(Err)?
    };
    stream.set_nonblocking(true).map_err(Err)?;
    Ok(stream)
}

/// An address as the language's own module gives it to the system: whether it is v6, the high and
/// the low 64 bits of the host (a v4 host is the last 32 of `low`), the port, and the zone of a v6
/// host (the number of its interface, 0 for none).
pub fn address_of(v6: bool, high: u64, low: u64, port: u16, scope: u32) -> SocketAddr {
    match v6 {
        true => SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::from((u128::from(high) << 64) | u128::from(low)), port, 0, scope)),
        false => SocketAddr::new(IpAddr::V4(Ipv4Addr::from(low as u32)), port),
    }
}

/// The other side of a connection. Linux still knows that of one the other side broke off, by another
/// name than `getpeername` (`SO_PEERNAME`), and compiled code asks for it alike (choice 4688).
pub fn peer_of(stream: &TcpStream) -> io::Result<SocketAddr> {
    let told = stream.peer_addr();
    #[cfg(target_os = "linux")]
    if told.is_err() {
        // As many bytes as the address has: those of v6, then those of v4.
        for room in [28, 16] {
            let (mut at, mut length) = ([0u8; 28], room);
            // SAFETY: `at` has at least `length` bytes, and the system writes no more.
            if unsafe { getsockopt(stream.as_raw_fd(), 1, 28, at.as_mut_ptr().cast(), &mut length) } == 0 {
                let word = |from: usize| u64::from_be_bytes(at[from..from + 8].try_into().unwrap());
                let (port, scope) = (u16::from_be_bytes([at[2], at[3]]), u32::from_ne_bytes([at[24], at[25], at[26], at[27]]));
                return Ok(if room == 28 { address_of(true, word(8), word(16), port, scope) } else { address_of(false, 0, word(4) >> 32, port, 0) });
            }
        }
    }
    told
}

#[cfg(target_os = "linux")]
extern "C" {
    fn getsockopt(socket: std::ffi::c_int, level: std::ffi::c_int, name: std::ffi::c_int, value: *mut std::ffi::c_void, length: *mut u32) -> std::ffi::c_int;
}

/// The five numbers of an address, as `address_of` takes them: v6 (1 or 0), high, low, port, scope.
pub fn bits_of(at: SocketAddr) -> [u64; 5] {
    match at {
        SocketAddr::V4(at) => [0, 0, u64::from(u32::from(*at.ip())), u64::from(at.port()), 0],
        SocketAddr::V6(at) => {
            let bits = u128::from(*at.ip());
            [1, (bits >> 64) as u64, bits as u64, u64::from(at.port()), u64::from(at.scope_id())]
        }
    }
}

/// `System.udpBind`: a datagram socket that does not block.
pub fn udp_bind(at: SocketAddr) -> io::Result<UdpSocket> {
    #[cfg(unix)]
    let socket = match at.ip() {
        // SAFETY: as in `bind`.
        IpAddr::V6(ip) if ip.is_unspecified() => unsafe { std::os::unix::io::FromRawFd::from_raw_fd(crate::sys::bind_every_v6(false, at.port())?) },
        _ => UdpSocket::bind(at)?,
    };
    #[cfg(windows)]
    let socket = crate::sys::net::udp(at)?;
    socket.set_nonblocking(true)?;
    Ok(socket)
}

/// `System.udpAdopt`: a socket a program made itself, taken as `udp_bind` makes one: it does not
/// block, it is not handed to programs this one starts, and (on Windows) an unconnected one is not
/// told of a datagram that came back undelivered. Whether it is v6; `InvalidInput` for a handle that
/// is not a datagram socket of v4 or v6, which is left as it was.
pub fn udp_adopt(fd: crate::sys::RawFd) -> io::Result<bool> {
    let invalid = || io::Error::from(io::ErrorKind::InvalidInput);
    if !crate::sys::is_datagram_socket(fd) {
        return Err(invalid());
    }
    // SAFETY: the program gives the socket up to the `UdpSocket` it makes of it (`unsafe` in the
    // program); it is not closed here, whatever happens.
    let socket = std::mem::ManuallyDrop::new(unsafe { crate::sys::udp_of_fd(fd) });
    let v6 = match socket.local_addr() {
        Ok(SocketAddr::V6(_)) => true,
        Ok(SocketAddr::V4(_)) => false,
        // Windows gives no name to a socket not bound yet.
        Err(_) => crate::sys::unbound_v6(fd).ok_or_else(invalid)?,
    };
    crate::sys::adopted(fd, socket.peer_addr().is_ok())?;
    socket.set_nonblocking(true)?;
    Ok(v6)
}

/// `System.lookup`: the addresses of a host name, in the order the system gives them; `None`
/// when it has none.
pub fn lookup(host: &str) -> Option<Vec<IpAddr>> {
    #[cfg(unix)]
    let found = (host, 0).to_socket_addrs().ok()?;
    #[cfg(windows)]
    let found = crate::sys::net::lookup(host, 0)?;
    Some(found.into_iter().map(|at| at.ip()).collect())
}

/// A connected datagram socket is told of a datagram that came back undelivered (Windows sets
/// this apart, see `sys::net`).
pub fn udp_connected(_socket: &UdpSocket) {
    #[cfg(windows)]
    crate::sys::net::udp_connected(_socket);
}

/// The error of a datagram socket, as Linux and macOS tell it.
pub fn udp_error(error: io::Error) -> io::Error {
    #[cfg(windows)]
    let error = crate::sys::net::udp_error(error);
    error
}

/// A finished piece of work of a thread, which the scheduler hands to the fiber that waits
/// for it.
pub struct Done {
    ids: Mutex<Vec<u64>>,
    tell: Mutex<Bell>,
}

/// The end of the scheduler: it waits on `hear` with the sockets, and finds in `done` which
/// work has ended.
pub struct Wake {
    pub hear: Bell,
    pub done: Arc<Done>,
}

/// The two ends of a bell: one waited on, one rung.
#[cfg(unix)]
fn bell() -> io::Result<(Bell, Bell)> {
    UnixStream::pair()
}

#[cfg(windows)]
fn bell() -> io::Result<(Bell, Bell)> {
    let hear = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
    hear.connect(hear.local_addr()?)?;
    let tell = hear.try_clone()?;
    Ok((hear, tell))
}

impl Wake {
    pub fn new() -> io::Result<Wake> {
        let (hear, tell) = bell()?;
        hear.set_nonblocking(true)?;
        Ok(Wake { hear, done: Arc::new(Done { ids: Mutex::new(Vec::new()), tell: Mutex::new(tell) }) })
    }

    /// The work that has ended since the last time, in the order it ended.
    pub fn ended(&self) -> Vec<u64> {
        let mut drained = [0u8; 64];
        #[cfg(unix)]
        while matches!(io::Read::read(&mut &self.hear, &mut drained), Ok(n) if n > 0) {}
        #[cfg(windows)]
        while self.hear.recv(&mut drained).is_ok() {}
        std::mem::take(&mut *self.done.ids.lock().unwrap_or_else(|poisoned| poisoned.into_inner()))
    }
}

impl Done {
    /// Work `id` has ended: the scheduler hears of it.
    pub fn tell(&self, id: u64) {
        self.ids.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).push(id);
        let tell = self.tell.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        #[cfg(unix)]
        let _ = io::Write::write(&mut &*tell, &[1]);
        #[cfg(windows)]
        let _ = tell.send(&[1]);
    }
}

#[cfg(unix)]
#[repr(C)]
struct PollFd {
    fd: RawFd,
    events: i16,
    revents: i16,
}

#[cfg(unix)]
const POLLIN: i16 = 0x1;
#[cfg(unix)]
const POLLOUT: i16 = 0x4;
#[cfg(target_os = "linux")]
const POLLRDHUP: i16 = 0x2000;
#[cfg(unix)]
const POLLERR: i16 = 0x8;
#[cfg(unix)]
const POLLHUP: i16 = 0x10;
#[cfg(unix)]
const POLLNVAL: i16 = 0x20;

/// Whether a connection that a wait found ready was closed by the other side or broken off. On
/// Linux a wait for `Want::Close` (`told`) said so; otherwise a byte is looked at without being
/// taken, and bytes that wait are no close.
pub fn closed(stream: &TcpStream, told: bool) -> bool {
    if told && cfg!(target_os = "linux") {
        return true;
    }
    match stream.peek(&mut [0u8]) {
        Ok(count) => count == 0,
        Err(error) => error.kind() != io::ErrorKind::WouldBlock && error.kind() != io::ErrorKind::Interrupted,
    }
}

#[cfg(target_os = "linux")]
type Nfds = std::ffi::c_ulong;
#[cfg(all(unix, not(target_os = "linux")))]
type Nfds = std::ffi::c_uint;

#[cfg(unix)]
extern "C" {
    fn poll(fds: *mut PollFd, nfds: Nfds, timeout: std::ffi::c_int) -> std::ffi::c_int;
}

/// What a wait looks for on a socket: bytes to read, room to write, either (a socket a function
/// of C keeps, choice 3939), or the other side's close (choice 3433), which Linux tells of apart
/// from the bytes (`POLLRDHUP`) and the other systems as bytes to read, told apart by `closed`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Want {
    Read,
    Write,
    Either,
    Close,
}

/// Waits until one of the sockets is ready for what is wanted of it, or `limit` has gone by;
/// `None` waits as long as it takes. Gives which are ready. A wait that a signal cut short gives
/// none, and is waited again by the caller. A socket may be there twice, once for each way: one
/// fiber reads a connection that was split and another writes it.
#[cfg(windows)]
pub fn wait(sockets: &[(RawFd, Want)], limit: Option<Duration>) -> Vec<bool> {
    crate::sys::net::wait(sockets, limit)
}

#[cfg(unix)]
pub fn wait(sockets: &[(RawFd, Want)], limit: Option<Duration>) -> Vec<bool> {
    let events = |want: Want| match want {
        Want::Read => POLLIN,
        Want::Write => POLLOUT,
        Want::Either => POLLIN | POLLOUT,
        #[cfg(target_os = "linux")]
        Want::Close => POLLRDHUP,
        #[cfg(not(target_os = "linux"))]
        Want::Close => POLLIN,
    };
    let (once, places) = each_once(sockets, events);
    let mut fds: Vec<PollFd> = once.iter().map(|&(fd, events)| PollFd { fd, events, revents: 0 }).collect();
    let timeout = match limit {
        // Rounded up: a wait that ends a little early would wake to find the timer not due.
        Some(limit) => limit.as_nanos().div_ceil(1_000_000).min(i32::MAX as u128) as std::ffi::c_int,
        None => -1,
    };
    // SAFETY: `fds` holds `fds.len()` initialised entries, and `poll` writes only `revents`.
    let count = unsafe { poll(fds.as_mut_ptr(), fds.len() as Nfds, timeout) };
    if count <= 0 {
        return vec![false; sockets.len()];
    }
    // A socket that broke is ready for whoever waits for it, each of whom meets the error.
    sockets.iter().zip(places).map(|(&(_, want), at)| fds[at].revents & (events(want) | POLLERR | POLLHUP | POLLNVAL) != 0).collect()
}

/// The sockets of a wait, each once with all that is wanted of it, since macOS does not tell rightly
/// of one that is in a `poll` twice; and the place there of each of `sockets`.
pub(crate) fn each_once(sockets: &[(RawFd, Want)], events: impl Fn(Want) -> i16) -> (Vec<(RawFd, i16)>, Vec<usize>) {
    let mut known = std::collections::HashMap::with_capacity(sockets.len());
    let mut once: Vec<(RawFd, i16)> = Vec::with_capacity(sockets.len());
    let places = sockets
        .iter()
        .map(|&(fd, want)| {
            let at = *known.entry(fd).or_insert_with(|| {
                once.push((fd, 0));
                once.len() - 1
            });
            once[at].1 |= events(want);
            at
        })
        .collect();
    (once, places)
}

/// `System.socketWaitAsync` (choice 3939): how socket `fd`, which a function of C keeps, is ready
/// now for what `wanted` asks (1 to be read, 2 written, 3 either): the same bits, 0 for not yet. To
/// be read is bytes, the other side's close or a failure; to be written is room, or a failure. A
/// number that is not open is the system's error.
#[cfg(unix)]
pub fn ready_now(fd: RawFd, wanted: u8) -> io::Result<u8> {
    let events = if wanted & 1 != 0 { POLLIN } else { 0 } | if wanted & 2 != 0 { POLLOUT } else { 0 };
    let mut fds = [PollFd { fd, events, revents: 0 }];
    loop {
        // SAFETY: `fds` holds one initialised entry, and `poll` writes only `revents`.
        let count = unsafe { poll(fds.as_mut_ptr(), 1, 0) };
        if count >= 0 {
            break;
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
    let got = fds[0].revents;
    if got & POLLNVAL != 0 {
        return Err(io::Error::from_raw_os_error(9));
    }
    #[cfg(target_os = "linux")]
    let read = POLLIN | POLLRDHUP | POLLHUP | POLLERR;
    #[cfg(not(target_os = "linux"))]
    let read = POLLIN | POLLHUP | POLLERR;
    let bits = if got & read != 0 { 1 } else { 0 } | if got & (POLLOUT | POLLHUP | POLLERR) != 0 { 2 } else { 0 };
    Ok(bits & wanted)
}

#[cfg(windows)]
pub fn ready_now(fd: RawFd, wanted: u8) -> io::Result<u8> {
    crate::sys::net::ready_now(fd, wanted)
}

/// The descriptor a wait looks at.
#[cfg(unix)]
pub fn fd_of<T: AsRawFd>(socket: &T) -> RawFd {
    socket.as_raw_fd()
}

#[cfg(windows)]
pub fn fd_of<T: AsRawSocket>(socket: &T) -> RawFd {
    crate::sys::net::number_of(socket)
}
