// SPDX-License-Identifier: Apache-2.0
//! The one credential that a request shows: a token, a browser's sign-in, neither, or two, which is refused.

use axum::http::{HeaderMap, HeaderName, HeaderValue, Uri};
use firstorder_http::{PublicAddress, Shown, Stop, shown};
use wire::Code;

/// The header that shows a token.
const TOKEN: &str = "authorization";

/// The header that shows a cookie.
const COOKIE: &str = "cookie";

/// Returns the headers of a request, each of `given` in its place.
fn headers(given: &[(&'static str, &[u8])]) -> HeaderMap {
    let mut headers = HeaderMap::new();
    for (name, value) in given {
        let value = HeaderValue::from_bytes(value).unwrap();
        headers.append(HeaderName::from_static(name), value);
    }
    headers
}

/// Returns the address at which browsers reach the program of these tests.
fn public() -> PublicAddress {
    PublicAddress::read(&Uri::from_static("https://cards.example")).unwrap()
}

/// Returns what a request with the headers `given` shows to a program that browsers reach at `public`, by its sort and its text, where it comes from a page of the program's own.
fn sorted(
    given: &[(&'static str, &[u8])],
    public: Option<&PublicAddress>,
) -> Result<(&'static str, String), Stop> {
    let mut headers = headers(given);
    headers.insert("sec-fetch-site", HeaderValue::from_static("same-origin"));
    Ok(match shown(&headers, public)? {
        Shown::Token(text) => ("token", text.to_owned()),
        Shown::SignIn(browser) => ("sign-in", browser.held()?.to_owned()),
        Shown::Nothing => ("nothing", String::new()),
    })
}

/// A request shows a token as `Authorization: Bearer <token>` and in no other form; and one whose bytes are no text is a token still, by the empty text, which signs nobody in.
///
/// Scenario: the headers of a request hold no `Authorization`; then one of `Bearer fo_laptop_1`; of the same with a small `b`; of `Basic fo_laptop_1`; of the token alone; and of `Bearer` and a byte that is no text.
///
/// Expected behavior:
/// - the second shows the token `fo_laptop_1`, and the last a token whose text is empty;
/// - each other shows nothing.
#[test]
fn a_token_is_shown_as_a_bearers_alone() {
    let nothing = || Ok(("nothing", String::new()));
    let public = public();
    let sorted = |given: &[_]| sorted(given, Some(&public));

    assert_eq!(sorted(&[]), nothing());
    for (value, read) in [
        (
            b"Bearer fo_laptop_1".as_slice(),
            Ok(("token", "fo_laptop_1".to_owned())),
        ),
        (b"bearer fo_laptop_1", nothing()),
        (b"Basic fo_laptop_1", nothing()),
        (b"fo_laptop_1", nothing()),
        (b"Bearer \xFF", Ok(("token", String::new()))),
    ] {
        assert_eq!(sorted(&[(TOKEN, value)]), read, "{value:?}");
    }
}

/// A request that shows a token and a browser's sign-in is refused whichever comes first, and on whichever line of its header the token stands, and so is one that shows two tokens, since each says who calls; and a header of a token's that holds none, as a proxy's own name and password, refuses no browser.
///
/// Scenario: a request shows the cookie of a sign-in; that and a live laptop's token, in either order; the two with an `Authorization` of `Basic` before the token's; the cookie and a token whose bytes are no text; two tokens; the cookie and that `Basic` alone; and the token beside the cookie of a request to sign in, which signs nobody in.
///
/// Expected behavior:
/// - the first and the seventh show the sign-in, by the cookie's value;
/// - the four that show both, and the one that shows two tokens, are refused `bad_request`, in the sentences and with the fixes that this test writes out;
/// - the last shows the token.
#[test]
fn a_request_that_shows_two_credentials_is_refused() {
    let cookie = (COOKIE, b"last=1; __Host-firstorder=acme_one".as_slice());
    let token = (TOKEN, b"Bearer fo_laptop_1".as_slice());
    let both = Err(Stop::new(
        Code::BadRequest,
        "The request shows a token and a browser's sign-in, and each says who calls, so neither is taken.",
        "Send one of the two: a page of the program's own sends the cookie alone, and any other program its token alone.",
    ));
    let two = Err(Stop::new(
        Code::BadRequest,
        "The request shows two tokens, and each says who calls, so neither is taken.",
        "Send one token alone, that of whoever calls.",
    ));
    let basic = (TOKEN, b"Basic fo_laptop_1".as_slice());
    let signed_in = || Ok(("sign-in", "acme_one".to_owned()));
    let asking = (COOKIE, b"__Host-firstorder-request=two".as_slice());
    let public = public();

    for (given, read) in [
        ([cookie].as_slice(), signed_in()),
        (&[token, cookie], both.clone()),
        (&[cookie, token], both.clone()),
        (&[basic, token, cookie], both.clone()),
        (&[cookie, (TOKEN, b"Bearer \xFF")], both),
        (&[token, (TOKEN, b"Bearer fo_laptop_2")], two),
        (&[cookie, basic], signed_in()),
        (&[token, asking], Ok(("token", "fo_laptop_1".to_owned()))),
    ] {
        let shown = sorted(given, Some(&public));
        assert_eq!(shown, read, "{given:?}");
    }
}

/// The cookie of a sign-in that is read is the one of the public address that the program is told of, and no other is, so that nothing reads past the name that the host gives.
///
/// Scenario: a program that one machine alone reaches, on the port 7171, is shown its own cookie of a sign-in; then the one of a program that is reached over TLS; then that of its neighbour on the port 7172; and a program that is reached over TLS is shown the first.
///
/// Expected behavior:
/// - the first shows the sign-in, by the cookie's value;
/// - each other shows nothing.
#[test]
fn the_cookie_that_is_read_is_the_public_addresss_own() {
    let machines = PublicAddress::of_this_machine(([127, 0, 0, 1], 7171).into()).unwrap();
    let over_tls = public();
    let own = (COOKIE, b"firstorder-7171=local_one".as_slice());
    let others = [
        (COOKIE, b"__Host-firstorder=acme_one".as_slice()),
        (COOKIE, b"firstorder-7172=local_two"),
    ];

    let read = sorted(&[own], Some(&machines));
    assert_eq!(read, Ok(("sign-in", "local_one".to_owned())));
    for (given, public) in [
        (others[0], &machines),
        (others[1], &machines),
        (own, &over_tls),
    ] {
        let read = sorted(&[given], Some(public));
        assert_eq!(read, Ok(("nothing", String::new())), "{given:?}");
    }
}

/// Where nobody signs in to the program from a browser, no cookie is read: one alone is as nothing, and one beside a token refuses nothing.
///
/// Scenario: a program that is told of no address at which browsers reach it is shown the cookie of a sign-in; and then that beside a token.
///
/// Expected behavior:
/// - the first shows nothing, and the second the token.
#[test]
fn no_cookie_is_read_where_nobody_signs_in_from_a_browser() {
    let cookie = (COOKIE, b"__Host-firstorder=acme_one".as_slice());
    let token = (TOKEN, b"Bearer fo_laptop_1".as_slice());

    let read = [[cookie].as_slice(), &[cookie, token]].map(|given| sorted(given, None));
    let token = ("token", "fo_laptop_1".to_owned());
    assert_eq!(read, [Ok(("nothing", String::new())), Ok(token)]);
}
