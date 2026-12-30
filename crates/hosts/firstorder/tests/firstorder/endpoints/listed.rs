// SPDX-License-Identifier: Apache-2.0
//! The list of an organisation's open cards, as `serve` answers it: its pages, the count of each column beside them, the forms in which a query writes a text, and a query that it does not read. Which cards a caller is listed is held over the use case, in the board's `views/listed.rs`.

use std::fs;
use std::net::SocketAddr;

use pg::TestDatabase;
use serde_json::{Value, json};

use crate::calls::{Served, by, cards_of, http, pairs, served};
use crate::policy::folder;
use crate::schema::admitted;
use crate::serve::{LOCAL, fresh};

/// The schema of what the list of cards answers, as the repository holds it.
const CARDS_PAGE: &str = include_str!("../../../../../../contracts/cards-page.json");

/// The types of the board `fo` of [`BOARDS`], whose names hold a space, a plus and a plus as a query writes it, each after the title of the card of it.
const TYPES: [(&str, &str); 3] = [
    ("Space", "bug fix"),
    ("Plus", "bug+fix"),
    ("Percent", "bug%2Bfix"),
];

/// A made-up policy's `board.toml`: the boards `fo` and `ops`, the first with the types of [`TYPES`].
const BOARDS: &str = r#"
[[board]]
id = "fo"
prefix = "FO"
columns = [{ name = "Inbox", role = "intake" }]
reopen_within_days = 14

[board.types]
"bug fix" = { gated = false }
"bug+fix" = { gated = false }
"bug%2Bfix" = { gated = false }

[[board]]
id = "ops"
prefix = "OPS"
columns = [{ name = "Inbox", role = "intake" }]
reopen_within_days = 14
types = { bug = { gated = true } }
"#;

/// Creates in `local`, by `token`, the card `title` on the board `board`, of the type `named` where it is given, whose id ends in `n`, and holds that it was created.
fn created(
    listen: SocketAddr,
    token: &str,
    n: u8,
    (title, board): (&str, &str),
    named: Option<&str>,
) {
    let mut card = json!({
        "id": format!("00000000-0000-4000-8000-0000000000{n:02}"),
        "title": title,
        "board": board,
        "tags": [],
    });
    if let Some(named) = named {
        card["type"] = json!(named);
    }
    let key = format!("create-{n}");
    let headers = by(token, Some(&key));
    let (status, answer) = http(
        listen,
        "POST",
        &cards_of(LOCAL),
        &pairs(&headers),
        &card.to_string(),
    );
    assert_eq!(status, 200, "{answer}");
}

/// Lists the cards of `local` by `token`, with `query`, written with its `?`, and returns what it answers.
fn listed(listen: SocketAddr, token: &str, query: &str) -> (u16, Value) {
    let path = format!("{}{query}", cards_of(LOCAL));
    http(listen, "GET", &path, &pairs(&by(token, None)), "")
}

/// Returns the titles of the cards that `answer`, a page of them, lists.
fn titles(answer: &Value) -> Vec<&str> {
    let items = answer["result"]["items"].as_array().unwrap();
    items
        .iter()
        .map(|card| card["title"].as_str().unwrap())
        .collect()
}

/// The open cards are listed the newest first, a page at a time by the `after` that each page gives, beside the counts of every page; and a board that is not there is answered as an empty one, whatever text names it.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token and a policy of two boards; the cards `First` on `fo`, `Second` on `ops` and `Third` on `fo` are created, in that order, by that token, which then lists them with no query; one at a time, each page asked after the one before; on `fo` alone; in the role `working`; and on a board that the policy does not state, by a name and by a null character.
///
/// Expected behavior:
/// - each is 200, and an answer that the contract admits;
/// - the whole list is the three, the newest first, with no `after`, beside one count, of 3 in `intake`;
/// - the pages of one hold the three in that order, each with the same count and a total of 3, and the last has no `after`;
/// - on `fo` it lists the third and the first, and counts 2;
/// - in `working` it lists none, and counts the 3 of `intake` all the same;
/// - on a board that is not there it lists none and counts none, in one answer for both.
#[tokio::test]
async fn the_open_cards_are_listed_a_page_at_a_time_beside_their_counts() {
    let test = fresh().await;
    let policy = folder("cards listed", "OPS", "grace@example.com");
    let server = served(&test, &policy, "cards listed", &[]);
    let (listen, token) = (server.listen, server.token.clone());
    for (n, card) in [("First", "fo"), ("Second", "ops"), ("Third", "fo")]
        .into_iter()
        .enumerate()
    {
        created(listen, &token, u8::try_from(n).unwrap(), card, None);
    }

    let whole = listed(listen, &token, "");
    let mut pages = vec![listed(listen, &token, "?limit=1")];
    while let Some(after) = pages.last().unwrap().1["result"]["after"].as_str() {
        let next = listed(listen, &token, &format!("?limit=1&after={after}"));
        pages.push(next);
    }
    let on_one = listed(listen, &token, "?board=fo");
    let working = listed(listen, &token, "?role=working");
    let nowhere = ["?board=nowhere", "?board=%00"].map(|query| listed(listen, &token, query));
    drop(server);
    test.remove().await.unwrap();

    let all = [&whole, &on_one, &working];
    for (status, answer) in all.into_iter().chain(&pages).chain(&nowhere) {
        assert_eq!(*status, 200, "{answer}");
        assert!(admitted(CARDS_PAGE, answer), "{answer}");
    }
    let counted = |answer: &Value| answer["result"]["columns"][0]["cards"].clone();
    assert_eq!(titles(&whole.1), ["Third", "Second", "First"]);
    assert_eq!(whole.1["result"].get("after"), None);
    assert_eq!(whole.1["result"]["columns"][0]["role"], "intake");
    assert_eq!(counted(&whole.1), 3);
    let one_by_one: Vec<&str> = pages.iter().flat_map(|(_, page)| titles(page)).collect();
    assert_eq!(one_by_one, ["Third", "Second", "First"]);
    for (_, page) in &pages {
        assert_eq!(
            (&page["result"]["total"], counted(page)),
            (&json!(3), json!(3))
        );
    }
    assert_eq!(titles(&on_one.1), ["Third", "First"]);
    assert_eq!(counted(&on_one.1), 2);
    assert_eq!(titles(&working.1), [""; 0]);
    assert_eq!(counted(&working.1), 3);
    assert_eq!(titles(&nowhere[0].1), [""; 0]);
    assert_eq!(nowhere[0].1["result"]["columns"], json!([]));
    assert_eq!(nowhere[0], nowhere[1]);
}

/// Returns the program that serves `local`, made on `test`, which is empty, with a policy whose board `fo` has the types of [`TYPES`], a card of each created there and titled as its type is there. The files of the test `name` go to a folder of its own.
fn typed(test: &TestDatabase, name: &str) -> Served {
    let policy = folder(name, "OPS", "grace@example.com");
    fs::write(policy.join("board.toml"), BOARDS).unwrap();
    let server = served(test, &policy, name, &[]);
    for (n, (title, named)) in TYPES.into_iter().enumerate() {
        let n = u8::try_from(n).unwrap();
        created(server.listen, &server.token, n, (title, "fo"), Some(named));
    }
    server
}

/// A text of the query is read as a query writes it: a space as `%20` or as `+`, and a plus as `%2B`.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token and a policy whose board `fo` has the types `bug fix`, `bug+fix` and `bug%2Bfix`; a card of each is created, titled `Space`, `Plus` and `Percent`; and the cards are listed by the type `bug%20fix`, `bug+fix`, `bug%2Bfix` and `bug%252Bfix`, as the address holds each, and by one whose bytes are no UTF-8.
///
/// Expected behavior:
/// - `%20` and `+` give one answer, which lists `Space` alone; `%2B` lists `Plus` alone, and `%252B` `Percent` alone;
/// - what is no UTF-8 is 422 `bad_request`.
#[tokio::test]
async fn a_type_is_read_as_a_query_writes_it() {
    let test = fresh().await;
    let server = typed(&test, "cards typed");

    let asked = ["bug%20fix", "bug+fix", "bug%2Bfix", "bug%252Bfix", "%FF"]
        .map(|named| listed(server.listen, &server.token, &format!("?type={named}")));
    drop(server);
    test.remove().await.unwrap();

    let [spaced, plus_for_a_space, plus, percent, unread] = &asked;
    assert_eq!(spaced, plus_for_a_space);
    assert_eq!(titles(&spaced.1), ["Space"]);
    assert_eq!(titles(&plus.1), ["Plus"]);
    assert_eq!(titles(&percent.1), ["Percent"]);
    assert_eq!(
        (unread.0, &unread.1["error"]["code"]),
        (422, &json!("bad_request"))
    );
}

/// A query that the list does not read is refused with what it holds, and never passed over, so that no caller takes a page for the one that they asked for.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; its cards are listed with a value of each name that is none of its own, with a name that the list does not read, and with `board` twice.
///
/// Expected behavior:
/// - each is 422 `bad_request`, whose sentence opens with what is wrong with it, and then says each name that the query may hold;
/// - the fix of each is one, and names each of them.
#[tokio::test]
async fn a_query_that_the_list_of_cards_does_not_read_is_refused() {
    let test = fresh().await;
    let policy = folder("cards query", "OPS", "grace@example.com");
    let server = served(&test, &policy, "cards query", &[]);
    let wrong = [
        ("?board=", "gives `board` a value that is no board's id"),
        ("?role=Intake", "gives `role` a value that is no role"),
        (
            "?owner=grace",
            "gives `owner` a value that is no actor's id",
        ),
        ("?holder=person", "gives `holder` a value that is no holder"),
        ("?tag=No-Id", "gives `tag` a value that is no tag's id"),
        ("?type", "gives `type` a value that is no type's name"),
        ("?after=0", "gives `after` a value that is no line's number"),
        (
            "?limit=101",
            "gives `limit` a value that is no number of cards that a page holds",
        ),
        ("?text=log", "holds a name that the endpoint does not read"),
        ("?board=fo&board=ops", "gives `board` more than once"),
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
                "The query of the list of cards {wrong}: it holds `board`, `role`, `owner`, `holder`, `tag` and `type`, which narrow it, `after`, with a line's number, and `limit`, with a whole number from 1 to 100, each at most once, and nothing else."
            )
        );
        assert_eq!(answer["fix"], answers[0].1["fix"], "{query}");
    }
    let fix = answers[0].1["fix"].as_str().unwrap();
    for name in [
        "board=<id>",
        "role=<role>",
        "owner=<actor's id>",
        "holder=<holder>",
        "tag=<id>",
        "type=<name>",
        "after=<seq>",
        "limit=<number>",
    ] {
        assert!(fix.contains(&format!("`{name}`")), "{name}: {fix}");
    }
}
