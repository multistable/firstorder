// SPDX-License-Identifier: Apache-2.0
//! Whoever is not signed in from a browser, by the built program: what they are told, which is one of a few things, by the address of the app's page that their browser is sent to or by the answer to a page that called; and which case it was, which the program's log alone says.

use access_api::{BACK, LOGIN, LOGOUT};
use access_infrastructure::testing::issuer::{DESCRIPTION, EXCHANGE, Signer, answer};
use serde_json::{Value, json};

use super::browsers::{Answered, Browser, Cell, REQUEST, SIGN_IN, SUBJECT, Sent};
use crate::calls::{ENDPOINTS, http, serving};
use crate::organisations::created;

/// What the page of signing in is told of a person who was not signed in at `acme`, whichever judgement refused them.
const NOBODY: &str = "/sign-in?org=acme&refused=not_signed_in";

/// What it is told where the issuer that `acme` signs in by is away.
const AWAY: &str = "/sign-in?org=acme&refused=away";

/// Returns the log lines of `cases`, each the level, the organisation and the case of whoever was not signed in, as [`Cell::told`] reads them.
fn lines(cases: &[(&str, Option<&str>, &str)]) -> Vec<[Value; 3]> {
    cases
        .iter()
        .map(|(level, org, case)| [json!(level), json!(org), json!(case)])
        .collect()
}

/// Whoever comes back as no browser that asked, or without what an issuer gives, is told one thing, to start again, whichever it was, and the issuer is asked nothing for any of them; and the program's log says which it was, and nothing that they brought.
///
/// Scenario: a browser asks to sign in to `acme`, and another does so twice. Then come back: the first with a state that no request has; one that keeps no cookie, with the state of the first's request; the other with the same, and with the state of the earlier of its own two; the first with the issuer's error in the place of a code, and words of its own beside; with a state and no code; with the state twice; with neither; with a state that is none; then the first as it should, for a code that the issuer refuses, and once more; and then the other from the later of its two, as it should.
///
/// Expected behavior:
/// - each is sent to the page of signing in, to start again, with the organisation where its state names one, and is given no cookie and keeps its own;
/// - the log holds one line for each, at `info`, of the case that this test writes out: of two that one browser asked, the earlier is no request of its own any more;
/// - the issuer was asked twice, once for each that came back as it should; and neither the log nor any address holds a word that the issuer's error wrote, a state or the issuer's code.
#[tokio::test]
async fn whoever_does_not_come_back_as_they_went_is_told_to_start_again() {
    let cell = Cell::of("comes back otherwise").await;
    let refusal = json!({"error": "invalid_grant"});
    cell.stand_in.answers(EXCHANGE, answer(400, &refusal));
    let (mut first, mut other) = (Browser::default(), Browser::default());
    let sent = first.asks(&cell);
    let (earlier, later) = (other.asks(&cell), other.asks(&cell));
    let kept = first.cookie(REQUEST).unwrap().to_owned();
    let (state, own) = (&sent.state, sent.back("okapicode"));
    let unknown = format!("{BACK}?state=acme_{}&code=okapicode", "s".repeat(43));
    let error = format!("{BACK}?error=access_denied&error_description=okapiwords&state={state}");
    let twice = format!("{BACK}?state={state}&state={state}&code=okapicode");

    let told = [
        first.goes(&cell, &unknown),
        Browser::default().goes(&cell, &own),
        other.goes(&cell, &own),
        other.goes(&cell, &earlier.back("okapicode")),
        first.goes(&cell, &error),
        first.goes(&cell, &format!("{BACK}?state={state}")),
        first.goes(&cell, &twice),
        first.goes(&cell, BACK),
        first.goes(&cell, &format!("{BACK}?state=okapistate&code=okapicode")),
        first.goes(&cell, &own),
        first.goes(&cell, &own),
        other.goes(&cell, &later.back("okapicode")),
    ];
    let asked = cell.stand_in.times(EXCHANGE).await;
    let (printed, refused) = cell.told().await;

    let nowhere = "/sign-in?refused=not_signed_in";
    let owed = [
        NOBODY, NOBODY, NOBODY, NOBODY, NOBODY, NOBODY, NOBODY, nowhere, nowhere, NOBODY, NOBODY,
        NOBODY,
    ];
    assert_eq!(told.each_ref().map(Answered::location), owed);
    assert!(told.iter().all(|told| told.header("set-cookie").is_empty()));
    assert_eq!(first.cookie(REQUEST), Some(kept.as_str()));
    let acme = Some("acme");
    let cases = [
        ("INFO", acme, "return_state"),
        ("INFO", acme, "return_browser"),
        ("INFO", acme, "return_browser"),
        ("INFO", acme, "return_browser"),
        ("INFO", acme, "issuer_error"),
        ("INFO", acme, "return_unread"),
        ("INFO", acme, "return_unread"),
        ("INFO", None, "return_unread"),
        ("INFO", None, "return_unread"),
        ("INFO", acme, "code_refused"),
        ("INFO", acme, "return_used"),
        ("INFO", acme, "code_refused"),
    ];
    assert_eq!(refused, lines(&cases));
    assert_eq!(asked, 2);
    assert!(!printed.contains("okapi"), "{printed}");
    assert!(!printed.contains(state.as_str()), "{printed}");
}

/// Whoever the issuer does not vouch for, and whoever it does vouch for and who is no member that may sign in, are told one thing, whether a member has their address or none, so that nobody learns from it who is a member; and an issuer that does not know the program, or that answers as no issuer does, is told as one that is away, while the log says that it is somebody's to mend.
///
/// Scenario: a browser asks to sign in to `acme` anew for each of these, and comes back: the issuer's token is signed by a key that it does not publish; is for another request; names an address that no member has; and names that of Grace, who was invited, though the browser showed no code. Then the issuer answers that it does not know the program; then an object with no token; and then that it cannot answer now.
///
/// Expected behavior:
/// - the first four are told that they were not signed in, by one address, which gives no reason, and the last three that the issuer is away;
/// - the log holds one line for each, of the case that this test writes out: at `error` where the issuer does not know the program or answers as none does, at `warn` where it cannot answer now, and at `info` for the rest;
/// - neither the log nor an address holds a person's address, their subject or a token.
#[tokio::test]
async fn whoever_their_issuer_does_not_make_a_member_is_told_one_thing() {
    let cell = Cell::of("no member").await;
    let mut browser = Browser::default();
    let mut told = Vec::new();
    let mut secrets = vec![SUBJECT.to_owned(), "@example.com".to_owned()];
    for case in ["key", "nonce", "stranger", "no code"] {
        let sent = browser.asks(&cell);
        let mut claims = cell.says_of_grace(&sent).await;
        match case {
            "nonce" => claims["nonce"] = json!("n".repeat(43)),
            "stranger" => claims["email"] = json!("stranger@example.com"),
            _ => {}
        }
        let mut token = cell.gives(&claims);
        if case == "key" {
            token = Signer::new("one").token(&claims);
            cell.stand_in.gives(&token);
        }
        told.push(browser.goes(&cell, &sent.back("one")));
        secrets.push(token);
    }
    let unknown = answer(401, &json!({"error": "invalid_client"}));
    let tokenless = answer(200, &json!({}));
    for says in [unknown, tokenless, answer(503, &json!({}))] {
        let sent = browser.asks(&cell);
        cell.stand_in.answers(EXCHANGE, says);
        told.push(browser.goes(&cell, &sent.back("one")));
    }
    let (printed, refused) = cell.told().await;

    let told: Vec<&str> = told.iter().map(Answered::location).collect();
    assert_eq!(told, [NOBODY, NOBODY, NOBODY, NOBODY, AWAY, AWAY, AWAY]);
    let acme = Some("acme");
    let cases = [
        ("INFO", acme, "token_signature"),
        ("INFO", acme, "token_nonce"),
        ("INFO", acme, "member_none"),
        ("INFO", acme, "invitation_code"),
        ("ERROR", acme, "program_refused"),
        ("ERROR", acme, "issuer_unreadable"),
        ("WARN", acme, "issuer_unreachable"),
    ];
    assert_eq!(refused, lines(&cases));
    for secret in secrets {
        assert!(!printed.contains(&secret), "{secret} is in: {printed}");
    }
}

/// Where the issuer, or the store, cannot be asked, whoever begins is told so, by both ways to begin, and nobody is signed out who may be signed in still.
///
/// Scenario: a browser goes to begin at `acme`, and a page of the program's begins with a code, while the issuer does not say where to send anybody; the issuer does again, and the database is removed, and both begin again; and a page signs out a browser that shows the cookie of a sign-in.
///
/// Expected behavior:
/// - by going there, the browser is sent to the page of signing in, which is told `away`, and then `busy`;
/// - the page is answered 503, `away`, and then `busy`;
/// - signing out is answered 503, `busy`, and takes no cookie back.
#[tokio::test]
async fn an_issuer_or_a_store_that_is_away_is_told_as_that() {
    let mut cell = Cell::of("away").await;
    let mut browser = Browser::default();
    let code = json!({"organisation": "acme", "code": cell.code}).to_string();
    let begin = format!("{LOGIN}?org=acme");
    let described = cell.stand_in.described();
    cell.stand_in.answers(DESCRIPTION, answer(503, &json!({})));

    let away = browser.goes(&cell, &begin);
    let page_away = browser.calls(&cell, LOGIN, &code);
    cell.stand_in.answers(DESCRIPTION, answer(200, &described));
    cell.is_without_its_store().await;
    let busy = browser.goes(&cell, &begin);
    let page_busy = browser.calls(&cell, LOGIN, &code);
    let held = format!("__Host-firstorder=acme_{}", "s".repeat(43));
    let shown = [("Sec-Fetch-Site", "same-origin"), ("Cookie", &held)];
    let out = Browser::default().sends(&cell, "POST", LOGOUT, &shown, "");
    cell.told().await;

    assert_eq!(away.location(), AWAY);
    assert_eq!(busy.location(), "/sign-in?org=acme&refused=busy");
    for (answered, owed) in [(page_away, "away"), (page_busy, "busy"), (out, "busy")] {
        let (status, answer) = answered.json();
        assert_eq!((status, &answer["error"]["code"]), (503, &json!(owed)));
        assert!(answered.header("set-cookie").is_empty(), "{}", answered.0);
    }
}

/// A sign-in that a store failed is told to its person alike, whichever store it was, and the program's log says whose, by that store's own code, so that whoever runs the program looks at the rows that are amiss.
///
/// Scenario: a page of the program's begins for Grace by the code of her invitation; the board's table of policies is given another name by hand, so that the line of her first sign-in has no policy to name, and her browser comes back from the issuer. The board's table has its name again, access's table of the requests to sign in is given another, and her browser goes to begin once more.
///
/// Expected behavior:
/// - each time the browser is sent to the page of signing in, which is told `bug`, and it holds no sign-in;
/// - the log holds one line for each, at `error`: of the case `board_corrupt`, and then of the case `access_corrupt`.
#[tokio::test]
async fn a_sign_in_that_a_store_failed_is_told_in_the_log_by_whose_store_it_was() {
    let cell = Cell::of("whose store").await;
    let mut browser = Browser::default();
    let code = json!({"organisation": "acme", "code": cell.code}).to_string();
    let (_, begun) = browser.calls(&cell, LOGIN, &code).json();
    let sent = Sent::read(begun["result"]["address"].as_str().unwrap());
    cell.gives(&cell.says_of_grace(&sent).await);
    let test = cell.test.as_ref().unwrap();

    let boards = "ALTER TABLE policies RENAME TO quokkas";
    test.kept(boards).await.unwrap();
    let back = browser.goes(&cell, &sent.back("one"));
    let accesss =
        "ALTER TABLE quokkas RENAME TO policies; ALTER TABLE sign_in_requests RENAME TO numbats";
    test.kept(accesss).await.unwrap();
    let again = browser.goes(&cell, &format!("{LOGIN}?org=acme"));
    let (printed, refused) = cell.told().await;

    for told in [back, again] {
        assert_eq!(told.location(), "/sign-in?org=acme&refused=bug");
    }
    assert_eq!(browser.cookie(SIGN_IN), None);
    let acme = Some("acme");
    let cases = [
        ("ERROR", acme, "board_corrupt"),
        ("ERROR", acme, "access_corrupt"),
    ];
    assert_eq!(refused, lines(&cases), "{printed}");
}

/// What a person wrote that is no organisation's id or no invitation's code is told as one that is not right, and what no person could have written is refused as a request that is not of the form; and nothing that was sent is said back.
///
/// Scenario: a browser goes to begin at an organisation whose id has a capital and a space; with no `org`; with two; and with another name beside it. A page of the program's begins with an id that is none; with a code that is none; with both; with a body that is no JSON, one with another field, one without the code, and one past the limit.
///
/// Expected behavior:
/// - the first is sent to the page of signing in, to start again, with no organisation in the address;
/// - an id that is none, a code that is none and both are refused `not_signed_in` by one answer, which gives no reason;
/// - each other is refused `bad_request`;
/// - no answer and no log line holds a word that was sent, and none gives a cookie.
#[tokio::test]
async fn what_a_browser_begins_by_that_does_not_read_is_never_said_back() {
    let cell = Cell::of("begins otherwise").await;
    let mut browser = Browser::default();
    let gone = browser.goes(&cell, &format!("{LOGIN}?org=Okapi%20one"));
    let mut told = Vec::new();
    for query in ["", "?org=okapi&org=okapi", "?org=okapi&okapi=1"] {
        told.push(browser.goes(&cell, &format!("{LOGIN}{query}")));
    }
    let code = cell.code.clone();
    for body in [
        json!({"organisation": "Okapi one", "code": code}).to_string(),
        json!({"organisation": "acme", "code": "okapicode"}).to_string(),
        json!({"organisation": "Okapi one", "code": "okapicode"}).to_string(),
        "okapi".to_owned(),
        json!({"organisation": "acme", "code": code, "okapi": 1}).to_string(),
        json!({"organisation": "okapi"}).to_string(),
        json!({"organisation": "acme", "code": "okapi".repeat(210)}).to_string(),
    ] {
        told.push(browser.calls(&cell, LOGIN, &body));
    }
    let (printed, refused) = cell.told().await;

    assert_eq!(gone.location(), "/sign-in?refused=not_signed_in");
    let answers: Vec<(u16, Value)> = told.iter().map(Answered::json).collect();
    let judged: Vec<(u16, &Value, &Value)> = answers
        .iter()
        .map(|(status, answer)| {
            (
                *status,
                &answer["error"]["code"],
                &answer["error"]["reason"],
            )
        })
        .collect();
    let (nobody, bad) = (json!("not_signed_in"), json!("bad_request"));
    let none = Value::Null;
    assert_eq!(judged[..3], [(422, &bad, &none); 3]);
    assert_eq!(judged[3..6], [(401, &nobody, &none); 3]);
    assert_eq!(answers[4..6], [answers[3].clone(), answers[3].clone()]);
    assert_eq!(judged[6..], [(422, &bad, &none); 4]);
    for text in told.iter().map(|told| told.0.as_str()).chain([&*printed]) {
        assert!(!text.to_lowercase().contains("okapi"), "{text}");
        assert!(!text.contains("set-cookie"), "{text}");
    }
    let cases = [
        ("INFO", None, "organisation_no_id"),
        ("INFO", None, "organisation_no_id"),
        ("INFO", Some("acme"), "invitation_no_code"),
        ("INFO", None, "organisation_no_id"),
    ];
    assert_eq!(refused, lines(&cases));
}

/// A program that is told of no issuer says so at each address of signing in, and how it is told of one, and reads nothing of who asks; and each of those paths answers another method as every path of the program does.
///
/// Scenario: a program that its line tells of no issuer is asked at each of the four addresses, with the cookie of a sign-in and with none; and then at each of the three paths by a method that it does not answer.
///
/// Expected behavior:
/// - each of the four is refused `bad_request`, alike with the cookie and without, by a fix that names the three flags;
/// - each of the three is refused `bad_request` too, by the fix of a method that no endpoint holds.
#[tokio::test]
async fn a_program_that_is_told_of_no_issuer_says_so_where_people_sign_in() {
    let (test, _, _) = created("told of no issuer").await;
    let (running, listen) = serving(&test, &[]);
    let held = format!("__Host-firstorder=acme_{}", "s".repeat(43));

    let begin = format!("{LOGIN}?org=acme");
    let asked = [
        ("GET", begin.as_str()),
        ("POST", LOGIN),
        ("GET", BACK),
        ("POST", LOGOUT),
    ];
    let told = asked.map(|(method, path)| {
        [&[][..], &[("Cookie", held.as_str())]]
            .map(|headers| http(listen, method, path, headers, ""))
    });
    let others = [("PUT", LOGIN), ("POST", BACK), ("GET", LOGOUT)];
    let nowhere = others.map(|(method, path)| http(listen, method, path, &[], ""));
    drop(running);
    test.remove().await.unwrap();

    for [with_none, with_one] in told {
        assert_eq!(with_one, with_none);
        let (status, answer) = with_none;
        assert_eq!(
            (status, &answer["error"]["code"]),
            (422, &json!("bad_request"))
        );
        assert_eq!(
            answer["fix"],
            "Run `serve --part front` with `--issuer`, `--client` and `--public-address`, for people to sign in to it from a browser."
        );
    }
    for (status, answer) in nowhere {
        assert_eq!(
            (status, &answer["error"]["code"]),
            (422, &json!("bad_request"))
        );
        assert_eq!(answer["fix"], ENDPOINTS);
    }
}
