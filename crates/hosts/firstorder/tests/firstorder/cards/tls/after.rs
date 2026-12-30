// SPDX-License-Identifier: Apache-2.0
//! What ends a call over TLS once its server was believed: that a connection which breaks then leaves the server away, since it may have heard the call, and that a server which asks for a certificate of its caller's own is told as one that took no call, though the caller may have sent it.

use std::io::{Read as _, Write as _};
use std::sync::Arc;

use client::{CALL, Client, Http};
use rustls::server::WebPkiClientVerifier;
use rustls::{RootCertStore, ServerConnection, Stream};
use serde_json::json;
use wire::board::{CommandKey, Create};

use super::{GOOD, HOST, authority, crypto, judging, read, showing, unbelieved};
use crate::cards::http::{Canned, answer, answered, said, server};

/// A call whose connection breaks after its handshake is `away`, by whatever it breaks, since the server was believed and may have heard it: a write is never told as one that nobody heard, and is sent again under its own key.
///
/// Scenario: a create under the key `k1` meets a server that is believed, which reads it whole over TLS and then writes a page of plain HTTP on the same connection, which is no TLS.
///
/// Expected behavior:
/// - the server heard the create, with its key;
/// - the create is `away`, with the fix to send the command again under the same key, `k1`.
#[test]
fn a_call_that_breaks_after_its_handshake_leaves_the_server_away() {
    let authority = authority("the authority");
    let settings = showing(HOST, GOOD, &authority);
    let breaking = Canned::taking("https", move |mut connection| {
        let mut tls = ServerConnection::new(Arc::new(settings)).unwrap();
        let asked = answered(&mut Stream::new(&mut tls, &mut connection), b"");
        connection.write_all(answer("502 Bad Gateway", "")).unwrap();
        asked
    });
    let key: CommandKey = "k1".parse().unwrap();
    let create: Create =
        serde_json::from_value(json!({"id": client::card(&key), "title": "Flaky", "tags": []}))
            .unwrap();
    let http = Http::believing(server(&breaking.address), CALL, authority.der());

    let stop = Client::new(&http).create(&create, &key).unwrap_err();

    let asked = breaking.asked();
    assert!(
        asked.starts_with("post /v1/orgs/acme/cards http/1.1\r\n"),
        "{asked}"
    );
    assert!(asked.contains("\r\nidempotency-key: k1\r\n"), "{asked}");
    let said = said(&stop);
    assert_eq!(said["error"]["code"], "away", "{said}");
    assert_eq!(
        said["fix"],
        "Send the command again under the same key, `k1`, once the server answers: it is then answered from its receipt, and written once."
    );
}

/// A server that asks its callers for a certificate of their own ends a call as one that is not believed does, since the same call meets it again, and is told as what it is, whether it says so within the handshake or, as in version 1.3 of TLS, once the client's half is done and the call is sent.
///
/// Scenario: the client reads a card from a server that is believed and that takes no caller without a certificate that its authority signed; and then from one that ends the handshake by the alert that says the same, 116.
///
/// Expected behavior:
/// - the first server ended its own half of the handshake for want of a certificate, and so heard no call;
/// - each read is `usage`, saying that what answered asks for a certificate that the program has none of, with the fix to give an address that asks for none, or to have the server ask for none.
#[test]
fn a_server_that_asks_for_a_certificate_of_its_callers_is_told_as_one() {
    let authority = authority("the authority");
    let mut trusted = RootCertStore::empty();
    trusted.add(authority.der().clone()).unwrap();
    let callers = WebPkiClientVerifier::builder_with_provider(Arc::new(trusted), crypto())
        .build()
        .unwrap();
    let settings = judging(HOST, GOOD, &authority, callers);
    let after = Canned::taking("https", move |mut connection| {
        let mut tls = ServerConnection::new(Arc::new(settings)).unwrap();
        let ended = tls.complete_io(&mut connection).unwrap_err();
        // A connection that is closed with bytes unread is reset, and the alert may be lost with it, so what the client sent is read to its end.
        connection.read_to_end(&mut Vec::new()).ok();
        ended.to_string().into_bytes()
    });
    let within = Canned::taking("https", |mut connection| {
        let _ = connection.read(&mut [0; 4096]).unwrap();
        connection
            .write_all(b"\x15\x03\x03\x00\x02\x02\x74")
            .unwrap();
        b"the hello alone".to_vec()
    });

    for (asking, ended) in [
        (after, "peer sent no certificates"),
        (within, "the hello alone"),
    ] {
        let address = asking.address.clone();

        let met = read(&address, &authority, CALL);

        assert_eq!(asking.asked(), ended);
        assert_eq!(
            said(&met.map(|read| read.value).unwrap_err()),
            unbelieved(
                &address,
                "asks its callers for a certificate of their own, which this program has none of, so it took no call",
                "Give `FIRSTORDER_URL` an address at which the server asks for no certificate of its callers, or have it ask for none at this one: this program shows a server its token alone.",
            )
        );
    }
}
