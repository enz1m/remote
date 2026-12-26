//! Finding out how a computer can be reached.
//!
//! A lookup contacts only the host the user typed, and only on the port they
//! typed or on the usual port of each connection type. It never sends a user
//! name or a password: a server either introduces itself, or answers the
//! opening message its protocol defines before any sign-in.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::num::NonZeroUsize;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use enzui_iced_core::blocking_task::BlockingTaskOwner;

use crate::model::Protocol;

/// How long a whole lookup may take, name resolution included.
const LIMIT: Duration = Duration::from_secs(4);
/// How long one server may take to accept a connection or to answer.
const PATIENCE: Duration = Duration::from_millis(1500);
/// How long a server may take to introduce itself before it is asked.
const GREETING: Duration = Duration::from_millis(500);
/// How often a waiting lookup checks whether it is still wanted.
const TICK: Duration = Duration::from_millis(50);

const WORKERS: NonZeroUsize = NonZeroUsize::new(2).unwrap();
const QUEUE: NonZeroUsize = NonZeroUsize::new(4).unwrap();

/// The connection types a lookup recognizes, best first.
const PREFERENCE: [Protocol; 5] = [
    Protocol::Rdp,
    Protocol::Moonlight,
    Protocol::RustDesk,
    Protocol::Spice,
    Protocol::Vnc,
];

/// An RDP connection request: a TPKT frame holding an X.224 request that
/// offers TLS and network-level authentication.
const RDP_REQUEST: [u8; 19] = [3, 0, 0, 19, 14, 0xe0, 0, 0, 0, 0, 0, 1, 0, 8, 0, 3, 0, 0, 0];

/// A SPICE link message for the main channel with no capabilities.
const SPICE_LINK: [u8; 34] = [
    b'R', b'E', b'D', b'Q', 2, 0, 0, 0, 2, 0, 0, 0, 18, 0, 0, 0, // header
    0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 18, 0, 0, 0,
];

/// A running lookup. Dropping the last handle stops it.
#[derive(Debug)]
pub struct Lookup {
    pub id: uuid::Uuid,
    stop: Arc<AtomicBool>,
}

impl Drop for Lookup {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Look for one of `available` at `host`. The future resolves to the best type
/// that answered, or `None` when nothing recognizable did.
pub fn start(
    host: String,
    port: Option<u16>,
    available: Vec<Protocol>,
) -> (
    Lookup,
    impl Future<Output = Option<Protocol>> + Send + 'static,
) {
    let stop = Arc::new(AtomicBool::new(false));
    let lookup = Lookup {
        id: uuid::Uuid::new_v4(),
        stop: Arc::clone(&stop),
    };
    let job =
        owner().map(|owner| owner.submit_waiting(0, move |_| find(&host, port, &available, &stop)));
    (lookup, async move {
        match job {
            Some(job) => job.await.into_result().ok().flatten(),
            None => None,
        }
    })
}

fn owner() -> Option<&'static BlockingTaskOwner> {
    static OWNER: std::sync::OnceLock<BlockingTaskOwner> = std::sync::OnceLock::new();
    if let Some(started) = OWNER.get() {
        return Some(started);
    }
    let started = BlockingTaskOwner::new("remote-lookup", WORKERS, QUEUE).ok()?;
    let _ = OWNER.set(started);
    OWNER.get()
}

/// Wait for one message, giving up at `deadline` or once `stop` is set.
fn wait<T>(answers: &mpsc::Receiver<T>, deadline: Instant, stop: &AtomicBool) -> Option<T> {
    while !stop.load(Ordering::Relaxed) && Instant::now() < deadline {
        match answers.recv_timeout(TICK) {
            Ok(answer) => return Some(answer),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return None,
        }
    }
    None
}

fn find(
    host: &str,
    port: Option<u16>,
    available: &[Protocol],
    stop: &AtomicBool,
) -> Option<Protocol> {
    let deadline = Instant::now() + LIMIT;
    // Name resolution has no timeout of its own, so it runs on a thread that
    // the lookup can leave behind.
    let (found, addresses) = mpsc::channel();
    let name = host.to_owned();
    std::thread::Builder::new()
        .name("remote-lookup-name".into())
        .spawn(move || {
            let resolved: Vec<SocketAddr> = (name.as_str(), 0)
                .to_socket_addrs()
                .map(|all| all.take(2).collect())
                .unwrap_or_default();
            let _ = found.send(resolved);
        })
        .ok()?;
    let addresses = wait(&addresses, deadline, stop)?;

    let mut wanted: Vec<Protocol> = PREFERENCE
        .into_iter()
        .filter(|protocol| available.contains(protocol))
        .collect();
    // On a single port, listen for a VNC server before asking anything else.
    // Some count abandoned connections and then refuse the computer behind them.
    if port.is_some() && wanted.contains(&Protocol::Vnc) {
        if ask(&[Protocol::Vnc], port, &addresses, deadline, stop).is_some() {
            return Some(Protocol::Vnc);
        }
        wanted.retain(|protocol| *protocol != Protocol::Vnc);
    }
    ask(&wanted, port, &addresses, deadline, stop)
}

/// Ask for every type in `wanted` at once and return the first one, in that
/// order, that answered.
fn ask(
    wanted: &[Protocol],
    port: Option<u16>,
    addresses: &[SocketAddr],
    deadline: Instant,
    stop: &AtomicBool,
) -> Option<Protocol> {
    let (answered, answers) = mpsc::channel();
    for (rank, protocol) in wanted.iter().copied().enumerate() {
        let addresses = addresses.to_vec();
        let answered = answered.clone();
        std::thread::Builder::new()
            .name("remote-lookup-probe".into())
            .spawn(move || {
                let port = port.unwrap_or_else(|| usual_port(protocol));
                let here = addresses.into_iter().any(|mut address| {
                    address.set_port(port);
                    speaks(protocol, address)
                });
                let _ = answered.send((rank, here));
            })
            .ok()?;
    }
    drop(answered);

    let mut results = vec![None; wanted.len()];
    while let Some((rank, here)) = wait(&answers, deadline, stop) {
        results[rank] = Some(here);
        // Settled once nothing better can still answer.
        let best = results.iter().position(|result| *result != Some(false));
        if let Some(best) = best
            && results[best] == Some(true)
        {
            break;
        }
    }
    if stop.load(Ordering::Relaxed) {
        return None;
    }
    let best = results.iter().position(|result| *result == Some(true))?;
    wanted.get(best).copied()
}

/// Where a type is looked for when the address names no port.
fn usual_port(protocol: Protocol) -> u16 {
    match protocol {
        // The plain information page. The default port is its encrypted twin.
        Protocol::Moonlight => 47989,
        other => other.default_port(),
    }
}

/// Whether the server at `address` speaks `protocol`.
fn speaks(protocol: Protocol, address: SocketAddr) -> bool {
    let Ok(mut stream) = TcpStream::connect_timeout(&address, PATIENCE) else {
        return false;
    };
    let _ = stream.set_write_timeout(Some(PATIENCE));
    let (request, reply): (&[u8], &[u8]) = match protocol {
        Protocol::Vnc => (b"", b"RFB "),
        Protocol::Rdp => (&RDP_REQUEST, &[3, 0]),
        Protocol::Spice => (&SPICE_LINK, b"REDQ"),
        Protocol::Moonlight => (b"GET /serverinfo HTTP/1.0\r\n\r\n", b"HTTP/"),
        // A RustDesk peer waits for a signed exchange, so an open door on its
        // own port is all there is to see.
        Protocol::RustDesk => return address.port() == Protocol::RustDesk.default_port(),
        Protocol::Ssh => return false,
    };
    if !request.is_empty() {
        // A server that speaks first is not the one being asked for.
        let _ = stream.set_read_timeout(Some(GREETING));
        let mut first = [0u8; 1];
        if stream.peek(&mut first).is_ok() || stream.write_all(request).is_err() {
            return false;
        }
    }
    let _ = stream.set_read_timeout(Some(PATIENCE));
    let mut start = vec![0u8; reply.len()];
    if stream.read_exact(&mut start).is_err() || start != reply {
        return false;
    }
    if protocol != Protocol::Moonlight {
        return true;
    }
    // Any web server answers HTTP; only a streaming host names its app version.
    let mut page = String::new();
    let _ = stream.take(16 * 1024).read_to_string(&mut page);
    page.contains("<appversion>")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn a_silent_server_is_recognized_only_by_its_own_answer() {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = server.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for stream in server.incoming() {
                let mut stream = stream.unwrap();
                let mut asked = [0u8; 4];
                if stream.read_exact(&mut asked).is_ok() && asked == RDP_REQUEST[..4] {
                    let _ = stream.write_all(&[3, 0, 0, 19]);
                }
            }
        });
        let everything = Protocol::all();
        let running = AtomicBool::new(false);
        assert_eq!(
            find("127.0.0.1", Some(port), everything, &running),
            Some(Protocol::Rdp)
        );
        assert_eq!(
            find("127.0.0.1", Some(port), &[Protocol::Vnc], &running),
            None
        );
    }
}
