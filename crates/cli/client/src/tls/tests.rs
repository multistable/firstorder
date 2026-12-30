// SPDX-License-Identifier: Apache-2.0
//! Which failures over TLS say that what answered is not believed to be the server, and which leave the server away. Held here since no server that a test starts fails in each of these ways; those that one does are held over a socket, by the host's tests of `Http`.

use std::io::{Error, ErrorKind};

use rustls::{AlertDescription, CertificateError, PeerIncompatible};
use wire::Code;

use super::Unbelieved;
use crate::call::Stop;

/// Returns what is read of a call that `failed` ended, as the library of HTTP hands its failure on.
fn read(failed: rustls::Error) -> Option<Unbelieved> {
    Unbelieved::read(&ureq::Error::Io(Error::new(ErrorKind::InvalidData, failed)))
}

/// A certificate that is refused is told by why, with none shown among the refused; and so is a server that shares no version and no cipher of TLS with the program, whichever of the two finds it out.
///
/// Scenario: a call ends by each way in which the library refuses a certificate for its authority, its name or its days; by a revoked one, and by none; and by a server that takes no version of the program's, and each of the three alerts that say that the two share no version or no cipher.
///
/// Expected behavior:
/// - each is unbelieved, by the case of its own kind;
/// - the last six hold the library's words.
#[test]
fn a_certificate_that_is_refused_and_tls_that_is_not_shared_are_unbelieved() {
    for (why, expected) in [
        (CertificateError::UnknownIssuer, Unbelieved::Authority),
        (CertificateError::BadSignature, Unbelieved::Authority),
        (CertificateError::NotValidForName, Unbelieved::Name),
        (CertificateError::Expired, Unbelieved::Date),
        (CertificateError::NotValidYet, Unbelieved::Date),
    ] {
        let met = read(rustls::Error::InvalidCertificate(why.clone()));
        assert_eq!(met, Some(expected), "{why:?}");
    }
    for failed in [
        rustls::Error::InvalidCertificate(CertificateError::Revoked),
        rustls::Error::NoCertificatesPresented,
    ] {
        let words = failed.to_string();
        assert_eq!(read(failed), Some(Unbelieved::Certificate(words)));
    }
    for failed in [
        rustls::Error::PeerIncompatible(PeerIncompatible::ServerDoesNotSupportTls12Or13),
        rustls::Error::AlertReceived(AlertDescription::HandshakeFailure),
        rustls::Error::AlertReceived(AlertDescription::ProtocolVersion),
        rustls::Error::AlertReceived(AlertDescription::InsufficientSecurity),
    ] {
        let words = failed.to_string();
        assert_eq!(read(failed), Some(Unbelieved::Unspoken(words)));
    }
}

/// What says nothing of who answered is no reason to disbelieve it, so that the call stays one that another may mend.
///
/// Scenario: a call ends by each alert that there is but the three that say that no version or no cipher is shared, 40, 70 and 71; by a record that does not open; by a connection that ends; and by the call's own bound.
///
/// Expected behavior:
/// - none of them is unbelieved.
#[test]
fn an_alert_of_another_kind_and_a_lost_connection_are_not() {
    for alert in (0..=u8::MAX).filter(|alert| ![40, 70, 71].contains(alert)) {
        let alert = AlertDescription::from(alert);
        assert_eq!(read(rustls::Error::AlertReceived(alert)), None, "{alert:?}");
    }
    assert_eq!(read(rustls::Error::DecryptError), None);
    for error in [
        ureq::Error::Io(ErrorKind::UnexpectedEof.into()),
        ureq::Error::Timeout(ureq::Timeout::Global),
    ] {
        assert_eq!(Unbelieved::read(&error), None, "{error}");
    }
}

/// A certificate refused for a reason that has no case of its own is told with that reason, as `usage`, since the same call meets it again.
///
/// Scenario: a revoked certificate was shown at the address that `the pool's file` holds.
///
/// Expected behavior:
/// - the refusal, whole, names the address, its place and the reason, and says that nothing was sent;
/// - its fix is the server's.
#[test]
fn a_certificate_refused_for_a_reason_of_its_own_is_told_with_it() {
    let revoked = read(rustls::Error::InvalidCertificate(CertificateError::Revoked)).unwrap();

    assert_eq!(
        revoked.stop("https://board.example.com", "the pool's file"),
        Stop::new(
            Code::Usage,
            "What answered at `https://board.example.com`, the address that the pool's file holds, showed no certificate that can be taken, so nothing was sent to it: invalid peer certificate: Revoked.",
            "Have the server show a certificate of its own, for a server, that an authority trusted by this machine vouches for, and make the call again.",
        )
    );
}
