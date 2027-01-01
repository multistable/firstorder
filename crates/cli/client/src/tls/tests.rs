// SPDX-License-Identifier: Apache-2.0
//! Which failures over TLS say that what answered is not believed to be the server, and which leave the server away. Held here since no server that a test starts fails in each of these ways; those that one does are held over a socket, by the host's tests of `Http`.

use std::io::{Error, ErrorKind};

use rustls::pki_types::ServerName;
use rustls::{
    AlertDescription, CertificateError, ContentType, HandshakeType, PeerIncompatible,
    PeerMisbehaved,
};
use wire::Code;

use super::Unbelieved;
use crate::call::Stop;

/// Returns what is read of a call that `failed` ended, as the library of HTTP hands its failure on.
fn read(failed: rustls::Error) -> Option<Unbelieved> {
    Unbelieved::read(&ureq::Error::Io(Error::new(ErrorKind::InvalidData, failed)))
}

/// A certificate that is refused is told by why, with none shown among the refused; and so is a server that shares no version and no cipher of TLS with the program, whichever of the two finds it out.
///
/// Scenario: a call ends by each way in which the library refuses a certificate for its authority or its days; by one for another name, and by the alert of a server that holds none for the name, 112; by a revoked one, and by none; and by a server that takes no version of the program's, by a message that has no place in a handshake, by an answer that breaks the protocol, by a record that is too long for one, and by each of the three alerts that say that the two share no version or no cipher.
///
/// Expected behavior:
/// - each is unbelieved, by the case of its own kind;
/// - each but those of an authority and of days holds the library's words.
#[test]
fn a_certificate_that_is_refused_and_tls_that_is_not_shared_are_unbelieved() {
    for (why, expected) in [
        (CertificateError::UnknownIssuer, Unbelieved::Authority),
        (CertificateError::BadSignature, Unbelieved::Authority),
        (CertificateError::Expired, Unbelieved::Date),
        (CertificateError::NotValidYet, Unbelieved::Date),
    ] {
        let met = read(rustls::Error::InvalidCertificate(why.clone()));
        assert_eq!(met, Some(expected), "{why:?}");
    }
    for failed in [
        rustls::Error::InvalidCertificate(CertificateError::NotValidForName),
        rustls::Error::AlertReceived(AlertDescription::UnrecognisedName),
    ] {
        let words = failed.to_string();
        assert_eq!(read(failed), Some(Unbelieved::Name(words)));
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
        rustls::Error::InappropriateMessage {
            expect_types: vec![ContentType::Handshake],
            got_type: ContentType::ApplicationData,
        },
        rustls::Error::InappropriateHandshakeMessage {
            expect_types: vec![HandshakeType::ServerHello],
            got_type: HandshakeType::Finished,
        },
        rustls::Error::PeerMisbehaved(PeerMisbehaved::SelectedUnofferedCipherSuite),
        rustls::Error::PeerSentOversizedRecord,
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
/// Scenario: a call ends by each alert that there is but the three that say that no version or no cipher is shared, 40, 70 and 71, and the one that says that the server holds no certificate for the name, 112; by a record that does not open; by a connection that ends; and by the call's own bound.
///
/// Expected behavior:
/// - none of them is unbelieved.
#[test]
fn an_alert_of_another_kind_and_a_lost_connection_are_not() {
    for alert in (0..=u8::MAX).filter(|alert| ![40, 70, 71, 112].contains(alert)) {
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

/// The failure of a handshake is found however deep another library's client wraps it, one that stands inside the operating system's among them, which the source of that passes over.
///
/// Scenario: a certificate that no authority vouches for ends a handshake, and its failure comes inside a failure of the operating system's that stands inside another, as the client of a cluster hands it on; then why it was not believed comes so, read already; and then a connection that broke comes so.
///
/// Expected behavior:
/// - the first two are unbelieved, for want of an authority;
/// - the third is not.
#[test]
fn a_handshake_that_failed_is_found_inside_the_failures_that_wrap_it() {
    let unknown = rustls::Error::InvalidCertificate(CertificateError::UnknownIssuer);
    let wrapped = |within: Error| Error::other(Error::other(within));

    let of_the_library = wrapped(Error::new(ErrorKind::InvalidData, unknown));
    let read_already = wrapped(Error::other(Unbelieved::Authority));
    let broken = wrapped(ErrorKind::ConnectionReset.into());

    let authority = Some(Unbelieved::Authority);
    assert_eq!(Unbelieved::within(&of_the_library), authority);
    assert_eq!(Unbelieved::within(&read_already), authority);
    assert_eq!(Unbelieved::within(&broken), None);
}

/// A certificate for another name is told with the names that count, its alternative ones, since a certificate that holds the name as its subject's alone looks right to whoever made it; and a server that says itself that it holds none is told with what it said.
///
/// Scenario: at the address `https://board.example.com`, which `the pool's file` holds, a certificate was shown that has no alternative name; and then the server ended the handshake by the alert 112.
///
/// Expected behavior:
/// - each refusal, whole, says that no certificate for the address's name was shown, that nothing was sent, and why, in the library's words;
/// - the fix of each is to call the server by an alternative name of its certificate, or to have it show one that holds this name among them.
#[test]
fn a_certificate_for_another_name_is_told_with_the_names_that_count() {
    let named = rustls::Error::InvalidCertificate(CertificateError::NotValidForNameContext {
        expected: ServerName::try_from("board.example.com").unwrap(),
        presented: Vec::new(),
    });
    let alert = rustls::Error::AlertReceived(AlertDescription::UnrecognisedName);

    for (failed, message) in [
        (
            named,
            "What answered at `https://board.example.com`, the address that the pool's file holds, showed no certificate for the name of the address, so nothing was sent to it: invalid peer certificate: certificate not valid for name \"board.example.com\"; certificate is not valid for any names (according to its subjectAltName extension).",
        ),
        (
            alert,
            "What answered at `https://board.example.com`, the address that the pool's file holds, showed no certificate for the name of the address, so nothing was sent to it: received fatal alert: UnrecognisedName.",
        ),
    ] {
        assert_eq!(
            read(failed)
                .unwrap()
                .stop("https://board.example.com", "the pool's file"),
            Stop::new(
                Code::Usage,
                message,
                "Give the pool's file the server's address by one of the alternative names that its certificate holds, or have the server show a certificate that holds the name of this address among them.",
            )
        );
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
