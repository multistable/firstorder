// SPDX-License-Identifier: Apache-2.0
//! The client's transport over TLS, against a server of the test's own, whose certificate and whose authority the test makes: which server is believed, that one that is not is sent nothing, and to which addresses a token goes at all. In `after`, what ends a call once its server was believed. Beside it, the built program, which believes the authorities that `SSL_CERT_FILE` names.

#[cfg(test)]
mod after;

use std::fs;
use std::io::{Read as _, Write as _};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use client::{CALL, Client, Http, Read, Stop};
use rcgen::{BasicConstraints, CertificateParams, CertifiedIssuer, DnType, IsCa, KeyPair};
use rustls::crypto::CryptoProvider;
use rustls::pki_types::PrivatePkcs8KeyDer;
use rustls::server::WebPkiClientVerifier;
use rustls::server::danger::ClientCertVerifier;
use rustls::{ServerConfig, ServerConnection, Stream};
use serde_json::{Value, json};
use wire::board::CardView;
use wire::{Envelope, Sample as _};

use super::http::{Canned, TOKEN, answer, answered, said, server};
use super::{home, run_with};
use crate::running::line;

/// The host of each server of these tests, which the certificate of one that is believed names.
const HOST: &str = "127.0.0.1";

/// The years that a certificate is good from and to, for one that is good as the test runs.
const GOOD: (i32, i32) = (1975, 4096);

/// An authority of a test's own, with its key.
type Authority = CertifiedIssuer<'static, KeyPair>;

/// Returns a new authority of the name `name`, with a key of its own.
fn authority(name: &str) -> Authority {
    let mut params = CertificateParams::new(Vec::new()).unwrap();
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    params.distinguished_name.push(DnType::CommonName, name);
    CertifiedIssuer::self_signed(params, KeyPair::generate().unwrap()).unwrap()
}

/// Returns what the servers of these tests make their keys and their TLS with, the one crypto library of the build.
fn crypto() -> Arc<CryptoProvider> {
    #[expect(
        deprecated,
        reason = "the library calls its `ring` provider deprecated for having no post-quantum key exchange; `ring` is the build's one crypto library"
    )]
    let provider = rustls::crypto::ring::default_provider();
    Arc::new(provider)
}

/// Returns how a server speaks TLS that shows a new certificate for `host`, good from the first day of the first of `years` to that of the second, and signed by `authority`, and asks its callers for none.
fn showing(host: &str, years: (i32, i32), authority: &Authority) -> ServerConfig {
    judging(
        host,
        years,
        authority,
        WebPkiClientVerifier::no_client_auth(),
    )
}

/// Returns how a server speaks TLS that shows what [`showing`] says, and judges its callers by `callers`.
fn judging(
    host: &str,
    (first, last): (i32, i32),
    authority: &Authority,
    callers: Arc<dyn ClientCertVerifier>,
) -> ServerConfig {
    let key = KeyPair::generate().unwrap();
    let mut params = CertificateParams::new(vec![host.to_owned()]).unwrap();
    params.not_before = rcgen::date_time_ymd(first, 1, 1);
    params.not_after = rcgen::date_time_ymd(last, 1, 1);
    let certificate = params.signed_by(&key, authority).unwrap();
    ServerConfig::builder_with_provider(crypto())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_client_cert_verifier(callers)
        .with_single_cert(
            vec![certificate.der().clone()],
            PrivatePkcs8KeyDer::from(key.serialize_der()).into(),
        )
        .unwrap()
}

/// Returns the server that speaks TLS as `settings` says and answers `answer`. It hears nothing of a client that refuses its certificate.
fn serving(settings: ServerConfig, answer: &'static [u8]) -> Canned {
    Canned::taking("https", move |mut connection| {
        let mut tls = ServerConnection::new(Arc::new(settings)).unwrap();
        if tls.complete_io(&mut connection).is_err() {
            return Vec::new();
        }
        answered(&mut Stream::new(&mut tls, &mut connection), answer)
    })
}

/// Returns a server over TLS that hears a call whole, and then writes a page of plain HTTP on the same connection, which is no TLS and breaks it; and the certificate of the authority that vouches for it, as DER, which is none of the machine's.
pub(crate) fn breaking() -> (Canned, Vec<u8>) {
    let authority = authority("the authority");
    let settings = showing(HOST, GOOD, &authority);
    let breaking = Canned::taking("https", move |mut connection| {
        let mut tls = ServerConnection::new(Arc::new(settings)).unwrap();
        let asked = answered(&mut Stream::new(&mut tls, &mut connection), b"");
        connection.write_all(answer("502 Bad Gateway", "")).unwrap();
        asked
    });
    (breaking, authority.der().to_vec())
}

/// Returns a server over TLS that answers `answer`, and the certificate of the authority that vouches for it, as PEM, which is none of the machine's.
pub(crate) fn vouched_for(answer: &'static [u8]) -> (Canned, String) {
    let authority = authority("an authority");
    let settings = showing(HOST, GOOD, &authority);
    (serving(settings, answer), authority.pem())
}

/// Returns what reading a card at `address` comes to, within `bound`, by a client that believes `authority` alone.
fn read(
    address: &str,
    authority: &Authority,
    bound: Duration,
) -> Result<Read<CardView>, Box<Stop>> {
    let http = Http::believing(server(address), bound, authority.der());
    Client::new(&http).card("ABC-1")
}

/// Returns the card of the samples, and the answer that holds it.
fn card() -> (CardView, &'static [u8]) {
    let card = CardView::samples().remove(0);
    let envelope = Envelope::answered("card", card.clone(), Vec::new());
    let written = serde_json::to_string(&envelope).unwrap();
    (card, answer("200 OK", &written))
}

/// Returns the refusal, as [`said`] writes it, of what answered at `address`, which did `what`, with `fix`.
fn unbelieved(address: &str, what: &str, fix: &str) -> Value {
    json!({
        "error": {
            "code": "usage",
            "class": "usage",
            "message": format!("What answered at `{address}`, the address that `FIRSTORDER_URL` holds, {what}."),
            "retryable": false,
        },
        "fix": fix,
    })
}

/// Has a client that believes `authority` alone read a card from a server that speaks TLS as `settings` says, and holds that the server hears nothing, and that the read is refused for `what` it did, with `fix`.
fn check_refused(settings: ServerConfig, authority: &Authority, what: &str, fix: &str) {
    let (_, answer) = card();
    let shown = serving(settings, answer);
    let address = shown.address.clone();

    let met = read(&address, authority, CALL);

    assert_eq!(shown.heard(), "", "{what}");
    assert_eq!(
        said(&met.map(|read| read.value).unwrap_err()),
        unbelieved(&address, what, fix)
    );
}

/// The fix of a certificate that no authority of the machine's vouches for.
const TRUST: &str = "Give `FIRSTORDER_URL` the address of a server whose certificate this machine trusts, and have the server show its whole chain, with each certificate between its own and its authority's. Where an authority of your own signed it, add that authority to the machine's store, or name a file that holds it, as PEM, in `SSL_CERT_FILE`, which stands in the place of the store and is not added to it.";

/// What a server did that showed a certificate that no authority of the machine's vouches for.
const UNTRUSTED: &str = "showed a certificate that no authority trusted by this machine vouches for, so nothing was sent to it";

/// A server is called over TLS, with the token, where an authority that is trusted vouches for its certificate and the certificate names its host.
///
/// Scenario: the client reads a card from a server that speaks TLS, whose certificate names `127.0.0.1`, its host, and is signed by the one authority that the client believes.
///
/// Expected behavior:
/// - the card read is the card answered;
/// - the request was `GET /v1/orgs/acme/cards/ABC-1` with the token.
#[test]
fn a_server_whose_certificate_is_believed_is_called_over_tls() {
    let authority = authority("the authority");
    let (card, answer) = card();
    let believed = serving(showing(HOST, GOOD, &authority), answer);

    let met = read(&believed.address, &authority, CALL).unwrap();

    assert_eq!(met.value, card);
    let asked = believed.asked();
    assert!(
        asked.starts_with("get /v1/orgs/acme/cards/abc-1 http/1.1\r\n"),
        "{asked}"
    );
    assert!(
        asked.contains(&format!("\r\nauthorization: bearer {TOKEN}\r\n")),
        "{asked}"
    );
}

/// A server whose certificate is signed by an authority that is not trusted is sent nothing, though that authority take the name of one that is.
///
/// Scenario: the client, which believes one authority, reads a card from a server whose certificate names its host and is signed by an authority of another name; and then from one whose certificate is signed by an authority of the same name, with a key of its own.
///
/// Expected behavior:
/// - neither server hears anything;
/// - each read is `usage`, saying that no authority trusted by the machine vouches for the certificate, with the fix to trust that authority.
#[test]
fn a_server_of_an_authority_that_is_not_trusted_is_sent_nothing() {
    let trusted = authority("the authority");
    for other in [authority("another authority"), authority("the authority")] {
        check_refused(showing(HOST, GOOD, &other), &trusted, UNTRUSTED, TRUST);
    }
}

/// A server whose certificate names another host is sent nothing, though an authority that is trusted signed it.
///
/// Scenario: the client reads a card at `127.0.0.1` from a server whose certificate is signed by the authority that it believes and names `board.example.com`; and then from one whose certificate names `127.0.0.2`.
///
/// Expected behavior:
/// - neither server hears anything;
/// - each read is `usage`, saying that no certificate for the address's name was shown, with the names that the one shown holds, in the library's words, and the fix to call the server by one of them.
#[test]
fn a_server_whose_certificate_names_another_host_is_sent_nothing() {
    let authority = authority("the authority");
    for (named, held) in [
        ("board.example.com", "DnsName(\"board.example.com\")"),
        ("127.0.0.2", "IpAddress(127.0.0.2)"),
    ] {
        check_refused(
            showing(named, GOOD, &authority),
            &authority,
            &format!(
                "showed no certificate for the name of the address, so nothing was sent to it: invalid peer certificate: certificate not valid for name \"127.0.0.1\"; certificate is only valid for {held}"
            ),
            "Give `FIRSTORDER_URL` the server's address by one of the alternative names that its certificate holds, or have the server show a certificate that holds the name of this address among them.",
        );
    }
}

/// A server whose certificate has ended, or has not begun, is sent nothing.
///
/// Scenario: the client reads a card from a server whose certificate names its host, is signed by the authority that it believes and was good until the year 2000; and then from one whose certificate is good from the year 4000 on.
///
/// Expected behavior:
/// - neither server hears anything;
/// - each read is `usage`, saying that the certificate has ended or has not begun, with the fix to renew it or to set the clock right.
#[test]
fn a_server_whose_certificate_is_out_of_its_days_is_sent_nothing() {
    let authority = authority("the authority");
    for years in [(1975, 2000), (4000, 4096)] {
        check_refused(
            showing(HOST, years, &authority),
            &authority,
            "showed a certificate that has ended, or that has not begun, by this machine's clock, so nothing was sent to it",
            "Have the server's certificate renewed, or this machine's clock set right, and make the call again.",
        );
    }
}

/// Where a handshake fails for what the server speaks, the call is `usage`, since the same call meets it again; where it fails for anything else, the server is `away`.
///
/// Scenario: the client reads a card at addresses of TLS where what it says first is answered by a page of plain HTTP; by the alert of TLS that says that no cipher is shared, 40, and by the one that says that no version is, 70; by the alert of a server that failed in itself, 80; and by the end of the connection.
///
/// Expected behavior:
/// - the first three are `usage`, saying that what answered speaks no TLS that the program takes, in the library's words, with the fix to give the port at which TLS is spoken, and what stands before a server of this program that speaks it;
/// - the last two are `away`, with the fix to read the card again.
#[test]
fn what_speaks_no_tls_of_ours_is_told_apart_from_a_server_that_is_away() {
    let authority = authority("the authority");
    let met = |answer: &'static [u8]| {
        let other = Canned::taking("https", move |mut connection| {
            let _ = connection.read(&mut [0; 4096]).unwrap();
            connection.write_all(answer).ok();
            Vec::new()
        });
        let met = read(&other.address, &authority, CALL);
        (
            other.address,
            said(&met.map(|read| read.value).unwrap_err()),
        )
    };

    for (answer, why) in [
        (
            answer("400 Bad Request", ""),
            "received corrupt message of type InvalidContentType",
        ),
        (
            b"\x15\x03\x03\x00\x02\x02\x28",
            "received fatal alert: HandshakeFailure",
        ),
        (
            b"\x15\x03\x03\x00\x02\x02\x46",
            "received fatal alert: ProtocolVersion",
        ),
    ] {
        let (address, said) = met(answer);
        let expected = unbelieved(
            &address,
            &format!("speaks no TLS that this program takes: {why}"),
            "Give `FIRSTORDER_URL` the server's address with the port at which TLS is spoken there, 443 where the address gives none, in version 1.2 or 1.3. This program's own server speaks plain HTTP alone, so TLS is ended before it, by a proxy or a cluster's way in; on this machine, its address is `http://127.0.0.1:<port>`.",
        );
        assert_eq!(said, expected);
    }
    for answer in [&b"\x15\x03\x03\x00\x02\x02\x50"[..], b""] {
        let (_, said) = met(answer);
        assert_eq!(said["error"]["code"], "away", "{said}");
        assert_eq!(said["fix"], "Read the card again once the server answers.");
    }
}

/// The handshake is within the bound of its call: a listener that takes the connection and says nothing of TLS holds the call no longer than any other that never answers.
///
/// Scenario: the client, with a bound of 200 ms, reads a card at an address of TLS where a listener takes connections and never answers.
///
/// Expected behavior:
/// - the call is `away`, with the fix to read the card again;
/// - it ends, at a bound far under the runner's limit, which ends a call that no bound would end, and fails it.
#[test]
fn a_handshake_is_within_the_bound_of_its_call() {
    let silent = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("https://{}", silent.local_addr().unwrap());

    let met = read(
        &address,
        &authority("the authority"),
        Duration::from_millis(200),
    );

    let said = said(&met.map(|read| read.value).unwrap_err());
    assert_eq!(said["error"]["code"], "away", "{said}");
    assert_eq!(said["fix"], "Read the card again once the server answers.");
    drop(silent);
}

/// A server that is believed and answers a call elsewhere is not followed, though the other server be believed too, so that no token goes to an address that nobody gave.
///
/// Scenario: the client reads a card from a server over TLS that answers 302 with the address of a second one, on the same host, whose certificate is signed by the same authority, the one that the client believes, and which would answer the card.
///
/// Expected behavior:
/// - the second server hears nothing;
/// - the read is `usage`, as `unread` says an answer of 302, with its status in `details`.
#[test]
fn a_server_over_tls_that_answers_elsewhere_is_not_followed() {
    let authority = authority("the authority");
    let (_, answer) = card();
    let elsewhere = serving(showing(HOST, GOOD, &authority), answer);
    let moved = format!(
        "HTTP/1.1 302 Found\r\nlocation: {}/v1/orgs/acme/cards/ABC-1\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
        elsewhere.address
    );
    let moving = serving(
        showing(HOST, GOOD, &authority),
        Box::leak(moved.into_bytes().into_boxed_slice()),
    );
    let address = moving.address.clone();

    let met = read(&address, &authority, CALL);

    assert_eq!(elsewhere.heard(), "");
    assert_eq!(
        said(&met.map(|read| read.value).unwrap_err()),
        json!({
            "error": {
                "code": "usage",
                "class": "usage",
                "message": format!("What answered at `{address}`, the address that `FIRSTORDER_URL` holds, answered 302, and not as the server does."),
                "retryable": false,
                "details": {"status": 302},
            },
            "fix": "Give `FIRSTORDER_URL` the server's address, as `https://<host>`, or as `http://127.0.0.1:7171`, which `up` says once it serves.",
        })
    );
    moving.asked();
}

/// A server on plain HTTP is called at a loopback address alone: one that would answer at another address, or by a name, is sent nothing, though it stand on this machine.
///
/// Scenario: a listener answers the card at a port of the loopback address, and the client reads the card from it over plain HTTP by `0.0.0.0`, the address that stands for every one of a machine's, and then from another by `localhost`, each of which reaches it.
///
/// Expected behavior:
/// - neither listener hears anything;
/// - each read is `usage`.
#[test]
fn no_token_goes_over_plain_http_but_to_a_loopback_address() {
    for host in ["0.0.0.0", "localhost"] {
        let (_, answer) = card();
        let listener = Canned::answering(answer);
        let address = listener.address.replace(HOST, host);

        let met = Client::new(&Http::new(server(&address), CALL)).card("ABC-1");

        assert_eq!(listener.heard(), "", "{host}");
        let said = said(&met.map(|read| read.value).unwrap_err());
        assert_eq!(said["error"]["code"], "usage", "{said}");
    }
}

/// Runs `card show --detail full` of the built program, which prints a card as its server wrote it, against a server over TLS that answers the card of the samples, with `SSL_CERT_FILE` naming a file in `home` that holds what `holds` makes of the certificate of the authority that vouches for that server, or that is not there. Returns the server's address, what it heard, and what the program printed.
fn shown(home: &PathBuf, holds: impl FnOnce(String) -> Option<String>) -> (String, String, Value) {
    let (served, own) = vouched_for(card().1);
    let file = home.join("authorities.pem");
    if let Some(holds) = holds(own) {
        fs::write(&file, holds).unwrap();
    }
    let output = run_with(
        &["card", "show", "ABC-1", "--detail", "full"],
        home,
        Some(&served.address),
        Some(TOKEN),
        &[
            ("SSL_CERT_FILE", file.to_str().unwrap()),
            ("SSL_CERT_DIR", ""),
        ],
    );
    let printed = line(&output).unwrap();
    (served.address.clone(), served.heard(), printed)
}

/// The built program believes the authorities of the file that `SSL_CERT_FILE` names, and no other.
///
/// Scenario: `card show --detail full` runs with `FIRSTORDER_URL` naming a server over TLS, and `SSL_CERT_FILE` naming a file of the authority that vouches for that server; and then with a file of another authority.
///
/// Expected behavior:
/// - the first prints the card whole, and its server hears the token;
/// - the second is `usage`, for a certificate that no authority trusted by the machine vouches for, with its fix, and its server hears nothing.
#[test]
fn the_program_believes_the_authorities_that_the_environment_names() {
    let home = home("tls");

    let (_, heard, printed) = shown(&home, Some);
    assert_eq!(printed["result"], json!(card().0), "{printed}");
    assert!(
        heard.contains(&format!("\r\nauthorization: bearer {TOKEN}\r\n")),
        "{heard}"
    );

    let other = authority("another authority").pem();
    let (address, heard, printed) = shown(&home, |_| Some(other));
    assert_eq!(heard, "");
    let expected = unbelieved(&address, UNTRUSTED, TRUST);
    assert_eq!(printed["error"], expected["error"]);
    assert_eq!(printed["fix"], expected["fix"]);
    fs::remove_dir_all(&home).unwrap();
}

/// Where no authority is found that the machine trusts, the built program calls no server over TLS, and says so, with why where a file could not be read.
///
/// Scenario: `card show --detail full` runs with `FIRSTORDER_URL` naming a server over TLS, and `SSL_CERT_FILE` naming a file that is not there; and then one that holds no certificate.
///
/// Expected behavior:
/// - neither server hears anything;
/// - each is `usage`, saying that no authority was found, the first with the file and why it was not read, and the fix to mend or unset the variable that names the file, and, where none is set, to install the system's authorities or to name a file of them.
#[test]
fn a_machine_that_names_no_authority_calls_no_server_over_tls() {
    let home = home("no-authority");
    let unread = format!(
        ": failed to read PEM from file: No such file or directory (os error 2) at '{}'",
        home.join("authorities.pem").display()
    );

    for (holds, why) in [(None, unread), (Some("words".to_owned()), String::new())] {
        let (_, heard, printed) = shown(&home, |_| holds);

        assert_eq!(heard, "");
        assert_eq!(
            (&printed["error"]["code"], &printed["error"]["message"]),
            (
                &json!("usage"),
                &json!(format!(
                    "No authority that this machine trusts was found, so it can believe no server over TLS, and nothing was sent{why}."
                ))
            )
        );
        assert_eq!(
            printed["fix"],
            "Where `SSL_CERT_FILE` is set, it stands in the place of the machine's own store: have it name a file that is there and holds certificates of authorities, as PEM, or unset it. Where it is not, install the system's certificates of authorities, as its package `ca-certificates` does, or name a file of them in it. Then make the call again."
        );
    }
    fs::remove_dir_all(&home).unwrap();
}
