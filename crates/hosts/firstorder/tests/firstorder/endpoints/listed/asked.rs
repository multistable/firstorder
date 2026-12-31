// SPDX-License-Identifier: Apache-2.0
//! The list of the asks that wait for a person, as `serve` answers it and as the built program's `ask list` and `ask show` ask for it: its pages, what is so of the whole list beside them, that an ask leaves it once what it asked for is done, and a query that it does not read. Whom an ask waits for, and whose words a caller is shown, are held over the use case, in the board's `views/asked.rs`.

use std::net::SocketAddr;

use board_application::{Addressed, Doing, Sender, Sent, commit, judging};
use serde_json::{Value, json};
use wire::access::{Caller, Role, Surface};
use wire::board::{ActorId, Command};

use super::created;
use crate::calls::{by, cards_of, http, pairs, read, served};
use crate::cards::served::commanded;
use crate::policy::folder;
use crate::schema::admitted;
use crate::serve::{LOCAL, fresh, local};

/// The schema of what the list of asks answers, as the repository holds it.
const ASKS_PAGE: &str = include_str!("../../../../../../../contracts/asks-page.json");

/// The schema of what `ask show` answers, as the repository holds it.
const ASK_VIEW: &str = include_str!("../../../../../../../contracts/ask-view.json");

/// Returns the id of the card, or of the ask, numbered `n`.
fn id(n: u8) -> String {
    format!("00000000-0000-4000-8000-0000000000{n:02}")
}

/// Sends to the card `card` of `local`, by `token`, the command `name` with `args`, under a key of its own, and holds that it was done.
fn sent(listen: SocketAddr, token: &str, card: u8, (name, args): (&str, &Value)) {
    let path = format!("{}/{}/{name}", cards_of(LOCAL), id(card));
    let headers = by(token, Some(&format!("{name}-{}", args["ask"])));
    let (status, answer) = http(listen, "POST", &path, &pairs(&headers), &args.to_string());
    assert_eq!(status, 200, "{answer}");
}

/// Returns the ask `n` for `to`, a plain question with no options, as its command takes it.
fn ask(n: u8, to: &str) -> Value {
    json!({
        "ask": id(n),
        "kind": "question",
        "to": to,
        "private": false,
        "question": format!("Question {n}?"),
        "options": [],
        "reversible": true,
        "blocking": false,
        "need": "product_decision",
    })
}

/// Lists the asks of `local` by `token`, with `query`, written with its `?`, and returns what it answers.
fn listed(listen: SocketAddr, token: &str, query: &str) -> (u16, Value) {
    let path = format!("/v1/orgs/{LOCAL}/asks{query}");
    http(listen, "GET", &path, &pairs(&by(token, None)), "")
}

/// Returns what `answer`, a page of asks, says: the question of each, and then the total, the boards and what the next page is asked by.
fn said(answer: &Value) -> Value {
    let page = &answer["result"];
    let items = page["items"].as_array().unwrap().iter();
    let questions: Vec<&Value> = items.map(|item| &item["ask"]["question"]).collect();
    json!([questions, page["total"], page["boards"], page["after"]])
}

/// The asks that wait for a caller are listed the one put first first, a page at a time by the `after` that each page gives, beside what is so of the whole list, and each until it is settled; and those of one card whomever they wait for.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token and a policy of two boards; its first admin creates the card 1 on `fo` and the card 2 on `ops`, which write the log's lines 3 and 4, and puts on them the asks 11, to the reporter of the card 2, 12, to the reporter of the card 1, and 13, to the engineer of the card 2, whom it lacks. They list what waits for them, whole and one at a time, and what waits on the card 2; answer the ask 11; and list what waits for them again.
///
/// Expected behavior:
/// - each is 200, and an answer that the contract admits;
/// - the whole list is the questions 11 and 12, in that order, two in all on `fo` and `ops`, with no `after`, and says that the log's last line is 7;
/// - the first page of one holds 11, and the next begins after the line 5, which put it; the second holds 12, and none begins after it; each says the same total and boards;
/// - on the card 2 stand 11 and 13;
/// - once 11 is answered, 12 alone waits, on `fo` alone.
#[tokio::test]
async fn the_asks_that_wait_are_listed_a_page_at_a_time_until_each_is_answered() {
    let test = fresh().await;
    let policy = folder("asks listed", "OPS", "grace@example.com");
    let server = served(&test, &policy, "asks listed", &[]);
    let (listen, token) = (server.listen, server.token.clone());
    created(listen, &token, 1, ("First", "fo"), None);
    created(listen, &token, 2, ("Second", "ops"), None);
    for (card, n, to) in [
        (2, 11, "reporter"),
        (1, 12, "reporter"),
        (2, 13, "engineer"),
    ] {
        sent(listen, &token, card, ("ask", &ask(n, to)));
    }

    let whole = listed(listen, &token, "");
    let first = listed(listen, &token, "?limit=1");
    let after = first.1["result"]["after"].as_str().unwrap_or_default();
    let second = listed(listen, &token, &format!("?limit=1&after={after}"));
    let of_one = listed(listen, &token, &format!("?card={}", id(2)));
    let answer = json!({ "ask": id(11), "words": "Yes." });
    sent(listen, &token, 2, ("answer", &answer));
    let settled = listed(listen, &token, "");
    drop(server);
    test.remove().await.unwrap();

    for (status, answer) in [&whole, &first, &second, &of_one, &settled] {
        assert_eq!(*status, 200, "{answer}");
        assert!(admitted(ASKS_PAGE, answer), "{answer}");
    }
    let (eleven, twelve) = ("Question 11?", "Question 12?");
    assert_eq!(
        said(&whole.1),
        json!([[eleven, twelve], 2, ["fo", "ops"], null])
    );
    assert_eq!(whole.1["result"]["place"], 7);
    assert_eq!(said(&first.1), json!([[eleven], 2, ["fo", "ops"], "5"]));
    assert_eq!(said(&second.1), json!([[twelve], 2, ["fo", "ops"], null]));
    assert_eq!(
        said(&of_one.1),
        json!([[eleven, "Question 13?"], 2, ["ops"], null])
    );
    assert_eq!(said(&settled.1), json!([[twelve], 1, ["fo"], null]));
}

/// Does to the card `card` of `local` the command `name` with `args`, as `admin`, its first admin, at the page, on the database that `bound` is bound on, as the program's own commands are done: a laptop's token, which the program is called by here, does nothing that is a person's own act. Holds that it was done.
async fn done(bound: &pg::Bound, admin: ActorId, card: u8, (name, args): (&str, Value)) {
    let store = board_infrastructure::PostgresStore::new(bound.clone());
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    let judging = judging(&store, &access, Doing::Sending).await.unwrap();
    let command: Command =
        serde_json::from_value(json!({ "command": name, "args": args })).unwrap();
    let sender = Sender {
        organisation: &LOCAL.parse().unwrap(),
        caller: &Caller::Person {
            actor: admin,
            role: Role::Owner,
            surface: Surface::Page,
        },
    };
    let sent = Sent {
        card: &Addressed::Id(id(card).parse().unwrap()),
        command: &command,
        key: &format!("{name}-{card}").parse().unwrap(),
        expect: None,
    };
    let done = commit(&store, &access, &judging, &sender, &sent).await;
    assert!(done.is_ok(), "{name}: {done:?}");
}

/// An ask whether to accept a card leaves the list once the card is accepted, and once it is declined, and an ask whether to sign it off once its check `signoff` is passed, though nobody answers either: and a question on the same card goes on waiting.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; its first admin creates the cards 1, 2 and 3 on `fo`, and puts to the reporter of each, themselves, the asks 11, whether to accept the card 1, 12, whether to accept the card 2, 13, whether to sign the card 3 off, and 14, a question on the card 1. They list what waits for them; at the page, they accept the card 1, decline the card 2 and pass the check `signoff` of the card 3, on the database that the program serves from; and they list what waits for them again.
///
/// Expected behavior:
/// - the first list holds the four, in the order in which they were put;
/// - the second is one that the contract admits, and holds the question alone, one in all.
#[tokio::test]
async fn an_ask_is_listed_until_the_act_that_it_asked_for() {
    let test = fresh().await;
    let policy = folder("asks acted", "OPS", "grace@example.com");
    let server = served(&test, &policy, "asks acted", &[]);
    let (listen, token) = (server.listen, server.token.clone());
    for (n, title) in [(1, "First"), (2, "Second"), (3, "Third")] {
        created(listen, &token, n, (title, "fo"), None);
    }
    for (card, n, kind) in [
        (1, 11, "acceptance"),
        (2, 12, "acceptance"),
        (3, 13, "signoff"),
        (1, 14, "question"),
    ] {
        let mut ask = ask(n, "reporter");
        ask["kind"] = json!(kind);
        sent(listen, &token, card, ("ask", &ask));
    }
    let view = read(listen, &token, &id(1)).1;
    let admin: ActorId = serde_json::from_value(view["result"]["reporter"].clone()).unwrap();

    let before = listed(listen, &token, "");
    let bound = local(&test);
    let signed = json!({ "check": "signoff", "subject": "card", "state": "passed" });
    for (card, act) in [
        (1, ("accept", json!({ "brief_revision": 1 }))),
        (
            2,
            (
                "decline",
                json!({ "brief_revision": 1, "reason": "Nobody reads it." }),
            ),
        ),
        (3, ("check", signed)),
    ] {
        done(&bound, admin, card, act).await;
    }
    let after = listed(listen, &token, "");
    drop(server);
    test.remove().await.unwrap();

    let four = [11, 12, 13, 14].map(|n| format!("Question {n}?"));
    assert_eq!(said(&before.1), json!([four, 4, ["fo"], null]));
    assert_eq!(after.0, 200, "{}", after.1);
    assert!(admitted(ASKS_PAGE, &after.1), "{}", after.1);
    assert_eq!(said(&after.1), json!([["Question 14?"], 1, ["fo"], null]));
}

/// The program lists what waits for whom it runs as, lists the next page by the line that it offers, and shows one ask whole, with the line that answers it, and then with what was answered.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; its first admin creates the card 1 on `fo`, and puts on it the asks 11 and 12, each to its reporter; the built program's `ask list` runs with `--limit 1`, and then the one line that it offers does; and `ask show` runs with the card's key and the ask 11, then the line that it offers, with words, and then `ask show` again.
///
/// Expected behavior:
/// - the first lists 11, exit 0, and offers one line, which lists 12, exit 0, and offers nothing;
/// - the ask shown is one that its contract admits: 11, with the need that no list tells, and no answer, exit 0;
/// - the line that it offers answers the ask, exit 0;
/// - the ask shown again is one that its contract admits too, exit 0: answered, by the one who asked it, at a time that it says, in the words of the answer.
#[tokio::test]
async fn the_program_lists_the_asks_that_wait_and_shows_one_with_the_line_that_answers_it() {
    let test = fresh().await;
    let policy = folder("asks offered", "OPS", "grace@example.com");
    let server = served(&test, &policy, "asks offered", &[]);
    let (listen, token) = (server.listen, server.token.clone());
    created(listen, &token, 1, ("First", "fo"), None);
    for n in [11, 12] {
        sent(listen, &token, 1, ("ask", &ask(n, "reporter")));
    }
    let offered = |said: &Value| -> Vec<String> {
        let line = said["next_actions"][0]["command"].as_str();
        let words = line.unwrap_or_default().split(' ').skip(1);
        words.map(str::to_owned).collect()
    };
    let run = |words: &[String]| {
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        commanded(&server, &words)
    };

    let first = commanded(&server, &["ask", "list", "--limit", "1"]);
    let second = run(&offered(&first.1));
    let show = || commanded(&server, &["ask", "show", "FO-1", "--ask", &id(11)]);
    let shown = show();
    let mut answering = offered(&shown.1);
    if let Some(words) = answering.last_mut() {
        "Yes.".clone_into(words);
    }
    let answered = run(&answering);
    let settled = show();
    drop(server);
    test.remove().await.unwrap();

    let exits = [&first, &second, &shown, &answered, &settled].map(|(exit, _)| *exit);
    assert_eq!(exits, [Some(0); 5], "{} {}", shown.1, answered.1);
    assert_eq!(said(&first.1)[0], json!(["Question 11?"]));
    assert_eq!(first.1["next_actions"].as_array().map(Vec::len), Some(1));
    assert_eq!(said(&second.1)[0], json!(["Question 12?"]));
    assert_eq!(second.1["next_actions"], json!([]));
    for (_, said) in [&shown, &settled] {
        assert!(admitted(ASK_VIEW, said), "{said}");
    }
    let ask = &shown.1["result"];
    assert_eq!(
        (&ask["ask"], &ask["put"]["need"], &ask["words"]),
        (&json!(id(11)), &json!("product_decision"), &Value::Null)
    );
    assert_eq!(answered.1["command"], "firstorder card answer");
    let told = &settled.1["result"];
    assert_eq!(
        (&told["settled"], &told["settled_by"], &told["words"]),
        (&json!("answered"), &ask["asker"], &json!("Yes."))
    );
    assert!(told["settled_at"].is_string(), "{told}");
}

/// A query that the list of asks does not read is refused with what it holds, a person's name among them, since the list is the caller's own.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; its asks are listed with a value of each name that is none of its own, with a person, with a name twice, and with a card's key in the place of its id.
///
/// Expected behavior:
/// - each is 422 `bad_request`, whose sentence opens with what is wrong with it, and then says each name that the query may hold;
/// - the fix of each is one, and names each of them.
#[tokio::test]
async fn a_query_that_the_list_of_asks_does_not_read_is_refused() {
    let test = fresh().await;
    let policy = folder("asks query", "OPS", "grace@example.com");
    let server = served(&test, &policy, "asks query", &[]);
    let unread = "holds a name that the endpoint does not read";
    let wrong = [
        ("?person=grace", unread),
        ("?board=fo", unread),
        ("?card=FO-1", "gives `card` a value that is no card's id"),
        ("?after=0", "gives `after` a value that is no line's number"),
        (
            "?limit=101",
            "gives `limit` a value that is no number of asks that a page holds",
        ),
        ("?limit=1&limit=2", "gives `limit` more than once"),
    ];

    let answers = wrong.map(|(query, _)| listed(server.listen, &server.token, query));
    drop(server);
    test.remove().await.unwrap();

    for ((status, answer), (query, wrong)) in answers.iter().zip(wrong) {
        assert_eq!(
            (*status, &answer["error"]["code"]),
            (422, &json!("bad_request")),
            "{query}"
        );
        assert_eq!(
            answer["error"]["message"],
            format!(
                "The query of the list of asks {wrong}: it holds `card`, with a card's id, `after`, with a line's number, and `limit`, with a whole number from 1 to 100, each at most once, and nothing else."
            )
        );
        assert_eq!(answer["fix"], answers[0].1["fix"], "{query}");
    }
    let fix = answers[0].1["fix"].as_str().unwrap();
    for name in ["?card=<id>", "after=<seq>", "limit=<number>"] {
        assert!(fix.contains(&format!("`{name}`")), "{name}: {fix}");
    }
}
