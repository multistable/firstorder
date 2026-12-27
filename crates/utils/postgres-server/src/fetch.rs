// SPDX-License-Identifier: Apache-2.0
//! The one request that this crate makes: for an archive, with nothing of the person's or of the machine's in it.

use std::io::{ErrorKind, Read as _};
use std::sync::Arc;
use std::time::Duration;

use rustls::crypto::CryptoProvider;
use tracing::Span;
use ureq::Agent;
#[cfg(feature = "testing")]
use ureq::Proxy;
use ureq::http::Uri;
use ureq::tls::{Certificate, RootCerts, TlsConfig};

/// The longest that a connection may take to open, and the longest that an answer may stand still. An archive as a whole has no bound, since a slow line takes minutes.
const STILL: Duration = Duration::from_secs(30);

/// What an archive is fetched over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Over {
    /// HTTPS alone, at the address and wherever its answer leads, by the proxy that the environment names, if it names one whose address reads as one.
    Https,
    /// The same, by a proxy of a test's own in place of the environment's.
    #[cfg(feature = "testing")]
    HttpsBy(Proxy),
    /// Plain HTTP, by no proxy: a test's own host, on the loopback address.
    #[cfg(feature = "testing")]
    PlainHttp,
    /// Plain HTTP, by a proxy of a test's own.
    #[cfg(feature = "testing")]
    PlainHttpBy(Proxy),
}

/// Returns what `address` answers, whole, or its first `size` bytes and one more where it is longer, so that no host fills the memory. The asking is one span, [`span`], to the last byte that is read, wherever the answer leads.
///
/// # Errors
///
/// Why, as [`why`] says it, where nothing answers, where the answer is a failure, and where it ends before the end that it gave.
pub(crate) fn fetch(address: &str, over: &Over, size: u64) -> Result<Vec<u8>, String> {
    let span = span(address);
    span.in_scope(|| asked(address, over, size, &span))
        .map_err(|error| {
            if let ureq::Error::StatusCode(status) = error {
                span.record("http.response.status_code", status);
                span.record("error.type", status.to_string());
            } else {
                span.record("error.type", "unreachable");
            }
            why(&error)
        })
}

/// Returns what `address` answers, as [`fetch`] does, and records on `span` the status of an answer that is no failure.
fn asked(address: &str, over: &Over, size: u64, span: &Span) -> Result<Vec<u8>, ureq::Error> {
    let mut answer = agent(over).get(address).call()?;
    span.record("http.response.status_code", answer.status().as_u16());
    let mut bytes = Vec::new();
    answer
        .body_mut()
        .as_reader()
        .take(size.saturating_add(1))
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Returns the span of the request for `address`, this crate's one call outward: named, and its fields named, as OpenTelemetry's semantic conventions name those of a client of HTTP. It names the host of `address`, which is public, and never the proxy on the way to it, whose address may hold a name and a password. The answer's status and the failure's type are recorded on it once known, the type as the status where that is a failure, and as `unreachable` where no whole answer came; neither holds words of the library's.
///
/// It is opened at `debug`, since a call outward is detail that an operator asks for, and a log line at `info` or above names what happened by an `event`.
fn span(address: &str) -> Span {
    let asked = address.parse::<Uri>().unwrap_or_default();
    let port = asked.port_u16().or(match asked.scheme_str() {
        Some("https") => Some(443),
        Some("http") => Some(80),
        _ => None,
    });
    tracing::debug_span!(
        "GET",
        "http.request.method" = "GET",
        "server.address" = asked.host(),
        "server.port" = port,
        "http.response.status_code" = tracing::field::Empty,
        "error.type" = tracing::field::Empty,
    )
}

/// Returns why a request failed, in this crate's own words and with none of `error`'s. The address of a proxy may hold a name and a password, and an error of the library's may hold a part of that address, as where a proxy's certificate is for another host; so no text of the library's is passed on, whatever it holds today.
fn why(error: &ureq::Error) -> String {
    let words = match error {
        ureq::Error::StatusCode(status) => {
            return format!("it was answered with the status {status}");
        }
        ureq::Error::Io(under) if matches!(under.get_ref(), Some(cause) if cause.is::<rustls::Error>()) => {
            NO_TLS
        }
        // A kind is a word of the standard library's own, and holds nothing of the connection's.
        ureq::Error::Io(under) if TELLING.contains(&under.kind()) => {
            return format!("the connection failed ({})", under.kind());
        }
        ureq::Error::Io(_) => {
            "no connection was made, as where the name of its host, or of the proxy that the environment names, is not found, or where that proxy opens no way to it"
        }
        ureq::Error::Tls(_)
        | ureq::Error::Pem(_)
        | ureq::Error::Rustls(_)
        | ureq::Error::TlsRequired => NO_TLS,
        ureq::Error::Timeout(_) => {
            "nothing was heard in the time that a connection may stand still"
        }
        ureq::Error::HostNotFound | ureq::Error::ConnectionFailed => "no host was reached",
        ureq::Error::ConnectProxyFailed(_) => {
            "the proxy that the environment names opened no way to it"
        }
        ureq::Error::RequireHttpsOnly(_) => {
            "it, or an address that it leads to, is not one of HTTPS"
        }
        ureq::Error::TooManyRedirects | ureq::Error::RedirectFailed => {
            "its host led from address to address without an end"
        }
        ureq::Error::Protocol(_)
        | ureq::Error::LargeResponseHeader(_, _)
        | ureq::Error::BodyStalled => "what answered does not speak HTTP as a host does",
        ureq::Error::Http(_)
        | ureq::Error::BadUri(_)
        | ureq::Error::InvalidProxyUrl
        | ureq::Error::BodyExceedsLimit(_)
        | ureq::Error::Other(_) => "the request could not be made",
        // What the library adds later, and this match does not name yet.
        _ => "the library of HTTP failed in a way that this program does not know",
    };
    words.to_owned()
}

/// The kinds of failure of a connection whose word tells a person what happened. The others tell nothing: a name that is not found is an "uncategorized error", and a proxy of SOCKS that refuses is an "other error".
const TELLING: [ErrorKind; 12] = [
    ErrorKind::AddrNotAvailable,
    ErrorKind::BrokenPipe,
    ErrorKind::ConnectionAborted,
    ErrorKind::ConnectionRefused,
    ErrorKind::ConnectionReset,
    ErrorKind::HostUnreachable,
    ErrorKind::InvalidData,
    ErrorKind::NetworkDown,
    ErrorKind::NetworkUnreachable,
    ErrorKind::PermissionDenied,
    ErrorKind::TimedOut,
    ErrorKind::UnexpectedEof,
];

/// Why a connection over HTTPS did not stand.
const NO_TLS: &str =
    "what answered does not speak HTTPS, or showed a certificate that this machine does not trust";

/// Returns the client of HTTP that asks over `over`.
fn agent(over: &Over) -> Agent {
    let config = Agent::config_builder()
        .timeout_connect(Some(STILL))
        .timeout_per_read(Some(STILL));
    match over {
        Over::Https => config.https_only(true).tls_config(tls()).build(),
        #[cfg(feature = "testing")]
        Over::HttpsBy(proxy) => config
            .https_only(true)
            .tls_config(tls())
            .proxy(Some(proxy.clone()))
            .build(),
        #[cfg(feature = "testing")]
        Over::PlainHttp => config.proxy(None).build(),
        #[cfg(feature = "testing")]
        Over::PlainHttpBy(proxy) => config.proxy(Some(proxy.clone())).build(),
    }
    .into()
}

/// Returns how HTTPS is spoken: trusting the authorities that the machine trusts, so that a person's own is trusted here too.
fn tls() -> TlsConfig {
    let trusted: Vec<Certificate<'static>> = rustls_native_certs::load_native_certs()
        .certs
        .iter()
        .map(|authority| Certificate::from_der(authority).to_owned())
        .collect();
    TlsConfig::builder()
        .unversioned_rustls_crypto_provider(Arc::new(crypto()))
        .root_certs(RootCerts::new_with_certs(&trusted))
        .build()
}

/// Returns the crypto library that HTTPS is spoken with.
#[expect(
    deprecated,
    reason = "the library calls its `ring` provider deprecated for having no post-quantum key exchange; `ring` is the build's one crypto library, and an archive is public"
)]
fn crypto() -> CryptoProvider {
    rustls::crypto::ring::default_provider()
}
