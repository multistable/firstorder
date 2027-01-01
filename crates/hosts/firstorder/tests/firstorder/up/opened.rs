// SPDX-License-Identifier: Apache-2.0
//! How the person who runs `up` is signed in from a browser of their own machine: by the address that `up` says at their terminal, once, and at no other program; what they then do that their laptop may not; and what `up` says, and answers, where no terminal reads it.

use std::net::SocketAddr;

use access_api::{BACK, LOGIN, LOGOUT};
use cli::LOG_VARIABLE;
use pg::TestDatabase;
use serde_json::{Value, json};
use wire::endpoints::CALLER_AT;

use super::credentials::held;
use super::{Folder, empty};
use crate::calls::{CARD, answer_text, by, cards_of, http, pairs, parsed};
use crate::handed::address_as;
use crate::logged::logged;
use crate::running::Running;
use crate::schema::admitted;
use crate::serve::{LOCAL, LOOPBACK, SAYINGS, VARIABLE, front, halted, started};

/// What a browser says of a request that a page of the program's own makes.
const OURS: (&str, &str) = ("Sec-Fetch-Site", "same-origin");

/// The path of the settings of `local`.
const SETTINGS: &str = "/v1/orgs/local/settings";

/// Runs `up` in `folder` by `ada`, on `test`, at a terminal, with every line of the program's log asked for, until it says where she signs in; and returns it, with where it listens and the code that is in that address after its `#`, whose each other part it holds to what `up` says.
fn at_a_terminal(test: &TestDatabase, folder: &Folder) -> (Running, SocketAddr, String) {
    let mut command = folder.up("ada");
    command.env(LOG_VARIABLE, "trace");
    test.hand_to(&mut command, VARIABLE);
    let mut running = Running::at_a_terminal(&mut command);
    let [listening, opens] = [(); 2].map(|()| {
        let line = running.line().expect("the program says a line in time");
        let said: Value = serde_json::from_str(&line).unwrap();
        assert!(admitted(SAYINGS, &said), "{line}");
        said
    });
    assert_eq!(listening["said"], "listening", "{listening}");
    assert_eq!(opens["said"], "opens", "{opens}");
    let listen = listening["address"].as_str().unwrap();
    let address = opens["address"].as_str().unwrap();
    let code = address
        .strip_prefix(&format!("http://{listen}/sign-in?org={LOCAL}#"))
        .unwrap_or_else(|| panic!("{opens}"));
    (running, listen.parse().unwrap(), code.to_owned())
}

/// Shows `code` for `local` at `listen`, as the app's page of signing in does, and returns the whole text of the answer.
fn shows(listen: SocketAddr, code: &str) -> String {
    shows_from(OURS, listen, code)
}

/// Shows `code` for `local` at `listen`, from a page of which the browser says `site`, and returns the whole text of the answer.
fn shows_from(site: (&str, &str), listen: SocketAddr, code: &str) -> String {
    let body = json!({"organisation": LOCAL, "code": code}).to_string();
    answer_text(listen, "POST", LOGIN, &[site], &body)
}

/// Returns what the answer `text` tells a person who is not signed in: its status, and the code, the sentence and the fix of its refusal.
fn told(text: &str) -> Value {
    let (status, refused) = parsed(text);
    let error = &refused["error"];
    json!([status, error["code"], error["message"], refused["fix"]])
}

/// Returns what the answer `text` gives a browser to keep: the header `set-cookie`, where it has one.
fn given(text: &str) -> Option<&str> {
    text.lines()
        .find_map(|line| line.strip_prefix("set-cookie: "))
}

/// Signs in at `listen` by `code`, and returns the cookie of the sign-in, by its name and its value, as a browser shows it.
fn signs_in(listen: SocketAddr, code: &str) -> String {
    let text = shows(listen, code);
    let cookie = given(&text).unwrap_or_else(|| panic!("nobody is signed in: {text}"));
    cookie.split("; ").next().unwrap().to_owned()
}

/// Sends `method` to `path` at `listen` with `said` and `body`, as a page of the program's own does in the browser that keeps `cookie`, and returns the status and the code of its refusal, where it is refused.
fn from_a_page(
    listen: SocketAddr,
    cookie: &str,
    (method, path): (&str, &str),
    said: &[(&str, &str)],
    body: &str,
) -> (u16, Value) {
    let mut headers = vec![OURS, ("Cookie", cookie)];
    headers.extend(said);
    let (status, answer) = http(listen, method, path, &headers, body);
    (status, answer["error"]["code"].clone())
}

/// The person who runs `up` at a terminal opens the address that it says, once, and is signed in as themselves, by a cookie that is named by the port and that every browser keeps; whoever opens it after is told that it was used; and they sign out as at any program.
///
/// Scenario: `ada` runs `up` at a terminal on an empty database, with every line of its log asked for. A page shows the code of the address that it says, and then shows it again; the browser that was signed in asks who it is signed in as, reads the settings, signs out, and reads them again; and `up` is stopped.
///
/// Expected behavior:
/// - the first is answered with the program's first page, and with the cookie `firstorder-` and the port, which no script reads, no page of another site sends and the browser keeps for 30 days, and which is not `Secure`;
/// - the second is 401 `not_signed_in`, in the sentence and with the fix that this test writes out, and gives no cookie;
/// - the browser is told that whoever calls is a person at a page, `ada@localhost`;
/// - the settings are 200, and 401 once the browser signed out, which takes that cookie back;
/// - `up` answers after no line more, and its log says at `info` that the code was used, and holds it nowhere.
#[tokio::test]
async fn the_person_who_runs_up_at_a_terminal_signs_in_once_and_out() {
    let test = empty().await;
    let folder = Folder::repository("opened");

    let (running, listen, code) = at_a_terminal(&test, &folder);
    let (first, second) = (shows(listen, &code), shows(listen, &code));
    let cookie = given(&first).unwrap_or_default().to_owned();
    let kept = cookie.split("; ").next().unwrap().to_owned();
    let (_, who) = http(
        listen,
        "GET",
        CALLER_AT.path,
        &[OURS, ("Cookie", &kept)],
        "",
    );
    let reads = || from_a_page(listen, &kept, ("GET", SETTINGS), &[], "");
    let read = reads();
    let out = answer_text(listen, "POST", LOGOUT, &[OURS, ("Cookie", &kept)], "");
    let after = reads();
    let (exit, answer, said, errors) = halted(running, "TERM");
    test.remove().await.unwrap();

    let name = format!("firstorder-{}", listen.port());
    let (status, page) = parsed(&first);
    assert_eq!((status, &page["result"]), (200, &json!({"address": "/"})));
    let value = kept.strip_prefix(&format!("{name}=local_")).unwrap();
    assert_eq!(value.len(), 43, "{value}");
    let owed = format!("{kept}; HttpOnly; SameSite=Lax; Path=/; Max-Age=2592000");
    assert_eq!(cookie, owed);
    assert_eq!(
        told(&second),
        json!([
            401,
            "not_signed_in",
            "This address was used already. If that was not you, somebody is signed in as you.",
            "Stop `up`, run it again in your own terminal, open the address that it prints and sign in there: that signs them out.",
        ])
    );
    assert_eq!(given(&second), None);
    let who = &who["result"];
    assert_eq!(
        json!([who["sort"], who["address"]]),
        json!(["page", "ada@localhost"])
    );
    assert_eq!(read, (200, Value::Null));
    let ended = format!("{name}=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0");
    assert_eq!(given(&out), Some(ended.as_str()), "{out}");
    assert_eq!(after, (401, json!("not_signed_in")));
    assert_eq!((exit, said), (Some(0), Vec::new()), "{answer}");
    let log = errors.join("\n");
    assert!(!log.contains(&code), "the log holds the code");
    let cases: Vec<Value> = errors
        .iter()
        .map(|line| logged(line))
        .filter(|line| line["event"] == "access.sign_in")
        .map(|line| json!([line["level"], line["org"], line["case"]]))
        .collect();
    assert_eq!(cases, [json!(["INFO", LOCAL, "opening_used"])]);
}

/// The code of an `up` is taken from a page of its own alone, and no other code is taken for it; and neither of the two that are refused spends it, so that its person is signed in by it after.
///
/// Scenario: `ada` runs `up` at a terminal on an empty database. A page of another site shows the code of the address that it says; a page of `up`'s own shows another code; and then such a page shows the first.
///
/// Expected behavior:
/// - the page of another site is refused 422 `bad_request`, and the other code 401 `not_signed_in`, in the sentence and with the fix that this test writes out, and neither answer gives a cookie;
/// - the last is 200, and gives one.
#[tokio::test]
async fn a_page_elsewhere_and_another_code_leave_an_up_to_its_person() {
    let test = empty().await;
    let folder = Folder::repository("elsewhere");

    let (running, listen, code) = at_a_terminal(&test, &folder);
    let elsewhere = shows_from(("Sec-Fetch-Site", "cross-site"), listen, &code);
    let another = shows(listen, &"c".repeat(43));
    let hers = shows(listen, &code);
    drop(running);
    test.remove().await.unwrap();

    let (status, refused) = parsed(&elsewhere);
    assert_eq!(
        (status, &refused["error"]["code"]),
        (422, &json!("bad_request")),
        "{refused}"
    );
    assert_eq!(
        told(&another),
        json!([
            401,
            "not_signed_in",
            "This address opens nothing. It works once, for a minute.",
            "Stop `up`, run it again and open the address that it prints.",
        ])
    );
    assert_eq!([&elsewhere, &another].map(|text| given(text)), [None; 2]);
    assert_eq!(parsed(&hers).0, 200, "{hers}");
    assert!(given(&hers).is_some(), "{hers}");
}

/// Where no terminal reads what `up` says, as where an agent runs it by a pipe, it says nothing to sign in by, and nobody is signed in there: so what such an agent's shell holds signs it in as nobody.
///
/// Scenario: `ada` runs `up` with its output piped, on an empty database. A page shows a code of the form of one; and a browser goes to where a person begins to sign in at a program that is told of an issuer, and to where one comes back to; and `up` is stopped.
///
/// Expected behavior:
/// - after where it listens, it says no line before its answer;
/// - the code is refused 401 `not_signed_in`, in the sentence and with the fix that this test writes out, and gives no cookie;
/// - the two others are 422 `bad_request`, with a fix that says to run `firstorder up` in a terminal.
#[tokio::test]
async fn up_says_no_address_to_sign_in_at_where_no_terminal_reads_it() {
    let test = empty().await;
    let folder = Folder::repository("piped");
    let mut command = folder.up("ada");
    test.hand_to(&mut command, VARIABLE);

    let (running, listen) = started(&mut command);
    let shown = shows(listen, &"c".repeat(43));
    let begin = format!("{LOGIN}?org={LOCAL}");
    let gone = [begin.as_str(), BACK].map(|path| http(listen, "GET", path, &[], ""));
    let (exit, answer, said, _) = halted(running, "TERM");
    test.remove().await.unwrap();

    assert_eq!(said, Vec::<Value>::new(), "it says another line");
    assert_eq!(exit, Some(0), "{answer}");
    assert_eq!(
        told(&shown),
        json!([
            401,
            "not_signed_in",
            "This `up` printed no address to open, since no terminal reads what it prints.",
            "Stop it, run `firstorder up` in your own terminal, and open the address that it prints.",
        ])
    );
    assert_eq!(given(&shown), None);
    for (status, answer) in gone {
        assert_eq!(
            json!([status, answer["error"]["code"], answer["fix"]]),
            json!([
                422,
                "bad_request",
                "Stop `up`, run `firstorder up` in your own terminal, and open the address that it prints.",
            ])
        );
    }
}

/// A person who signed in at `up` does what is their own act, and their laptop, by the token that `up` left in their credentials file, is refused it: so whoever holds that token has not what the address gives.
///
/// Scenario: `ada` runs `up` at a terminal on an empty database, and signs in by the address that it says. From a page she creates the card 1; her laptop accepts it, and then she does from the page. Her laptop makes the pool `main`, the organisation's first, and asks for the pool `spare`; and then she makes that one from the page.
///
/// Expected behavior:
/// - the laptop is 403 `person_only` at the acceptance, and 403 `not_permitted` at the second pool;
/// - all else is 200.
#[tokio::test]
async fn a_person_signed_in_at_up_does_their_own_acts_and_their_laptop_does_not() {
    let test = empty().await;
    let folder = Folder::repository("own-acts");

    let (running, listen, code) = at_a_terminal(&test, &folder);
    let cookie = signs_in(listen, &code);
    let token = held(&folder).first.token;
    let by_page = |method, path: &str, said, body: &Value| {
        from_a_page(listen, &cookie, (method, path), &[said], &body.to_string())
    };
    let by_laptop = |method, path: &str, said, body: &Value| {
        let shown = by(&token, None);
        let mut headers = pairs(&shown);
        headers.push(said);
        let (status, answer) = http(listen, method, path, &headers, &body.to_string());
        (status, answer["error"]["code"].clone())
    };
    let cards = cards_of(LOCAL);
    let accept = format!("{cards}/{CARD}/accept");
    let pool = |id: &str| format!("/v1/orgs/{LOCAL}/pools/{id}");
    let making = ("If-None-Match", "*");
    let one = json!({"id": CARD, "title": "Export the log", "board": "main", "tags": []});
    let yes = json!({"brief_revision": 1});
    let none = json!({});

    let done = [
        by_page("POST", &cards, ("Idempotency-Key", "1"), &one),
        by_laptop("POST", &accept, ("Idempotency-Key", "2"), &yes),
        by_page("POST", &accept, ("Idempotency-Key", "3"), &yes),
        by_laptop("PUT", &pool("main"), making, &none),
        by_laptop("PUT", &pool("spare"), making, &none),
        by_page("PUT", &pool("spare"), making, &none),
    ];
    drop(running);
    test.remove().await.unwrap();

    let well = (200, Value::Null);
    let owed = [
        well.clone(),
        (403, json!("person_only")),
        well.clone(),
        well.clone(),
        (403, json!("not_permitted")),
        well,
    ];
    assert_eq!(done, owed);
}

/// Whoever signed in at an `up` stays signed in at the next one, on the same port, until its person signs in there: so a person who finds that their address was used signs out whoever used it, by running `up` again and signing in there.
///
/// Scenario: `ada` runs `up` at a terminal on an empty database, and a browser signs in by the address that it says; she stops it, and runs it again. The browser reads the settings; another browser signs in by the new address, and each reads the settings.
///
/// Expected behavior:
/// - both listen at the same address, and their codes differ;
/// - the first browser is 200 before the second signs in, and 401 `not_signed_in` after, where the second is 200.
#[tokio::test]
async fn whoever_signs_in_at_the_next_up_signs_out_who_did_at_the_last() {
    let test = empty().await;
    let folder = Folder::repository("next");

    let (running, first, code) = at_a_terminal(&test, &folder);
    let theirs = signs_in(first, &code);
    halted(running, "TERM");
    let (running, second, next) = at_a_terminal(&test, &folder);
    let reads = |cookie: &str| from_a_page(second, cookie, ("GET", SETTINGS), &[], "");
    let before = reads(&theirs);
    let hers = signs_in(second, &next);
    let after = [reads(&theirs), reads(&hers)];
    drop(running);
    test.remove().await.unwrap();

    assert_eq!(second, first);
    assert_ne!(next, code);
    let well = (200, Value::Null);
    assert_eq!(before, well);
    assert_eq!(after, [(401, json!("not_signed_in")), well]);
}

/// A program that `serve` runs on the database of an `up` takes no code of that `up`, which no store keeps, and spends none.
///
/// Scenario: `ada` runs `up` at a terminal on an empty database; `serve` runs its front beside, on the same database, told of no issuer. A page of that front shows the code that `up` said, and then a page of `up`'s does.
///
/// Expected behavior:
/// - the front answers 422 `bad_request`, that it is told of no issuer, and gives no cookie;
/// - `up` answers 200, and gives its own.
#[tokio::test]
async fn the_code_of_an_up_signs_nobody_in_at_a_serve() {
    let test = empty().await;
    let folder = Folder::repository("beside");

    let (running, listen, code) = at_a_terminal(&test, &folder);
    let mut command = front(&["--listen", LOOPBACK]);
    command.env(VARIABLE, address_as(&test, "firstorder_front"));
    let (beside, elsewhere) = started(&mut command);
    let [at_serve, at_up] = [elsewhere, listen].map(|at| shows(at, &code));
    drop((running, beside));
    test.remove().await.unwrap();

    let (status, refused) = parsed(&at_serve);
    assert_eq!(
        json!([
            status,
            refused["error"]["code"],
            refused["error"]["message"]
        ]),
        json!([
            422,
            "bad_request",
            "This program is told of no issuer, so nobody signs in to it from a browser.",
        ])
    );
    assert_eq!(given(&at_serve), None);
    assert_eq!(parsed(&at_up).0, 200, "{at_up}");
    assert!(given(&at_up).is_some(), "{at_up}");
}
