// SPDX-License-Identifier: Apache-2.0
//! A login to a database: which hosts it takes, and which it refuses.

use firstorder_aws::{Login, NoHost, Region};

/// Returns the made-up region of these tests.
fn region() -> Region {
    Region::read("eu-west-2").unwrap()
}

/// A host is a name of plain characters, or an address in numbers, an IPv6 one in its brackets.
///
/// Scenario: a name, one in capitals that ends in `.`, an IPv4 address, an IPv6 address in brackets, and a name of the form that an international one takes in a link, each made up.
///
/// Expected behavior:
/// - each makes a login.
#[test]
fn a_host_is_a_name_or_an_address_in_numbers() {
    for host in [
        "database.made-up.example",
        "DATABASE.made-up.example.",
        "127.0.0.1",
        "[::1]",
        "xn--bcher-kva.example",
    ] {
        assert!(
            Login::new(host, 5432, "a-made-up-user", region()).is_ok(),
            "{host:?}"
        );
    }
}

/// A text that holds more than a host, or that a link would not read as one, makes no login, since the host is written into the link that is signed.
///
/// Scenario: the empty text; a host with a scheme, a user, a port, a path, a query or a fragment; a space; an encoded `.`; brackets round no IPv6 address, and round one with a zone; an IPv6 address without brackets; numbers that are no IPv4 address; and a name that ends in a number.
///
/// Expected behavior:
/// - each is refused, with the sentence that says what a host is.
#[test]
fn a_text_that_holds_more_than_a_host_is_no_login() {
    for host in [
        "",
        "https://database.made-up.example",
        "user@database.made-up.example",
        "database.made-up.example:5432",
        "database.made-up.example/path",
        "database.made-up.example/?a=b",
        "database.made-up.example#fragment",
        "database made-up.example",
        "database%2Emade-up.example",
        "[not-an-address]",
        "[fe80::1%en0]",
        "::1",
        "1.2.3.4.5",
        "256.0.0.1",
        "database.123",
    ] {
        assert_eq!(
            Login::new(host, 5432, "a-made-up-user", region()),
            Err(NoHost),
            "{host:?}"
        );
    }
    assert_eq!(
        NoHost.to_string(),
        "A database's host is a name of letters, digits, `.`, `-` and `_`, or an address in numbers, an IPv6 one in its brackets as `[::1]`, with no port, and this text is none."
    );
}
