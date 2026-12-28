// SPDX-License-Identifier: Apache-2.0
//! The board's endpoints by the organisation that their address names: a caller reaches the organisation of their own token and no other, and learns of no other whether it exists; and the addresses that name none.

use std::net::SocketAddr;
use std::sync::Barrier;
use std::thread;

use serde_json::{Value, json};

use crate::calls::{
    BETA, CARD, COMMITTED, First, OTHER, beta, by, cards_of, create, ended_token, http, made_up,
    pairs, read, read_in, served, settings_of,
};
use crate::policy::folder;
use crate::schema::admitted;
use crate::serve::{LOCAL, fresh};

/// The organisations that no token of `local` is of: `beta`, which a test may make; `gamma`, which no test makes; and a text that is no organisation's id.
const OTHERS: [&str; 3] = [BETA, "gamma", "No-Id"];

/// Sends by `token` one request to each of the four endpoints of the organisation that `org` gives in the address: a create of the card 2, a comment to the card 1, a read of the card 1 and a read of the settings; returns what each answers.
fn at_each_endpoint(listen: SocketAddr, org: &str, token: &str) -> [(u16, Value); 4] {
    let cards = cards_of(org);
    let created = json!({ "id": OTHER, "title": "Elsewhere", "board": "fo", "tags": [] });
    let comment = json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": "Words." });
    [
        http(
            listen,
            "POST",
            &cards,
            &pairs(&by(token, Some("create-2"))),
            &created.to_string(),
        ),
        http(
            listen,
            "POST",
            &format!("{cards}/{CARD}/comment"),
            &pairs(&by(token, Some("comment-1"))),
            &comment.to_string(),
        ),
        read_in(org, listen, token, CARD),
        settings_of(org, listen, token),
    ]
}

/// The status, the error and the fix of an address that names no organisation of the caller's, the same whichever it names.
fn no_organisation() -> (u16, Value, Value) {
    (
        404,
        json!({
            "code": "no_organisation",
            "class": "not_found",
            "message": "The address names no organisation of the caller's.",
            "retryable": false,
        }),
        json!(
            "Name the organisation that the token is of, which the token's own text names after its type."
        ),
    )
}

/// The status, the error and the fix of a request that shows no token that is kept.
fn not_signed_in() -> (u16, Value, Value) {
    (
        401,
        json!({
            "code": "not_signed_in",
            "class": "unauthenticated",
            "message": "The request shows no token of ours that the program keeps.",
            "retryable": false,
        }),
        json!(
            "Call with a live token of ours: on this machine's own server, for the organisation `local`, the one that `up` writes to the credentials file of whoever runs it, with the server's address; for an organisation that was made with a first token, that one, its first admin's, in the file that it was written to as the organisation was made; any other is a person's to give: ask whoever runs the server for a token."
        ),
    )
}

/// Returns the status, the error and the fix of `answer`, a refusal that the contract admits.
fn refusal((status, answer): &(u16, Value)) -> (u16, Value, Value) {
    assert!(admitted(COMMITTED, answer), "{answer}");
    (*status, answer["error"].clone(), answer["fix"].clone())
}

/// A token of one organisation at another's address is refused by one answer, whether that organisation exists, never was, or is a text that no organisation's id is, and whether the token is live, ended or made up, so that a caller learns of no organisation but their own whether it exists; and nothing is written.
///
/// Scenario: the program serves on an empty test database and writes the first token, of `local`; the card 1 is created; a token of `local` that has ended is kept, and the organisation `beta` is made, with a policy and a live token of its own; then the first token, the ended one and a made-up one of `local`, which is not kept, are each sent to the four endpoints of each of [`OTHERS`]; last, the first token reads the cards 1 and 2 of `local`, and `beta`'s token the cards 1 and 2 of `beta`.
///
/// Expected behavior:
/// - each of the 36 answers is 404 `no_organisation`, with one error and one fix, word for word, neither of which holds the text that the address gave;
/// - the card 1 of `local` stands at its revision 1, and there is no card 2 there, and neither card in `beta`.
#[tokio::test]
async fn another_organisations_address_is_refused_alike_whether_or_not_it_exists() {
    let test = fresh().await;
    let policy = folder("organisations apart", "OPS", "grace@example.com");
    let server = served(&test, &policy, "organisations apart", First::Token, &[]);
    let token = server.token.clone().unwrap();
    let listen = server.listen;
    create(listen, &token, "create-1", CARD, "fo", "Export the log");
    let ended = ended_token(&test).await;
    let theirs = beta(&test, &policy).await;

    let mut answers = Vec::new();
    for shown in [&token, &ended, &made_up(LOCAL)] {
        for org in OTHERS {
            answers.extend(at_each_endpoint(listen, org, shown).map(|answer| (org, answer)));
        }
    }
    let (_, first) = read(listen, &token, CARD);
    let absent = [
        read(listen, &token, OTHER),
        read_in(BETA, listen, &theirs, CARD),
        read_in(BETA, listen, &theirs, OTHER),
    ];
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(answers.len(), 36);
    for (org, answer) in &answers {
        assert_eq!(refusal(answer), no_organisation(), "{org}");
    }
    assert_eq!(first["result"]["revision"], 1, "{first}");
    for (status, answer) in &absent {
        assert_eq!(
            (*status, &answer["error"]["code"]),
            (404, &json!("no_card")),
            "{answer}"
        );
    }
}

/// A made-up token whose checksum is right, sent to the organisation that it names, is refused by one answer whether that organisation exists or not, so that no one who makes a token up learns which organisations there are.
///
/// Scenario: the program serves on an empty test database, and the organisation `beta` is made there; a made-up token of `beta` is sent to the four endpoints of `beta`, and one of `gamma`, which there is none of, to those of `gamma`.
///
/// Expected behavior:
/// - each of the 8 answers is 401 `not_signed_in`, with one error and one fix, word for word.
#[tokio::test]
async fn a_made_up_token_is_refused_alike_whether_or_not_its_organisation_exists() {
    let test = fresh().await;
    let policy = folder("organisations made up", "OPS", "grace@example.com");
    let server = served(&test, &policy, "organisations made up", First::Nothing, &[]);
    beta(&test, &policy).await;

    let answers = [BETA, "gamma"].map(|org| {
        let shown = made_up(org);
        (org, at_each_endpoint(server.listen, org, &shown))
    });
    drop(server);
    test.remove().await.unwrap();

    for (org, answers) in &answers {
        for answer in answers {
            assert_eq!(refusal(answer), not_signed_in(), "{org}");
        }
    }
}

/// An address that names no organisation of the caller's is refused before the database is asked anything, so that not even the time that the answer takes, or a store that is gone, tells one organisation from another.
///
/// Scenario: the program serves on a test database and writes the first token, of `local`; the test database is then removed; the first token is sent to the four endpoints of each of [`OTHERS`], and a made-up token of `beta` to those of `local`; then the first token to those of `local`, and a made-up token of `beta` to those of `beta`.
///
/// Expected behavior:
/// - each answer at an address that is not the token's own is 404 `no_organisation`, as where the database stands;
/// - each answer at the token's own is 503 `busy`, since the store was asked, and is alike for `local`, which there was, and `beta`, which there was not.
#[tokio::test]
async fn another_organisations_address_is_refused_before_the_database_is_asked() {
    let test = fresh().await;
    let policy = folder("organisations unasked", "OPS", "grace@example.com");
    let server = served(&test, &policy, "organisations unasked", First::Token, &[]);
    let token = server.token.clone().unwrap();
    let listen = server.listen;
    let theirs = made_up(BETA);
    test.remove().await.unwrap();

    let elsewhere = [
        (OTHERS[0], &token),
        (OTHERS[1], &token),
        (OTHERS[2], &token),
        (LOCAL, &theirs),
    ]
    .map(|(org, shown)| (org, at_each_endpoint(listen, org, shown)));
    let own = [(LOCAL, &token), (BETA, &theirs)]
        .map(|(org, shown)| at_each_endpoint(listen, org, shown).map(|answer| refusal(&answer)));
    drop(server);

    for (org, answers) in &elsewhere {
        for answer in answers {
            assert_eq!(refusal(answer), no_organisation(), "{org}");
        }
    }
    for (status, error, _) in &own[0] {
        assert_eq!((*status, &error["code"]), (503, &json!("busy")), "{error}");
    }
    assert_eq!(own[0], own[1]);
}

/// How many times each of two organisations reads its card while the other reads its own.
const ROUNDS: usize = 8;

/// Two organisations that hold a card of one id, made under one command key on a board of one prefix, each reach their own alone, by its id and by its key, though both ask at once: this holds each store's own statements to one organisation, since the program runs its stores today as the database role that `served`, in the host's `serve.rs`, says, which no row rule binds.
///
/// Scenario: the program serves on an empty test database and writes the first token, of `local`; the organisation `beta` is made there, with the same policy and a live token of its own; each creates the card 1 on `fo` under the key `create-1`, `local` titled `Ours` and `beta` titled `Theirs`; `local` sends its card a comment; then both read the card 1 at once, each by its own token at its own address, by the card's id and by its key, [`ROUNDS`] times.
///
/// Expected behavior:
/// - both creates are answered 200, neither as the other's receipt nor as a duplicate;
/// - both cards have one key;
/// - each read answers the reader's own card: `Ours`, with its comment, at the revision 2, and `Theirs`, with none, at the revision 1.
#[tokio::test]
async fn two_organisations_reach_their_own_card_of_one_id_and_one_key() {
    let test = fresh().await;
    let policy = folder("organisations two", "OPS", "grace@example.com");
    let server = served(&test, &policy, "organisations two", First::Token, &[]);
    let listen = server.listen;
    let callers = [
        (LOCAL, server.token.clone().unwrap(), "Ours"),
        (BETA, beta(&test, &policy).await, "Theirs"),
    ];
    let created = callers.each_ref().map(|(org, token, title)| {
        let card = json!({ "id": CARD, "title": title, "board": "fo", "tags": [] });
        http(
            listen,
            "POST",
            &cards_of(org),
            &pairs(&by(token, Some("create-1"))),
            &card.to_string(),
        )
    });
    let (_, ours, _) = &callers[0];
    let [_, commented, _, _] = at_each_endpoint(listen, LOCAL, ours);

    let together = Barrier::new(callers.len());
    let reads = thread::scope(|scope| {
        callers
            .each_ref()
            .map(|(org, token, _)| {
                scope.spawn(|| {
                    let (_, first) = read_in(org, listen, token, CARD);
                    let key = first["result"]["key"].as_str().unwrap_or_default();
                    let mut views = vec![first["result"].clone()];
                    for _ in 0..ROUNDS {
                        together.wait();
                        for card in [CARD, key] {
                            views.push(read_in(org, listen, token, card).1["result"].clone());
                        }
                    }
                    views
                })
            })
            .map(|reading| reading.join().unwrap())
    });
    drop(server);
    test.remove().await.unwrap();

    for (status, answer) in created.iter().chain([&commented]) {
        assert_eq!(*status, 200, "{answer}");
    }
    let [ours, theirs] = &reads;
    assert_eq!(ours[0]["key"], theirs[0]["key"]);
    for (views, title, revision, comments) in [(ours, "Ours", 2, 1), (theirs, "Theirs", 1, 0)] {
        assert_eq!(views.len(), 1 + 2 * ROUNDS);
        for view in views {
            assert_eq!(
                (&view["title"], &view["revision"]),
                (&json!(title), &json!(revision)),
                "{view}"
            );
            assert_eq!(
                view["comments"].as_array().map_or(0, Vec::len),
                comments,
                "{view}"
            );
        }
    }
}

/// An address of before the endpoints named an organisation is one that no endpoint holds: it answers as any unknown path does, with the addresses to use instead, and does nothing.
///
/// Scenario: the program serves on an empty test database and writes the first token; the card 1 is created; the first token then creates the card 2, comments on the card 1 and reads it, each at its address with no organisation in it; the cards are read at `local`.
///
/// Expected behavior:
/// - each of the three is 422 `bad_request`, that no endpoint answers it, by its method and its path, and its fix names the four endpoints as they are;
/// - the card 1 stands at its revision 1, and there is no card 2.
#[tokio::test]
async fn an_address_that_names_no_organisation_is_no_endpoints() {
    let test = fresh().await;
    let policy = folder("organisations unnamed", "OPS", "grace@example.com");
    let server = served(&test, &policy, "organisations unnamed", First::Token, &[]);
    let token = server.token.clone().unwrap();
    let listen = server.listen;
    create(listen, &token, "create-1", CARD, "fo", "Export the log");
    let asked = [
        (
            "POST",
            "/v1/cards".to_owned(),
            json!({ "id": OTHER, "title": "Elsewhere", "board": "fo", "tags": [] }).to_string(),
        ),
        (
            "POST",
            format!("/v1/cards/{CARD}/comment"),
            json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": "Words." })
                .to_string(),
        ),
        ("GET", format!("/v1/cards/{CARD}"), String::new()),
    ];

    let answers = asked.each_ref().map(|(method, path, body)| {
        let keyed = by(&token, Some("unnamed-1"));
        http(listen, method, path, &pairs(&keyed), body)
    });
    let (_, first) = read(listen, &token, CARD);
    let (_, second) = read(listen, &token, OTHER);
    drop(server);
    test.remove().await.unwrap();

    for (answer, (method, path, _)) in answers.iter().zip(&asked) {
        let (status, error, fix) = refusal(answer);
        assert_eq!(
            (status, &error["code"], &error["message"]),
            (
                422,
                &json!("bad_request"),
                &json!(format!("No endpoint answers `{method} {path}`."))
            )
        );
        assert_eq!(
            fix,
            "Send one of the endpoints: `POST /v1/orgs/{org}/cards`, `POST /v1/orgs/{org}/cards/{card}/{command}`, `GET /v1/orgs/{org}/cards/{card}` and `GET /v1/orgs/{org}/settings`."
        );
    }
    assert_eq!(first["result"]["revision"], 1, "{first}");
    assert_eq!(second["error"]["code"], "no_card", "{second}");
}
