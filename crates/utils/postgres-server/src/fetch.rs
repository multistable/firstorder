// SPDX-License-Identifier: Apache-2.0
//! The one request that this crate makes: for an archive, with nothing of the person's or of the machine's in it.

use std::io::Read as _;
use std::sync::Arc;
use std::time::Duration;

use rustls::crypto::CryptoProvider;
use ureq::Agent;
use ureq::tls::{Certificate, RootCerts, TlsConfig};

/// The longest that a connection may take to open, and the longest that an answer may stand still. An archive as a whole has no bound, since a slow line takes minutes.
const STILL: Duration = Duration::from_secs(30);

/// What an archive is fetched over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Over {
    /// HTTPS alone, at the address and wherever its answer leads, by the proxy that the environment names, if it names one.
    Https,
    /// Plain HTTP, by no proxy: a test's own host, on the loopback address.
    #[cfg(feature = "testing")]
    PlainHttp,
}

/// Returns what `address` answers, whole, or its first `size` bytes and one more where it is longer, so that no host fills the memory.
///
/// # Errors
///
/// What the client of HTTP says, where nothing answers, where the answer is a failure, and where it ends before the end that it gave.
pub(crate) fn fetch(address: &str, over: Over, size: u64) -> Result<Vec<u8>, String> {
    let mut answer = agent(over)
        .get(address)
        .call()
        .map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    answer
        .body_mut()
        .as_reader()
        .take(size.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    Ok(bytes)
}

/// Returns the client of HTTP that asks over `over`.
fn agent(over: Over) -> Agent {
    let config = Agent::config_builder()
        .timeout_connect(Some(STILL))
        .timeout_per_read(Some(STILL));
    match over {
        Over::Https => config.https_only(true).tls_config(tls()).build(),
        #[cfg(feature = "testing")]
        Over::PlainHttp => config.proxy(None).build(),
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
