//! The HTTP client, reqwest, which no other module names (`tools/check.sh`
//! holds it): every client the server asks the network with is made here, by
//! `client` from a `Make`, which says only what differs from the defaults (time
//! limits, user agent, redirects, a `Lookup` past a check, which also keeps it
//! from a proxy); an answer made here is built by `ResponseBuilder`. `public`
//! is the one check of what is on the open internet. Every client drops an
//! unused connection before its server would (`IDLE`); a test's stand-in server
//! is asked a public address at `stand_in_address`.
//! TLS is rustls with aws-lc-rs, which this module alone names: X25519MLKEM768
//! offered first, the classical groups after, TLS 1.2 and 1.3, the system's
//! roots; `hybrid_tls` makes it the whole process's, Tauri's updater's too.
//! The roots' verifier is made at a client's first connection (`Deferred`):
//! on a Linux system without CA certificates making it fails, and the server,
//! which makes its clients at start, must still start; the failure is then
//! each HTTPS request's, with its text.

use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use reqwest::redirect::Policy;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::CryptoProvider;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};

pub use ::http::response::Builder as ResponseBuilder;
pub use reqwest::header;
pub use reqwest::{
    Body, Client, Error, Method, Request, RequestBuilder, Response, Result, StatusCode, Url,
};

/// A failure a client's own check gives, as the client carries it.
pub type Refusal = Box<dyn std::error::Error + Send + Sync>;

/// How a client is made; what is left out is the client's default.
#[derive(Default)]
pub struct Make {
    /// To reach a server.
    pub connect: Option<Duration>,
    /// Between two reads of an answer.
    pub silence: Option<Duration>,
    /// For the whole of a request and its answer.
    pub whole: Option<Duration>,
    pub agent: Option<&'static str>,
    pub redirects: Redirects,
    pub lookup: Option<Lookup>,
}

/// How a client follows redirects.
#[derive(Default)]
pub enum Redirects {
    /// As the client does by default.
    #[default]
    Followed,
    /// Not at all: a redirect is the answer.
    None,
    /// At most `most` in a row, each only to an address `open` lets through;
    /// another is refused by `refused`.
    Checked {
        most: usize,
        open: fn(&Url) -> bool,
        refused: fn() -> Refusal,
    },
}

/// Names are looked up as the system does, and only the addresses `keep`
/// lets through are asked; where none is, `none` is the failure.
#[derive(Clone, Copy)]
pub struct Lookup {
    pub keep: fn(IpAddr) -> bool,
    pub none: fn() -> Refusal,
}

/// Whether `ip` is out on the open internet, the one check of the clients that
/// keep off this computer and the home network (the web tool, the search for a
/// provider's API): not this machine, a private or a link's own network, nor
/// any other range set aside. An IPv4 address written as IPv6 or reached
/// through NAT64 is judged as itself; else IPv6 only from what is given out
/// for the internet at large (2000::/3), less what of it is set aside: for
/// protocols of their own, among them Teredo, which carries an IPv4 address
/// inside (2001::/23), for 6to4, which does too (2002::/16), and for examples
/// (2001:db8::/32, 3fff::/20).
pub fn public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            let [a, b, c, _] = ip.octets();
            let set_aside = a == 0
                || (a == 100 && (64..128).contains(&b))
                || (a == 192 && b == 0 && c == 0)
                || (a == 198 && (18..20).contains(&b))
                || a >= 240;
            !(set_aside
                || ip.is_loopback()
                || ip.is_private()
                || ip.is_link_local()
                || ip.is_documentation()
                || ip.is_multicast())
        }
        IpAddr::V6(ip) => {
            let parts = ip.segments();
            if let Some(inner) = ip.to_ipv4_mapped() {
                return public(inner.into());
            }
            if parts[..6] == [0x64, 0xff9b, 0, 0, 0, 0] {
                let [.., high, low] = parts;
                let inner = (u32::from(high) << 16) | u32::from(low);
                return public(IpAddr::V4(inner.into()));
            }
            let [first, second, ..] = parts;
            let set_aside = match first {
                0x2001 => second < 0x200 || second == 0xdb8,
                0x2002 => true,
                0x3fff => second < 0x1000,
                _ => false,
            };
            first & 0xe000 == 0x2000 && !set_aside
        }
    }
}

/// The longest a client keeps an unused connection: under the 5 s after
/// which llama.cpp's server and Node's close one, so a request never goes out
/// on a connection its server is closing ("forcibly closed", os error 10054).
const IDLE: Duration = Duration::from_secs(4);

/// Makes aws-lc-rs, X25519MLKEM768 first and the classical groups after, the
/// TLS of every client the process makes from now on, the ones of libraries
/// too (Tauri's updater would else take ring, which offers no post-quantum
/// group). Called first thing at start; the server's own clients take the same
/// without it. Where another was made the process's TLS first, it stays, and
/// that is logged.
pub fn hybrid_tls() {
    if rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .is_err()
    {
        tracing::warn!(
            "another TLS provider was installed first; the hybrid key exchange may be missing"
        );
    }
}

/// A client made as `make` says.
pub fn client(make: Make) -> Result<Client> {
    let mut builder = Client::builder().pool_idle_timeout(IDLE);
    match tls(platform_verifier) {
        Ok(tls) => builder = builder.tls_backend_preconfigured(tls),
        // reqwest's own TLS then fails the same way, and `build` returns it.
        Err(failure) => tracing::warn!(%failure, "the client's TLS was not made"),
    }
    if let Some(connect) = make.connect {
        builder = builder.connect_timeout(connect);
    }
    if let Some(silence) = make.silence {
        builder = builder.read_timeout(silence);
    }
    if let Some(whole) = make.whole {
        builder = builder.timeout(whole);
    }
    if let Some(agent) = make.agent {
        builder = builder.user_agent(agent);
    }
    builder = match make.redirects {
        Redirects::Followed => builder,
        Redirects::None => builder.redirect(Policy::none()),
        Redirects::Checked {
            most,
            open,
            refused,
        } => builder.redirect(Policy::custom(move |attempt| {
            if attempt.previous().len() > most {
                attempt.error("too many redirects")
            } else if !open(attempt.url()) {
                attempt.error(refused())
            } else {
                attempt.follow()
            }
        })),
    };
    if let Some(lookup) = make.lookup {
        builder = builder
            .no_proxy()
            .dns_resolver(std::sync::Arc::new(Checked(lookup)));
    }
    builder.build()
}

/// Makes a verifier of a client's server certificates.
type MakeVerifier =
    fn(Arc<CryptoProvider>) -> std::result::Result<Arc<dyn ServerCertVerifier>, rustls::Error>;

/// The system's roots, as rustls-platform-verifier reads them.
fn platform_verifier(
    provider: Arc<CryptoProvider>,
) -> std::result::Result<Arc<dyn ServerCertVerifier>, rustls::Error> {
    Ok(Arc::new(rustls_platform_verifier::Verifier::new(provider)?))
}

/// A client's TLS as reqwest makes it for a client made as `client` makes
/// one (the process's provider, else aws-lc-rs; TLS 1.2 and 1.3; HTTP/1.1
/// offered, as reqwest's HTTP/2 is not built), but its verifier `Deferred`.
fn tls(make: MakeVerifier) -> std::result::Result<rustls::ClientConfig, rustls::Error> {
    let provider = CryptoProvider::get_default()
        .cloned()
        .unwrap_or_else(|| Arc::new(rustls::crypto::aws_lc_rs::default_provider()));
    let mut tls = rustls::ClientConfig::builder_with_provider(provider.clone())
        .with_protocol_versions(rustls::ALL_VERSIONS)?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(Deferred {
            provider,
            make,
            made: OnceLock::new(),
        }))
        .with_no_client_auth();
    tls.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(tls)
}

/// A verifier made by `make` when first needed and asked everything from then
/// on; where making it fails, the connection fails with its error, and the
/// next connection tries again (certificates installed meanwhile count).
#[derive(Debug)]
struct Deferred {
    provider: Arc<CryptoProvider>,
    make: MakeVerifier,
    made: OnceLock<Arc<dyn ServerCertVerifier>>,
}

impl Deferred {
    fn verifier(&self) -> std::result::Result<&Arc<dyn ServerCertVerifier>, rustls::Error> {
        if let Some(made) = self.made.get() {
            return Ok(made);
        }
        let made = (self.make)(self.provider.clone())?;
        Ok(self.made.get_or_init(|| made))
    }
}

impl ServerCertVerifier for Deferred {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> std::result::Result<ServerCertVerified, rustls::Error> {
        self.verifier()?.verify_server_cert(
            end_entity,
            intermediates,
            server_name,
            ocsp_response,
            now,
        )
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        self.verifier()?.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        self.verifier()?.verify_tls13_signature(message, cert, dss)
    }

    /// The made verifier's; before one can be made, the provider's, which is
    /// what the platform's verifier answers too.
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        match self.verifier() {
            Ok(made) => made.supported_verify_schemes(),
            Err(_) => self
                .provider
                .signature_verification_algorithms
                .supported_schemes(),
        }
    }
}

/// The addresses `host` leads to that `keep` lets through, as the system
/// looks them up.
pub async fn addresses(host: &str, keep: fn(IpAddr) -> bool) -> std::io::Result<Vec<SocketAddr>> {
    Ok(tokio::net::lookup_host((host, 0))
        .await?
        .filter(|address| keep(address.ip()))
        .collect())
}

/// `address` (`https://host/path`, or `http://`) as a test's stand-in server
/// at `at` is asked it: `<at>/host/path`, so that no test asks the real host.
pub fn stand_in_address(at: &str, address: &str) -> String {
    let at = at.trim_end_matches('/');
    let unschemed = address.split_once("://").map_or(address, |(_, rest)| rest);
    format!("{at}/{unschemed}")
}

/// How long a `Retry-After` header's `value` asks to wait, counted from `now`: whole seconds, or an HTTP date
/// (`Wed, 21 Oct 2015 07:28:00 GMT`; one past is no wait). Anything else is none.
pub fn retry_after(value: &str, now: chrono::DateTime<chrono::Utc>) -> Option<Duration> {
    let value = value.trim();
    if let Ok(seconds) = value.parse::<u64>() {
        return Some(Duration::from_secs(seconds));
    }
    let date = chrono::DateTime::parse_from_rfc2822(value).ok()?;
    Some((date.to_utc() - now).to_std().unwrap_or(Duration::ZERO))
}

/// How long the `Retry-After` of `headers` asks to wait, from now (`retry_after`); none where it is missing or unreadable.
pub fn retry_after_of(headers: &header::HeaderMap) -> Option<Duration> {
    let value = headers.get(header::RETRY_AFTER)?.to_str().ok()?;
    retry_after(value, chrono::Utc::now())
}

/// Looks names up past a `Lookup`.
struct Checked(Lookup);

impl Resolve for Checked {
    fn resolve(&self, name: Name) -> Resolving {
        let Lookup { keep, none } = self.0;
        Box::pin(async move {
            let found = addresses(name.as_str(), keep).await?;
            if found.is_empty() {
                return Err(none());
            }
            Ok(Box::new(found.into_iter()) as Addrs)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn retry_after_reads_seconds_or_a_date_and_nothing_else() {
        let now = chrono::DateTime::parse_from_rfc2822("Wed, 21 Oct 2015 07:28:00 GMT")
            .unwrap()
            .to_utc();
        let at = |value| retry_after(value, now);
        assert_eq!(at("30"), Some(Duration::from_secs(30)));
        assert_eq!(at(" 5 "), Some(Duration::from_secs(5)));
        assert_eq!(
            at("Wed, 21 Oct 2015 07:29:10 GMT"),
            Some(Duration::from_secs(70))
        );
        assert_eq!(at("Wed, 21 Oct 2015 07:00:00 GMT"), Some(Duration::ZERO));
        for none in ["", "soon", "-3", "1.5", "30s"] {
            assert_eq!(at(none), None, "{none}");
        }
    }

    /// A server keeping each connection open, counting the connections it took.
    fn counting() -> (String, Arc<AtomicUsize>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        let taken = Arc::new(AtomicUsize::new(0));
        let count = taken.clone();
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                count.fetch_add(1, Ordering::SeqCst);
                std::thread::spawn(move || {
                    let mut buffer = [0u8; 4096];
                    while matches!(stream.read(&mut buffer), Ok(read) if read > 0) {
                        let answer = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok";
                        if stream.write_all(answer).is_err() {
                            break;
                        }
                    }
                });
            }
        });
        (url, taken)
    }

    #[tokio::test]
    async fn a_connection_idle_as_long_as_a_server_keeps_one_is_not_used_again() {
        let (url, taken) = counting();
        let client = client(Make::default()).unwrap();
        client.get(&url).send().await.unwrap().text().await.unwrap();
        tokio::time::sleep(IDLE + Duration::from_millis(500)).await;
        client.get(&url).send().await.unwrap().text().await.unwrap();
        assert_eq!(taken.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn the_process_tls_after_hybrid_tls_offers_the_hybrid_exchange_first() {
        hybrid_tls();
        let installed = rustls::crypto::CryptoProvider::get_default().unwrap();
        assert_eq!(
            installed.kx_groups[0].name(),
            rustls::NamedGroup::X25519MLKEM768
        );
    }

    /// What the platform's verifier says on Linux without CA certificates.
    const NO_ROOTS: &str = "No CA certificates were loaded from the system";

    static TRIED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

    /// Fails as a system without CA certificates the first time, then makes
    /// the platform's verifier.
    fn roots_later(
        provider: Arc<CryptoProvider>,
    ) -> std::result::Result<Arc<dyn ServerCertVerifier>, rustls::Error> {
        if TRIED.swap(true, Ordering::SeqCst) {
            platform_verifier(provider)
        } else {
            Err(rustls::Error::General(NO_ROOTS.into()))
        }
    }

    #[test]
    fn a_verifier_not_made_fails_the_connection_with_why_and_is_made_at_the_next() {
        let deferred = Deferred {
            provider: Arc::new(rustls::crypto::aws_lc_rs::default_provider()),
            make: roots_later,
            made: OnceLock::new(),
        };
        let name = ServerName::try_from("example.org").unwrap();
        let verify = || {
            deferred.verify_server_cert(
                &CertificateDer::from(vec![]),
                &[],
                &name,
                &[],
                UnixTime::now(),
            )
        };
        assert_eq!(
            verify().unwrap_err(),
            rustls::Error::General(NO_ROOTS.into())
        );
        assert!(verify().is_err_and(|later| later != rustls::Error::General(NO_ROOTS.into())));
        assert!(deferred.made.get().is_some());
    }

    #[test]
    fn an_address_keeps_its_host_path_and_query_under_the_stand_in() {
        assert_eq!(
            stand_in_address("http://a/", "http://b.org/p?q=1"),
            "http://a/b.org/p?q=1"
        );
    }
}
