// SPDX-License-Identifier: Apache-2.0
//! The one reader of an address that a person's code or cookie may be sent to, by itself and in an issuer's description.

use access_ports::suite::asked;
use access_ports::{Away, Issuer as _};
use firstorder_access_infrastructure::safe_address;
use firstorder_access_infrastructure::testing::issuer::{DESCRIPTION, StandIn, answer};
use serde_json::json;

/// An address is safe where its server alone reads what is sent to it, and holds no fragment, which the type that an address is read into would drop without a word.
///
/// Scenario: an address is read from one of `https`, with a path and a query, and one of `http` at a loopback address of each kind; then from one of `http` at another address, at `localhost`, and at a name that opens as a loopback address does; from one of `https` with a fragment, and with an empty one; from one of another scheme; and from a word.
///
/// Expected behavior:
/// - the first three are each read whole;
/// - the others are none.
#[test]
fn an_address_is_safe_where_its_server_alone_reads_what_is_sent() {
    for safe in [
        "https://id.example/one?pool=two",
        "http://127.0.0.1:8080/one",
        "http://[::1]:8080/one",
    ] {
        let read = safe_address(safe).map(|address| address.to_string());
        assert_eq!(read.as_deref(), Some(safe));
    }
    for other in [
        "http://192.0.2.1/one",
        "http://localhost:8080/one",
        "http://127.0.0.1.id.example/one",
        "https://id.example/one#two",
        "https://id.example/one#",
        "ftp://id.example/one",
        "id.example",
    ] {
        assert_eq!(safe_address(other), None, "{other}");
    }
}

/// A description that gives an address with a fragment is not taken, as RFC 6749 allows none there: what stands after a `#` is not sent, so that a browser would go to another address than the one that was given.
///
/// Scenario: a stand-in describes itself with a fragment on each of the three addresses that a description gives, one at a time, and a browser is to be sent to it each time.
///
/// Expected behavior:
/// - the issuer is unreadable each time.
#[tokio::test]
async fn a_description_that_gives_an_address_with_a_fragment_is_not_taken() {
    let stand_in = StandIn::publishing(&[]).await;
    let issuer = stand_in.issuer();

    for name in ["authorization_endpoint", "token_endpoint", "jwks_uri"] {
        let mut described = stand_in.described();
        described[name] = json!(format!("{}/one#two", stand_in.address()));
        stand_in.answers(DESCRIPTION, answer(200, &described));

        let sent = issuer.begin(&asked()).await;

        assert_eq!(sent, Err(Away::Unreadable), "{name}");
    }
}
