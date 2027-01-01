// SPDX-License-Identifier: Apache-2.0
//! What the program asks of a person's browser over HTTP, and gives it: the address at which it reaches the program, the two cookies, and where a request of its comes from.

use std::net::SocketAddr;

use axum::http::{HeaderMap, HeaderName, HeaderValue, Uri};
use firstorder_http::{Cookie, PublicAddress, Stop, from_our_page};
use wire::Code;

/// Returns the headers of a request, each of `given` in its place, the same name twice where it is given twice.
fn headers(given: &[(&'static str, &str)]) -> HeaderMap {
    let mut headers = HeaderMap::new();
    for (name, value) in given {
        let value = HeaderValue::from_bytes(value.as_bytes()).unwrap();
        headers.append(HeaderName::from_static(name), value);
    }
    headers
}

/// Returns the public address of a program that people's browsers reach over TLS.
fn over_tls() -> PublicAddress {
    PublicAddress::read(&Uri::from_static("https://cards.example")).unwrap()
}

/// Returns the public address of a program that listens at `listened`, for the browsers of its own machine; none where there is none.
fn of_this_machine(listened: &str) -> Option<PublicAddress> {
    let listened: SocketAddr = listened.parse().unwrap();
    PublicAddress::of_this_machine(listened)
}

/// Returns the address of `/one` at the public address that `text` writes; none where it writes none.
fn one(text: &str) -> Option<String> {
    let address: Uri = text.parse().unwrap();
    PublicAddress::read(&address).map(|public| public.of("/one"))
}

/// A public address is a scheme and a host, with a port that is not the scheme's own, written as a browser writes where a page is from, whatever case and whatever port it was given with.
///
/// Scenario: the address of one path is asked for of a public address of `https` with no path; with a `/`; with capitals; with the port 443, with the port 8443 and with the port 80; of one of `http` at a loopback address with a port, with the port 80 and with none; and of one at an address of IPv6 that is written in full, in capitals, with two runs of zeros, and with one of IPv4 inside it.
///
/// Expected behavior:
/// - each gives the path after the scheme, the host in lower case, and the port where it is not the scheme's own;
/// - an address of IPv6 is in its shortest form, with no dot.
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
        ("http://[0:0:0:0:0:0:0:1]:7171", "http://[::1]:7171/one"),
        (
            "https://[2001:0DB8:0:0:1:0:0:1]",
            "https://[2001:db8::1:0:0:1]/one",
        ),
        (
            "https://[::ffff:192.0.2.1]",
            "https://[::ffff:c000:201]/one",
        ),
    ] {
        assert_eq!(one(given).as_deref(), Some(written), "{given}");
    }
}

/// An address that holds more than where the program is reached is no public address, since a browser would not send it back, or would ask the program's paths elsewhere.
///
/// Scenario: a public address is read from one with a path; with a query; with a user; with a port that is past the greatest, and with a `:` and no port; with a word in brackets; from one of another scheme; and from a path alone.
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
        "https://[cards]",
        "ftp://cards.example",
        "/cards",
    ] {
        assert_eq!(one(given), None, "{given}");
    }
}

/// Each cookie is given for this host alone, over TLS alone, to no script and to no page of another site, for as long as its giver says, and is taken back under the same name and in the same words; and neither is ever printed.
///
/// Scenario: each of the two is given with a value, the one of a sign-in for 30 days and the one of a request for 10 minutes; then each is taken back; and one is given a value that ends a line.
///
/// Expected behavior:
/// - each header is, word for word, what this test writes out, and is marked as one that nothing prints;
/// - each is taken back with no value, at once;
/// - the last is no cookie.
#[test]
fn each_cookie_is_given_and_taken_back_word_for_word() {
    let public = over_tls();
    let given = [
        public.sign_in().given("acme_one", 2_592_000).unwrap(),
        Cookie::REQUEST.given("two", 600).unwrap(),
        public.sign_in().taken_back().unwrap(),
        Cookie::REQUEST.taken_back().unwrap(),
    ];

    // As texts, since a header that nothing prints shows a failure of this test nothing either.
    assert_eq!(
        given.each_ref().map(|given| given.to_str().unwrap()),
        [
            "__Host-firstorder=acme_one; Secure; HttpOnly; SameSite=Lax; Path=/; Max-Age=2592000",
            "__Host-firstorder-request=two; Secure; HttpOnly; SameSite=Lax; Path=/; Max-Age=600",
            "__Host-firstorder=; Secure; HttpOnly; SameSite=Lax; Path=/; Max-Age=0",
            "__Host-firstorder-request=; Secure; HttpOnly; SameSite=Lax; Path=/; Max-Age=0",
        ]
    );
    assert!(given.iter().all(HeaderValue::is_sensitive));
    assert!(public.sign_in().given("one\r\ntwo", 1).is_err());
}

/// A cookie is read by its own name alone, whatever stands beside it, and one that a request shows twice is none, since no browser holds two of one of ours.
///
/// Scenario: a request shows both cookies between two of another program's, on one line; then on two lines; then each beside one of another program's that is no ASCII; then with a tab, and with nothing, before them; then the sign-in's alone, with an empty value; then one whose name has no `__Host-`, one whose name is another in capitals, and one whose name opens with a space that is not ASCII's; then the sign-in's twice, on one line and on two; then no cookie; and then the sign-in's with a value that is no text.
///
/// Expected behavior:
/// - each of the first four gives each cookie its own value;
/// - the empty one is an empty value, and no other name gives one;
/// - the ones shown twice give none, as no cookie does, and as the last does.
#[test]
fn a_cookie_is_read_by_its_own_name_and_once() {
    let public = over_tls();
    let read = |lines: &[&str]| {
        let lines: Vec<_> = lines.iter().map(|line| ("cookie", *line)).collect();
        let headers = headers(&lines);
        [public.sign_in(), &Cookie::REQUEST].map(|cookie| cookie.shown(&headers).map(str::to_owned))
    };
    let both = [Some("acme_one".to_owned()), Some("two".to_owned())];

    let line = "theme=dark; __Host-firstorder=acme_one; __Host-firstorder-request=two; last=1";
    assert_eq!(read(&[line]), both);
    assert_eq!(
        read(&[
            "__Host-firstorder-request=two",
            "__Host-firstorder=acme_one"
        ]),
        both
    );
    let beside = "name=José; __Host-firstorder-request=two; theme=é; __Host-firstorder=acme_one";
    assert_eq!(read(&[beside]), both);
    let spaced = "last=1;\t__Host-firstorder=acme_one;__Host-firstorder-request=two";
    assert_eq!(read(&[spaced]), both);
    assert_eq!(read(&["__Host-firstorder="]), [Some(String::new()), None]);
    for lines in [
        ["firstorder=acme_one"].as_slice(),
        &["__host-firstorder=acme_one"],
        &["last=1; \u{3000}__Host-firstorder=acme_one"],
        &["__Host-firstorder=acme_one; __Host-firstorder=acme_two"],
        &["__Host-firstorder=acme_one", "__Host-firstorder=acme_one"],
        &[],
    ] {
        assert_eq!(read(lines), [None, None], "{lines:?}");
    }
    let mut no_text = HeaderMap::new();
    let value = HeaderValue::from_bytes(b"__Host-firstorder=\xff").unwrap();
    no_text.insert("cookie", value);
    assert_eq!(public.sign_in().shown(&no_text), None);
}

/// A program that one machine alone reaches is at a loopback address, over plain HTTP; one that listens at any other has no such public address, since another machine might reach it.
///
/// Scenario: the public address is asked for of a program that listens at a loopback address of IPv4, on a port; at another of them, on the port of `http` itself; at that of IPv6; at every address of the machine, of either sort; at one of a network; and at a loopback one of IPv4 that is written as one of IPv6.
///
/// Expected behavior:
/// - each of the first three is where a browser of the machine asks for the program's paths;
/// - none of the others has one.
#[test]
fn a_program_that_one_machine_reaches_is_at_a_loopback_address() {
    for (listened, written) in [
        ("127.0.0.1:7171", Some("http://127.0.0.1:7171/one")),
        ("127.0.0.2:80", Some("http://127.0.0.2/one")),
        ("[::1]:7171", Some("http://[::1]:7171/one")),
        ("0.0.0.0:7171", None),
        ("[::]:7171", None),
        ("192.0.2.1:7171", None),
        ("[::ffff:127.0.0.1]:7171", None),
    ] {
        let public = of_this_machine(listened);
        let read = public.map(|public| public.of("/one"));
        assert_eq!(read.as_deref(), written, "{listened}");
    }
}

/// The cookie of a sign-in at one machine's own address is named by the port, is given over plain HTTP, to no script and to no page of another site, and is read by that name alone, so that two programs on one machine sign nobody out of the other.
///
/// Scenario: the public addresses of two programs on one machine are asked for their cookies: that of the first is given for 30 days and taken back; a browser that is signed in at both sends both cookies to each; and then it sends the first program the second's alone, and the one of a program that is reached over TLS.
///
/// Expected behavior:
/// - each header is, word for word, what this test writes out, with neither `Secure` nor `__Host-`, and is marked as one that nothing prints;
/// - each program reads its own cookie of the two;
/// - the first reads neither of the last two.
#[test]
fn the_cookie_of_one_machines_program_is_named_by_its_port() {
    let one = of_this_machine("127.0.0.1:7171").unwrap();
    let two = of_this_machine("127.0.0.1:7172").unwrap();

    let given = [
        one.sign_in().given("local_one", 2_592_000).unwrap(),
        one.sign_in().taken_back().unwrap(),
    ];
    assert_eq!(
        given.each_ref().map(|given| given.to_str().unwrap()),
        [
            "firstorder-7171=local_one; HttpOnly; SameSite=Lax; Path=/; Max-Age=2592000",
            "firstorder-7171=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0",
        ]
    );
    assert!(given.iter().all(HeaderValue::is_sensitive));

    let both = headers(&[(
        "cookie",
        "firstorder-7171=local_one; firstorder-7172=local_two",
    )]);
    assert_eq!(one.sign_in().shown(&both), Some("local_one"));
    assert_eq!(two.sign_in().shown(&both), Some("local_two"));

    for others in ["firstorder-7172=local_two", "__Host-firstorder=acme_one"] {
        let others = headers(&[("cookie", others)]);
        assert_eq!(one.sign_in().shown(&others), None, "{others:?}");
    }
}

/// A write is taken from a page of the program's own alone, as the browser says it: by `Sec-Fetch-Site` where it sends one, whatever the `Origin` says, and by an `Origin` that is the public address, character by character, where it sends none.
///
/// Scenario: at the public address `https://cards.example`, a request says that its page is of the same origin; the same beside an `Origin` elsewhere; that it is of the same site, of another, and of none; that it is of the same origin and of another site, in one request; nothing but an `Origin` that is the public address; one with a port, one of `http`, one of another host, and `null`; the right one twice; and nothing.
///
/// Expected behavior:
/// - the first two, and the `Origin` that is the public address, are taken;
/// - each other is refused `bad_request`, by one sentence and one fix.
#[test]
fn a_write_is_taken_from_a_page_of_the_programs_own_alone() {
    const SITE: &str = "sec-fetch-site";
    const ORIGIN: &str = "origin";
    let public = over_tls();
    let refused = Stop::new(
        Code::BadRequest,
        "The request does not say that it comes from a page of the program's own, and a browser may send its person's cookie with what another page asks for.",
        "Make the request from a page that the program serves, opened at its public address, so that the browser says `Sec-Fetch-Site: same-origin`, or names that address as the `Origin`.",
    );

    for ours in [
        [(SITE, "same-origin")].as_slice(),
        &[(SITE, "same-origin"), (ORIGIN, "https://other.example")],
        &[(ORIGIN, "https://cards.example")],
    ] {
        assert_eq!(from_our_page(&headers(ours), &public), Ok(()), "{ours:?}");
    }
    for others in [
        [(SITE, "same-site")].as_slice(),
        &[(SITE, "cross-site")],
        &[(SITE, "cross-site"), (ORIGIN, "https://cards.example")],
        &[(SITE, "none")],
        &[(SITE, "same-origin"), (SITE, "cross-site")],
        &[(ORIGIN, "https://cards.example:8443")],
        &[(ORIGIN, "http://cards.example")],
        &[(ORIGIN, "https://other.example")],
        &[(ORIGIN, "null")],
        &[
            (ORIGIN, "https://cards.example"),
            (ORIGIN, "https://cards.example"),
        ],
        &[],
    ] {
        let judged = from_our_page(&headers(others), &public);
        assert_eq!(judged, Err(refused.clone()), "{others:?}");
    }
}
