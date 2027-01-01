// SPDX-License-Identifier: Apache-2.0
//! The one credential that a request shows: a token, a browser's sign-in, neither, or two, which is refused; and whose the request then is, by what its endpoint looks each up in.

use std::sync::Mutex;

use axum::http::{HeaderMap, HeaderName, HeaderValue, Uri};
use firstorder_http::{PublicAddress, Shown, Stop, shown, whose};
use wire::{Code, Refusal};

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

/// What a request shows that comes from a page of the program's own.
const OURS: (&str, &[u8]) = ("sec-fetch-site", b"same-origin");

/// Why a browser is signed in as nobody at an endpoint of these tests.
enum Nobody {
    /// Its sign-in is there no more.
    Gone,
    /// It is signed in to another organisation than the path names.
    Elsewhere,
}

impl Nobody {
    /// Returns the refusal, in the endpoint's words.
    fn refusal(self) -> Refusal {
        match self {
            Self::Gone => Refusal::new(Code::NotSignedIn, "There is no such sign-in."),
            Self::Elsewhere => Refusal::new(Code::NoOrganisation, "The sign-in is another's."),
        }
    }
}

/// Returns whose a request with the headers `given` is, at an endpoint of `acme` that browsers reach at `public`, and what the endpoint was asked on the way, in its order: to read what a browser holds, an organisation's id, `_` and a secret, whose organisation must be `acme`; to find whose the secret is, which is Grace's for `one`, nobody's for `gone`, and not said for any other, since the store is busy; and whose a token is, which is her laptop's for `fo_laptop_1`, and nobody's for any other.
async fn asked(
    given: &[(&'static str, &[u8])],
    public: Option<&PublicAddress>,
) -> (Result<&'static str, Stop>, Vec<String>) {
    let headers = headers(given);
    let steps = Mutex::new(Vec::new());
    let step = |what: &str, of: &str| steps.lock().unwrap().push(format!("{what} {of}"));
    let found = whose(
        &headers,
        public,
        |held| {
            step("read", held);
            let (organisation, secret) = held.split_once('_').ok_or(Nobody::Gone)?;
            let own = organisation == "acme";
            own.then_some(secret).ok_or(Nobody::Elsewhere)
        },
        async |secret| {
            step("find", secret);
            match secret {
                "one" => Ok(Ok("Grace, at a page")),
                "gone" => Ok(Err(Nobody::Gone)),
                _ => Err(Stop::new(Code::Busy, "The store is busy.", "Ask again.")),
            }
        },
        Nobody::refusal,
        async |text| {
            step("token", text);
            let own = (text == "fo_laptop_1").then_some("Grace's laptop");
            own.ok_or_else(|| Stop::new(Code::TokenEnded, "It has ended.", "Show another."))
        },
        (
            Refusal::new(Code::NotSignedIn, "The request shows nothing."),
            "Show a token.",
        ),
    )
    .await;
    (found, steps.into_inner().unwrap())
}

/// A request is of whomever the endpoint finds by the one credential that it shows, and nothing is asked of the other: a token by its text, and a browser's sign-in by what was read of it. What the endpoint refuses, or fails with, as it looks one up, is answered as it gave it.
///
/// Scenario: an endpoint of `acme`, from a page of the program's own, is shown Grace's sign-in, and one that its store does not look up, being busy; and, from no page, her laptop's token, and another.
///
/// Expected behavior:
/// - the first is Grace at a page, and the third Grace's laptop;
/// - the second and the fourth are the endpoint's own refusals, with its own fixes;
/// - what a browser holds is read first and then found by its secret, and a token is asked once.
#[tokio::test]
async fn a_request_is_of_whom_its_one_credential_is_found_to_be() {
    let public = public();
    let sign_in = |held: &'static [u8]| [OURS, (COOKIE, held)];
    let page = sign_in(b"__Host-firstorder=acme_one");
    let busy = sign_in(b"__Host-firstorder=acme_slow");
    let laptop = [(TOKEN, b"Bearer fo_laptop_1".as_slice())];
    let another = [(TOKEN, b"Bearer fo_laptop_2".as_slice())];

    let mut answers = Vec::new();
    for given in [&page[..], &busy, &laptop, &another] {
        answers.push(asked(given, Some(&public)).await);
    }

    let steps = |steps: &[&str]| steps.iter().map(|step| (*step).to_owned()).collect();
    let refused = |code, message, fix| Err(Stop::new(code, message, fix));
    assert_eq!(
        answers,
        [
            (
                Ok("Grace, at a page"),
                steps(&["read acme_one", "find one"])
            ),
            (
                refused(Code::Busy, "The store is busy.", "Ask again."),
                steps(&["read acme_slow", "find slow"]),
            ),
            (Ok("Grace's laptop"), steps(&["token fo_laptop_1"])),
            (
                refused(Code::TokenEnded, "It has ended.", "Show another."),
                steps(&["token fo_laptop_2"]),
            ),
        ]
    );
}

/// A request that shows two credentials is of nobody, and the endpoint is asked of neither: nothing takes it by the one of them.
///
/// Scenario: an endpoint of `acme`, from a page of the program's own, is shown Grace's sign-in beside her laptop's token, each of which it knows.
///
/// Expected behavior:
/// - it is refused `bad_request`, in the sentence and with the fix that this test writes out;
/// - the endpoint was asked nothing.
#[tokio::test]
async fn a_request_that_shows_two_credentials_is_of_nobody_and_neither_is_looked_up() {
    let both = [
        OURS,
        (COOKIE, b"__Host-firstorder=acme_one"),
        (TOKEN, b"Bearer fo_laptop_1"),
    ];

    let answer = asked(&both, Some(&public())).await;

    let refused = Stop::new(
        Code::BadRequest,
        "The request shows a token and a browser's sign-in, and each says who calls, so neither is taken.",
        "Send one of the two: a page of the program's own sends the cookie alone, and any other program its token alone.",
    );
    assert_eq!(answer, (Err(refused), Vec::new()));
}

/// A browser's sign-in is looked up once it is held to the path's organisation, and never before; and what its person does where it signs nobody in there is said here, in the same words at every endpoint, whichever step refused it.
///
/// Scenario: an endpoint of `acme` is shown, from a page elsewhere, a sign-in; and, from a page of the program's own, one of `beta`, and one of `acme` that is there no more.
///
/// Expected behavior:
/// - the first is refused `bad_request` with nothing of it read, and the second `no_organisation` once it was read and with nothing looked up;
/// - the third is refused `not_signed_in` once it was looked up;
/// - the sentences of the last two are the endpoint's, and their fixes those that this test writes out.
#[tokio::test]
async fn a_sign_in_is_held_to_the_paths_organisation_before_it_is_looked_up() {
    let public = public();
    let abroad = ("sec-fetch-site", b"cross-site".as_slice());
    let of_beta = (COOKIE, b"__Host-firstorder=beta_one".as_slice());
    let ended = (COOKIE, b"__Host-firstorder=acme_gone".as_slice());

    let from_abroad = asked(&[abroad, ended], Some(&public)).await;
    let of_beta = asked(&[OURS, of_beta], Some(&public)).await;
    let ended = asked(&[OURS, ended], Some(&public)).await;

    let unasked = Stop::new(
        Code::BadRequest,
        "The request does not say that it comes from a page of the program's own, and a browser may send its person's cookie with what another page asks for.",
        "Make the request from a page that the program serves, opened at its public address, so that the browser says `Sec-Fetch-Site: same-origin`, or names that address as the `Origin`.",
    );
    assert_eq!(from_abroad, (Err(unasked), Vec::new()));
    let another = Stop::of(
        Nobody::Elsewhere.refusal(),
        "Name the organisation that the browser is signed in to, which is one at a time, or sign in to the other, at the program's own page of signing in.",
    );
    assert_eq!(of_beta, (Err(another), vec!["read beta_one".to_owned()]));
    let again = Stop::of(
        Nobody::Gone.refusal(),
        "Sign in again, at the program's own page of signing in, with the organisation.",
    );
    let steps = ["read acme_gone", "find gone"].map(str::to_owned).to_vec();
    assert_eq!(ended, (Err(again), steps));
}

/// A request that shows nothing is refused in the endpoint's own words, and its fix says what a person at a page does after what whoever calls with a token does, where people sign in from a browser, and only there.
///
/// Scenario: an endpoint is shown nothing, by a program that browsers reach, and by one that nobody signs in to from a browser; and the second is shown the cookie of a sign-in.
///
/// Expected behavior:
/// - each is refused in the endpoint's sentence, and the endpoint was asked nothing;
/// - the fix of the first ends with how a person at a page signs in, and the two others' is the endpoint's alone.
#[tokio::test]
async fn a_request_that_shows_nothing_is_told_how_a_page_signs_in_where_one_does() {
    let public = public();
    let cookie = [OURS, (COOKIE, b"__Host-firstorder=acme_one".as_slice())];

    let answers = [
        asked(&[], Some(&public)).await,
        asked(&[], None).await,
        asked(&cookie, None).await,
    ];

    let refused = |fix: &str| {
        let refusal = Refusal::new(Code::NotSignedIn, "The request shows nothing.");
        (Err(Stop::of(refusal, fix)), Vec::new())
    };
    let page = "Show a token; or, at a page, sign in, at the program's own page of signing in, with the organisation.";
    let token = "Show a token.";
    assert_eq!(answers, [refused(page), refused(token), refused(token)]);
}
