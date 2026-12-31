// SPDX-License-Identifier: Apache-2.0
//! What the program asks of a person's browser over HTTP: the address at which it reaches the program.

use axum::http::Uri;
use firstorder_http::PublicAddress;

/// Returns the address of `/one` at the public address that `text` writes; none where it writes none.
fn one(text: &str) -> Option<String> {
    let address: Uri = text.parse().unwrap();
    PublicAddress::read(&address).map(|public| public.of("/one"))
}

/// A public address is a scheme and a host, with a port that is not the scheme's own, written as a browser writes where a page is from, whatever case and whatever port it was given with.
///
/// Scenario: the address of one path is asked for of a public address of `https` with no path; with a `/`; with capitals; with the port 443, with the port 8443 and with the port 80; and of one of `http` at a loopback address with a port, with the port 80 and with none.
///
/// Expected behavior:
/// - each gives the path after the scheme, the host in lower case, and the port where it is not the scheme's own.
#[test]
fn a_public_address_is_written_as_a_browser_writes_where_a_page_is_from() {
    for (given, written) in [
        ("https://cards.example", "https://cards.example/one"),
        ("https://cards.example/", "https://cards.example/one"),
        ("HTTPS://Cards.EXAMPLE", "https://cards.example/one"),
        ("https://cards.example:443", "https://cards.example/one"),
        (
            "https://cards.example:8443",
            "https://cards.example:8443/one",
        ),
        ("https://cards.example:80", "https://cards.example:80/one"),
        ("http://127.0.0.1:7171", "http://127.0.0.1:7171/one"),
        ("http://127.0.0.1:80", "http://127.0.0.1/one"),
        ("http://[::1]", "http://[::1]/one"),
    ] {
        assert_eq!(one(given).as_deref(), Some(written), "{given}");
    }
}

/// An address that holds more than where the program is reached is no public address, since a browser would not send it back, or would ask the program's paths elsewhere.
///
/// Scenario: a public address is read from one with a path; with a query; with a user; with a port that is past the greatest, and with a `:` and no port; from one of another scheme; and from a path alone.
///
/// Expected behavior:
/// - none is one.
#[test]
fn an_address_that_holds_more_than_where_the_program_is_reached_is_no_public_address() {
    for given in [
        "https://cards.example/cards",
        "https://cards.example/?org=acme",
        "https://keeper@cards.example",
        "https://cards.example:65536",
        "https://cards.example:",
        "ftp://cards.example",
        "/cards",
    ] {
        assert_eq!(one(given), None, "{given}");
    }
}
