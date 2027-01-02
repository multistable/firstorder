// SPDX-License-Identifier: Apache-2.0
//! How a server is called over TLS: whose word on its certificate is taken, and why what answered was not believed to be the server.

use std::fmt::{self, Display, Formatter};
use std::io;
use std::sync::Arc;

use rustls::crypto::CryptoProvider;
use ureq::tls::{Certificate, RootCerts, TlsConfig};
use ureq::unversioned::transport::{ConnectionDetails, Connector, DefaultConnector};
use wire::Code;

use crate::call::Stop;

/// Why an address of TLS is never this program's own server itself, as a fix says it, with no full stop.
pub(crate) const BEFORE_IT: &str = "This program's own server speaks plain HTTP alone, so TLS is ended before it, by a proxy or a cluster's way in";

/// The authorities whose word on a server's certificate is taken.
pub(crate) enum Roots {
    /// Those that the machine trusts, in its own store; or, where the environment sets `SSL_CERT_FILE` or `SSL_CERT_DIR`, those that these name, in the place of the store and not beside it.
    Machine,
    /// The one of a test's own, whose certificate this is, as DER.
    #[cfg(feature = "testing")]
    One(Vec<u8>),
}

/// Returns how TLS is spoken: by the build's one crypto library, with a server whose certificate one of `roots` vouches for, for the name that is called. Nothing turns that check off.
///
/// # Errors
///
/// `usage` where the machine names no authority, since no server could then be believed.
pub(crate) fn settings(roots: &Roots) -> Result<TlsConfig, Box<Stop>> {
    let trusted = match roots {
        Roots::Machine => machines()?,
        #[cfg(feature = "testing")]
        Roots::One(root) => vec![Certificate::from_der(root).to_owned()],
    };
    Ok(TlsConfig::builder()
        .unversioned_rustls_crypto_provider(Arc::new(crypto()))
        .root_certs(RootCerts::new_with_certs(&trusted))
        .build())
}

/// Returns the authorities that the machine trusts, those that could be read where not all could be; or, where there is none, why, in the words of the library that reads them.
fn machines() -> Result<Vec<Certificate<'static>>, Box<Stop>> {
    let read = rustls_native_certs::load_native_certs();
    if read.certs.is_empty() {
        let why: Vec<String> = read.errors.iter().map(ToString::to_string).collect();
        return Err(Box::new(rootless(&why)));
    }
    let trusted = read.certs.iter();
    Ok(trusted
        .map(|authority| Certificate::from_der(authority).to_owned())
        .collect())
}

/// Returns the refusal of a call over TLS on a machine where no authority was found, for each reason of `why`.
fn rootless(why: &[String]) -> Stop {
    let why = if why.is_empty() {
        String::new()
    } else {
        format!(": {}", why.join("; "))
    };
    Stop::new(
        Code::Usage,
        &format!(
            "No authority that this machine trusts was found, so it can believe no server over TLS, and nothing was sent{why}."
        ),
        "Where `SSL_CERT_FILE` is set, it stands in the place of the machine's own store: have it name a file that is there and holds certificates of authorities, as PEM, or unset it. Where it is not, install the system's certificates of authorities, as its package `ca-certificates` does, or name a file of them in it. Then make the call again.",
    )
}

/// Returns the crypto library that TLS is spoken with.
#[expect(
    deprecated,
    reason = "the library calls its `ring` provider deprecated for having no post-quantum key exchange; `ring` is the build's one crypto library"
)]
fn crypto() -> CryptoProvider {
    rustls::crypto::ring::default_provider()
}

/// The library's own connector, with a failed handshake read as [`Unbelieved`] where it says so, and handed on as that. It is read here and nowhere else, since a connection that stands is one to a server that was believed: what breaks it after that, a record that is no TLS among them, breaks a call that the server may have heard.
#[derive(Debug, Default)]
pub(crate) struct Believing(DefaultConnector);

impl Connector for Believing {
    type Out = <DefaultConnector as Connector>::Out;

    fn connect(
        &self,
        details: &ConnectionDetails<'_>,
        chained: Option<()>,
    ) -> Result<Option<Self::Out>, ureq::Error> {
        self.0
            .connect(details, chained)
            .map_err(|failed| match Unbelieved::read(&failed) {
                Some(why) => ureq::Error::Other(Box::new(why)),
                None => failed,
            })
    }
}

/// Returns the failure of the library of TLS that `error` holds, where it holds one.
fn under(error: &ureq::Error) -> Option<&rustls::Error> {
    let ureq::Error::Io(under) = error else {
        return None;
    };
    under.get_ref()?.downcast_ref()
}

/// Returns whether the server ended the call that `error` ended for asking for a certificate of its caller's own, which this program has none of: by the alert 116.
///
/// It says nothing of whether the server is believed. In version 1.3 of TLS the handshake is done for the program, and its call sent, before the server has read that no certificate came, so this is asked of a failure whenever it came. The alert ends the server's own half of the handshake, so the server took no call; and the same call meets it again. A connection that is lost before the alert is read leaves the server `away`.
pub(crate) fn asks_for_ours(error: &ureq::Error) -> bool {
    matches!(
        under(error),
        Some(rustls::Error::AlertReceived(
            rustls::AlertDescription::CertificateRequired
        ))
    )
}

/// Returns what the client says where [`asks_for_ours`]: of the server at `url`, the address that `whence` holds, and what to do.
pub(crate) fn uncertified(url: &str, whence: &str) -> Stop {
    Stop::new(
        Code::Usage,
        &format!(
            "What answered at `{url}`, the address that {whence} holds, asks its callers for a certificate of their own, which this program has none of, so it took no call."
        ),
        &format!(
            "Give {whence} an address at which the server asks for no certificate of its callers, or have it ask for none at this one: this program shows a server its token alone."
        ),
    )
}

/// Why what answered over TLS is not believed to be the server, so that no call was sent to it. The same call meets each of these again until something is mended, the server, its address or the machine, by a person or, as a clock is set right, by nobody's hand. So each is `usage`, and ends a pool's runner, which finds as it starts again whether it passed.
///
/// Whatever else fails over TLS says nothing of who answered, and the same call may find the server a moment later, so it is no case of these and stays `away`: a connection that ends within the handshake, a handshake that takes longer than the call may, and every alert but the three of [`Unspoken`](Self::Unspoken) and the one of [`Name`](Self::Name), by one of which a server that is not well, or that is starting, may answer. One more is no case of these either: that a server asks its caller for a certificate of its own, which says nothing of whether the server is believed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unbelieved {
    /// No authority whose word is taken vouches for the certificate.
    Authority,
    /// The certificate is for other names than the one that was called, or the server said itself, by the alert 112, that it holds none for that one: why, in the library's words, which say the names that the certificate holds, its alternative names alone.
    Name(String),
    /// The certificate is past its last day, or before its first, by this machine's clock.
    Date,
    /// The certificate is refused for another reason, or there is none: why, in the library's words.
    Certificate(String),
    /// What answered speaks no TLS, or none that this program takes, or said itself, by an alert, that it shares no version or no cipher with this program: why, in the library's words.
    Unspoken(String),
}

impl Unbelieved {
    /// Returns why the call that `error` ended was sent to nobody, where that is why; none where it ended otherwise.
    pub(crate) fn read(error: &ureq::Error) -> Option<Self> {
        Self::of(under(error)?)
    }

    /// Returns why what answered was not believed, where `error`, by which another library's client ended, holds a failure of TLS that says so, or one of these; none where it holds neither. It is looked for under each failure in turn, and in what an [`io::Error`] holds, which the source of that passes over.
    ///
    /// It is to be asked of a handshake alone. A connection that stands may break by the same failures, once the server has heard a call, and nothing in them tells the two apart.
    #[must_use]
    pub fn within(error: &(dyn std::error::Error + 'static)) -> Option<Self> {
        let mut next = Some(error);
        while let Some(error) = next {
            if let Some(failed) = error.downcast_ref() {
                return Self::of(failed);
            }
            if let Some(why) = error.downcast_ref::<Self>() {
                return Some(why.clone());
            }
            let held = error.downcast_ref().and_then(io::Error::get_ref);
            next = match held {
                Some(held) => Some(held),
                None => error.source(),
            };
        }
        None
    }

    /// Returns why what answered was not believed, where `failed` says so; none where it says nothing of who answered.
    fn of(failed: &rustls::Error) -> Option<Self> {
        match failed {
            rustls::Error::InvalidCertificate(why) => Some(Self::shown(why, failed)),
            rustls::Error::NoCertificatesPresented => Some(Self::Certificate(failed.to_string())),
            rustls::Error::AlertReceived(rustls::AlertDescription::UnrecognisedName) => {
                Some(Self::Name(failed.to_string()))
            }
            rustls::Error::InvalidMessage(_)
            | rustls::Error::InappropriateMessage { .. }
            | rustls::Error::InappropriateHandshakeMessage { .. }
            | rustls::Error::PeerIncompatible(_)
            | rustls::Error::PeerMisbehaved(_)
            | rustls::Error::PeerSentOversizedRecord
            | rustls::Error::AlertReceived(
                rustls::AlertDescription::HandshakeFailure
                | rustls::AlertDescription::ProtocolVersion
                | rustls::AlertDescription::InsufficientSecurity,
            ) => Some(Self::Unspoken(failed.to_string())),
            // Every other alert, what says nothing of who answered, and what the library adds later.
            rustls::Error::AlertReceived(_)
            | rustls::Error::DecryptError
            | rustls::Error::EncryptError
            | rustls::Error::InvalidEncryptedClientHello(_)
            | rustls::Error::InvalidCertRevocationList(_)
            | rustls::Error::UnsupportedNameType
            | rustls::Error::FailedToGetCurrentTime
            | rustls::Error::FailedToGetRandomBytes
            | rustls::Error::HandshakeNotComplete
            | rustls::Error::NoApplicationProtocol
            | rustls::Error::BadMaxFragmentSize
            | rustls::Error::InconsistentKeys(_)
            | rustls::Error::General(_)
            | rustls::Error::Other(_)
            | _ => None,
        }
    }

    /// Returns what [`Believing`] handed on in `error`, where what answered was not believed to be the server.
    pub(crate) fn told(error: &ureq::Error) -> Option<&Self> {
        let ureq::Error::Other(why) = error else {
            return None;
        };
        why.downcast_ref()
    }

    /// Returns why the certificate that was shown is refused, as `why` says, which `failed` words.
    #[expect(
        deprecated,
        reason = "the library deprecates a kind that it may still give, and this match names each"
    )]
    fn shown(why: &rustls::CertificateError, failed: &rustls::Error) -> Self {
        match why {
            rustls::CertificateError::UnknownIssuer | rustls::CertificateError::BadSignature => {
                Self::Authority
            }
            rustls::CertificateError::NotValidForName
            | rustls::CertificateError::NotValidForNameContext { .. } => {
                Self::Name(failed.to_string())
            }
            rustls::CertificateError::Expired
            | rustls::CertificateError::ExpiredContext { .. }
            | rustls::CertificateError::NotValidYet
            | rustls::CertificateError::NotValidYetContext { .. } => Self::Date,
            rustls::CertificateError::BadEncoding
            | rustls::CertificateError::Revoked
            | rustls::CertificateError::UnhandledCriticalExtension
            | rustls::CertificateError::UnknownRevocationStatus
            | rustls::CertificateError::ExpiredRevocationList
            | rustls::CertificateError::ExpiredRevocationListContext { .. }
            | rustls::CertificateError::UnsupportedSignatureAlgorithm
            | rustls::CertificateError::UnsupportedSignatureAlgorithmContext { .. }
            | rustls::CertificateError::UnsupportedSignatureAlgorithmForPublicKeyContext {
                ..
            }
            | rustls::CertificateError::InvalidPurpose
            | rustls::CertificateError::InvalidPurposeContext { .. }
            | rustls::CertificateError::InvalidOcspResponse
            | rustls::CertificateError::ApplicationVerificationFailure
            | rustls::CertificateError::Other(_)
            | _ => Self::Certificate(failed.to_string()),
        }
    }

    /// Returns what the client says of it: what answered at `url`, the address that `whence` holds, and what to do.
    pub(crate) fn stop(&self, url: &str, whence: &str) -> Stop {
        let (what, fix) = match self {
            Self::Authority => (
                "showed a certificate that no authority trusted by this machine vouches for, so nothing was sent to it".to_owned(),
                format!(
                    "Give {whence} the address of a server whose certificate this machine trusts, and have the server show its whole chain, with each certificate between its own and its authority's. Where an authority of your own signed it, add that authority to the machine's store, or name a file that holds it, as PEM, in `SSL_CERT_FILE`, which stands in the place of the store and is not added to it."
                ),
            ),
            Self::Name(why) => (
                format!("showed no certificate for the name of the address, so nothing was sent to it: {why}"),
                format!(
                    "Give {whence} the server's address by one of the alternative names that its certificate holds, or have the server show a certificate that holds the name of this address among them."
                ),
            ),
            Self::Date => (
                "showed a certificate that has ended, or that has not begun, by this machine's clock, so nothing was sent to it".to_owned(),
                "Have the server's certificate renewed, or this machine's clock set right, and make the call again.".to_owned(),
            ),
            Self::Certificate(why) => (
                format!("showed no certificate that can be taken, so nothing was sent to it: {why}"),
                "Have the server show a certificate of its own, for a server, that an authority trusted by this machine vouches for, and make the call again.".to_owned(),
            ),
            Self::Unspoken(why) => (
                format!("speaks no TLS that this program takes: {why}"),
                format!(
                    "Give {whence} the server's address with the port at which TLS is spoken there, 443 where the address gives none, in version 1.2 or 1.3. {BEFORE_IT}; on this machine, its address is `http://127.0.0.1:<port>`."
                ),
            ),
        };
        Stop::new(
            Code::Usage,
            &format!("What answered at `{url}`, the address that {whence} holds, {what}."),
            &fix,
        )
    }
}

impl Display for Unbelieved {
    /// Writes that what answered was not believed, and not why, which each case says and a caller words for where it called.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("what answered over TLS is not believed to be the server")
    }
}

impl std::error::Error for Unbelieved {}

#[cfg(test)]
mod tests;
