//! What a client of `cw_platform::http` offers in its TLS ClientHello, read off
//! a plain TCP listener on 127.0.0.1. A test binary of its own, so that no
//! `hybrid_tls` installs the process's TLS first: this is what the server's
//! clients offer without it. The listener waits a bounded time, so a client
//! sent elsewhere (an `HTTPS_PROXY` in the environment) fails the test rather
//! than hanging it.

use std::io::Read;
use std::net::TcpListener;
use std::time::{Duration, Instant};

use cw_platform::http::{Client, Make, client};

/// X25519MLKEM768's code in TLS.
const HYBRID: u16 = 0x11ec;

/// How long the listener waits for the client's connection.
const WAIT: Duration = Duration::from_secs(10);

/// The first connection to `listener` within `WAIT`; a panic past it.
fn accepted(listener: TcpListener) -> std::net::TcpStream {
    listener.set_nonblocking(true).unwrap();
    let start = Instant::now();
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(false).unwrap();
                stream.set_read_timeout(Some(WAIT)).unwrap();
                return stream;
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(
                    start.elapsed() < WAIT,
                    "no connection within {WAIT:?}: is a proxy set in the environment?"
                );
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(e) => panic!("{e}"),
        }
    }
}

/// The groups, key shares' groups and versions of the first ClientHello a
/// client sends to `https://<address>/`.
async fn offered(client: Client) -> (Vec<u16>, Vec<u16>, Vec<u16>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("https://{}/", listener.local_addr().unwrap());
    let reader = std::thread::spawn(move || {
        let mut stream = accepted(listener);
        let mut head = [0u8; 5];
        stream.read_exact(&mut head).unwrap();
        let mut hello = vec![0u8; u16::from_be_bytes([head[3], head[4]]) as usize];
        stream.read_exact(&mut hello).unwrap();
        hello
    });
    // No server answers the hello: the request fails, as it should.
    let _ = client.get(url).send().await;
    let hello = match reader.join() {
        Ok(hello) => hello,
        Err(panic) => std::panic::resume_unwind(panic),
    };
    let word = |at: usize| u16::from_be_bytes([hello[at], hello[at + 1]]) as usize;
    let mut at = 4 + 2 + 32;
    at += 1 + hello[at] as usize;
    at += 2 + word(at);
    at += 1 + hello[at] as usize;
    let end = at + 2 + word(at);
    at += 2;
    let (mut groups, mut shares, mut versions) = (vec![], vec![], vec![]);
    while at + 4 <= end {
        let (kind, body) = (word(at), at + 4);
        match kind {
            10 => {
                groups = (0..word(body) / 2)
                    .map(|i| word(body + 2 + 2 * i))
                    .collect()
            }
            43 => {
                versions = (0..hello[body] as usize / 2)
                    .map(|i| word(body + 1 + 2 * i))
                    .collect()
            }
            51 => {
                let mut share = body + 2;
                while share + 4 <= body + 2 + word(body) {
                    shares.push(word(share));
                    share += 4 + word(share + 2);
                }
            }
            _ => {}
        }
        at = body + word(at + 2);
    }
    let codes = |list: Vec<usize>| list.into_iter().map(|c| c as u16).collect();
    (codes(groups), codes(shares), codes(versions))
}

#[tokio::test]
async fn a_client_offers_the_hybrid_exchange_first_and_the_classical_after() {
    let (groups, shares, versions) = offered(client(Make::default()).unwrap()).await;
    assert_eq!(groups.first(), Some(&HYBRID), "{groups:x?}");
    assert!(groups.contains(&0x001d), "X25519 after it: {groups:x?}");
    assert!(shares.contains(&HYBRID), "{shares:x?}");
    assert_eq!(versions, [0x0304, 0x0303], "TLS 1.3 and 1.2");
}
