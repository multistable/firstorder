// SPDX-License-Identifier: Apache-2.0
//! Each endpoint that a laptop's token opens, as the table declares it, by the organisation that its address names: a caller reaches the organisation of their own token and no other, and learns of no other whether it exists, nor of their own once it is removed; a pool's token, which opens none of them, whatever organisation the address names; and the addresses that name none.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;

use serde_json::{Value, json};
use tokio::net::TcpListener;
use wire::access::Permission;
use wire::endpoints::Asks;

use super::panicked::endpoints_over;
use crate::calls::table::asked_of_each;
use crate::calls::{
    BETA, CARD, COMMITTED, ENDPOINTS, OTHER, beta, by, cards_of, create, ended_token, http,
    made_up, pairs, parsed, pools_token, read, read_in, served, serving, settings_of,
};
use crate::organisations::migrated;
use crate::policy::folder;
use crate::schema::admitted;
use crate::serve::{LOCAL, LOOPBACK, fresh};

/// The organisations that no token of `local` is of: `beta`, which a test may make; `gamma`, which no test makes; and a text that is no organisation's id.
const OTHERS: [&str; 3] = [BETA, "gamma", "No-Id"];

/// Sends by `token` one request to each endpoint that a laptop's token opens, of the organisation that `org` gives in the address, as [`asked_of_each`] makes it from the endpoint's row of the table; returns, beside what the endpoint asks of its caller, the whole text that each answers, its head too, but for the line of its head that says when it was sent.
fn written_at_each_endpoint(listen: SocketAddr, org: &str, token: &str) -> Vec<(Asks, String)> {
    asked_of_each(org)
        .into_iter()
        .map(|request| (request.asks, request.answered(listen, token)))
        .collect()
}

/// Sends the requests of [`written_at_each_endpoint`], and returns the status and the JSON that each answers, beside what its endpoint asks of its caller.
fn at_each_endpoint(listen: SocketAddr, org: &str, token: &str) -> Vec<(Asks, (u16, Value))> {
    written_at_each_endpoint(listen, org, token)
        .into_iter()
        .map(|(asks, answer)| (asks, parsed(&answer)))
        .collect()
}

/// Sends the requests of [`at_each_endpoint`] at an address of `org`, which is not the organisation that `token` is of, to each endpoint whose path names one, and returns what each answers so: at the one whose path names none, no address is another organisation's.
fn at_each_address_of(listen: SocketAddr, org: &str, token: &str) -> Vec<(Asks, (u16, Value))> {
    asked_of_each(org)
        .into_iter()
        .filter(|request| request.names_its_organisation)
        .map(|request| (request.asks, parsed(&request.answered(listen, token))))
        .collect()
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

/// The status, the error and the fix of a request that shows no token that is kept, to an endpoint that a laptop's token opens and that asks `asks` of its caller: one that a laptop's alone opens, the making of a pool, has a fix of its own.
fn not_signed_in(asks: Asks) -> (u16, Value, Value) {
    let fix = if asks == Asks::Permission(Permission::PoolManage) {
        "Send the request with a live laptop's token of the organisation, whose text begins with `fo_laptop_`: a pool's token makes no pool, and nor does an automation's."
    } else {
        "Call with a live token of a type that this endpoint takes, a laptop's or an automation's: on this machine's own server, for the organisation `local`, the laptop's that `up` writes to the credentials file of whoever runs it, with the server's address; for an organisation that was made with a first token, that one, its first admin's, in the file that it was written to as the organisation was made; an automation's is given once, as the automation is made, and one whose token has ended is made anew, under another id, by whoever runs the program on its database; any other is a person's to give: ask whoever runs the server for a token."
    };
    (
        401,
        json!({
            "code": "not_signed_in",
            "class": "unauthenticated",
            "message": "The request shows no token of ours that this endpoint takes and the program keeps.",
            "retryable": false,
        }),
        json!(fix),
    )
}

/// Returns the status, the error and the fix of `answer`, a refusal that the contract admits.
fn refusal((status, answer): &(u16, Value)) -> (u16, Value, Value) {
    assert!(admitted(COMMITTED, answer), "{answer}");
    (*status, answer["error"].clone(), answer["fix"].clone())
}

/// A token of one organisation at another's address is refused by one answer, whether that organisation exists, never was, or is a text that no organisation's id is, and whether the token is live, ended or made up, so that a caller learns of no organisation but their own whether it exists; and nothing is written.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; the card 1 is created; a token of `local` that has ended is kept, and the organisation `beta` is made, with a policy and a live token of its own; then the first token, the ended one and a made-up one of `local`, which is not kept, are each sent to each endpoint that a laptop's token opens and whose path names an organisation, of each of [`OTHERS`]; last, the first token reads the cards 1 and 2 of `local`, and `beta`'s token the cards 1 and 2 of `beta`.
///
/// Expected behavior:
/// - a request is made for every endpoint of the table that a laptop's token opens, but the one whose path names no organisation, and there is one at least;
/// - each answer at an address of [`OTHERS`] is 404 `no_organisation`, with one error and one fix, word for word, neither of which holds the text that the address gave;
/// - the card 1 of `local` stands at its revision 1, and there is no card 2 there, and neither card in `beta`.
#[tokio::test]
async fn another_organisations_address_is_refused_alike_whether_or_not_it_exists() {
    let test = fresh().await;
    let policy = folder("organisations apart", "OPS", "grace@example.com");
    let server = served(&test, &policy, "organisations apart", &[]);
    let token = server.token.clone();
    let listen = server.listen;
    create(listen, &token, "create-1", CARD, "fo", "Export the log");
    let ended = ended_token(&test).await;
    let theirs = beta(&test, &policy).await;

    let mut answers = Vec::new();
    for shown in [&token, &ended, &made_up(LOCAL)] {
        for org in OTHERS {
            answers.push((org, at_each_address_of(listen, org, shown)));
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

    for (org, answers) in &answers {
        for (asks, answer) in answers {
            assert_eq!(refusal(answer), no_organisation(), "{org}: {asks:?}");
        }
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
/// Scenario: the program serves on a test database brought to the program's tables with no organisation, and the organisation `beta` is made there; a made-up token of `beta` is sent to each endpoint that a laptop's token opens, of `beta`, and one of `gamma`, which there is none of, to those of `gamma`.
///
/// Expected behavior:
/// - each answer is 401 `not_signed_in`, with one error, and one fix but for the making of a pool, which has one of its own, word for word.
#[tokio::test]
async fn a_made_up_token_is_refused_alike_whether_or_not_its_organisation_exists() {
    let test = fresh().await;
    let policy = folder("organisations made up", "OPS", "grace@example.com");
    migrated(&test);
    let (running, listen) = serving(&test, &[]);
    beta(&test, &policy).await;

    let answers = [BETA, "gamma"].map(|org| {
        let shown = made_up(org);
        (org, at_each_endpoint(listen, org, &shown))
    });
    drop(running);
    test.remove().await.unwrap();

    for (org, answers) in &answers {
        for (asks, answer) in answers {
            assert_eq!(refusal(answer), not_signed_in(*asks), "{org}");
        }
    }
}

/// A pool's live token opens no endpoint of the board's, the feed's among them, and makes no pool: it is answered as a text that is no token of ours, whatever organisation the address names, so that no endpoint lets the token that is shown choose the type that it takes.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; the card 1 is created; a live token of `local` is kept for the pool `main`, and is sent to each endpoint that a laptop's token opens, of `local` and of each of [`OTHERS`]; then the first token reads the cards 1 and 2.
///
/// Expected behavior:
/// - each answer to the pool's token is 401 `not_signed_in`, with one error, and one fix but for the making of a pool, which has one of its own, word for word;
/// - the card 1 stands at its revision 1, and there is no card 2.
#[tokio::test]
async fn a_pools_live_token_opens_no_endpoint_of_the_boards() {
    let test = fresh().await;
    let policy = folder("organisations pools", "OPS", "grace@example.com");
    let server = served(&test, &policy, "organisations pools", &[]);
    let (listen, token) = (server.listen, server.token.clone());
    create(listen, &token, "create-1", CARD, "fo", "Export the log");
    let shown = pools_token(&test).await;

    let answers = [LOCAL, OTHERS[0], OTHERS[1], OTHERS[2]]
        .map(|org| (org, at_each_endpoint(listen, org, &shown)));
    let (_, first) = read(listen, &token, CARD);
    let (_, second) = read(listen, &token, OTHER);
    drop(server);
    test.remove().await.unwrap();

    for (org, answers) in &answers {
        for (asks, answer) in answers {
            assert_eq!(refusal(answer), not_signed_in(*asks), "{org}");
        }
    }
    assert_eq!(first["result"]["revision"], 1, "{first}");
    assert_eq!(second["error"]["code"], "no_card", "{second}");
}

/// An address that names no organisation of the caller's is refused before the database is asked anything, so that not even the time that the answer takes, or a store that is gone, tells one organisation from another.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; the test database is then removed; the first token is sent to each endpoint that a laptop's token opens and whose path names an organisation, of each of [`OTHERS`], and a made-up token of `beta` to those of `local`; then the first token to every endpoint that a laptop's token opens, of `local`, and a made-up token of `beta` to those of `beta`.
///
/// Expected behavior:
/// - each answer at an address that is not the token's own is 404 `no_organisation`, as where the database stands;
/// - each answer at the token's own is 503 `busy`, since the store was asked, and is alike for `local`, which there was, and `beta`, which there was not.
#[tokio::test]
async fn another_organisations_address_is_refused_before_the_database_is_asked() {
    let test = fresh().await;
    let policy = folder("organisations unasked", "OPS", "grace@example.com");
    let server = served(&test, &policy, "organisations unasked", &[]);
    let token = server.token.clone();
    let listen = server.listen;
    let theirs = made_up(BETA);
    test.remove().await.unwrap();

    let elsewhere = [
        (OTHERS[0], &token),
        (OTHERS[1], &token),
        (OTHERS[2], &token),
        (LOCAL, &theirs),
    ]
    .map(|(org, shown)| (org, at_each_address_of(listen, org, shown)));
    let own = [(LOCAL, &token), (BETA, &theirs)].map(|(org, shown)| {
        let answers = at_each_endpoint(listen, org, shown).into_iter();
        let refusals = answers.map(|(_, answer)| refusal(&answer));
        refusals.collect::<Vec<_>>()
    });
    drop(server);

    for (org, answers) in &elsewhere {
        for (asks, answer) in answers {
            assert_eq!(refusal(answer), no_organisation(), "{org}: {asks:?}");
        }
    }
    for (status, error, _) in &own[0] {
        assert_eq!((*status, &error["code"]), (503, &json!("busy")), "{error}");
    }
    assert_eq!(own[0], own[1]);
}

/// Once an organisation is removed, a token of it is answered as a token of an organisation that never was, byte for byte, whether it was live, had ended or was never kept, so that whoever holds one learns nothing from the answer of whether there was an organisation, or a token.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; a token of `local` that has ended is kept; those two, and a made-up one of `local`, each read the settings of `local`; `local` is marked removed by hand; then each of the three is sent to each endpoint that a laptop's token opens, of `local`, and a made-up token of `gamma`, which there is none of, to those of `gamma`.
///
/// Expected behavior:
/// - before the removal, the first token reads the settings, the ended one is refused `token_ended`, and the made-up one `not_signed_in`;
/// - after it, each answer is `gamma`'s at the same endpoint, in every byte of its head and its body but the time at which it was sent, and that one is 401 `not_signed_in`.
#[tokio::test]
async fn a_removed_organisations_token_is_answered_as_one_of_none_that_was() {
    let test = fresh().await;
    let policy = folder("organisations removed", "OPS", "grace@example.com");
    let server = served(&test, &policy, "organisations removed", &[]);
    let listen = server.listen;
    let ended = ended_token(&test).await;
    let shown = [server.token.clone(), ended, made_up(LOCAL)];

    let before = shown
        .each_ref()
        .map(|token| settings_of(LOCAL, listen, token).1["error"]["code"].clone());
    test.kept("UPDATE organisations SET removed = made WHERE id = 'local'")
        .await
        .unwrap();
    let removed = shown
        .each_ref()
        .map(|token| written_at_each_endpoint(listen, LOCAL, token));
    let never = written_at_each_endpoint(listen, "gamma", &made_up("gamma"));
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(
        before,
        [Value::Null, json!("token_ended"), json!("not_signed_in")]
    );
    for (asks, answer) in &never {
        assert_eq!(refusal(&parsed(answer)), not_signed_in(*asks));
    }
    for answers in &removed {
        assert_eq!(answers, &never);
    }
}

/// A request that its token's own text refuses makes no store, so that no store is asked anything of it; and one whose token is of the organisation that its address names makes that one's stores, once.
///
/// Scenario: the endpoints are served in the test's own process over stores whose making is counted and then panics, so that none is ever made; a made-up token of `local` is sent to each endpoint that a laptop's token opens and whose path names an organisation, of each of [`OTHERS`], and a text that is no token of ours to every one that a laptop's token opens, of `local`; then the made-up token to those of `local`.
///
/// Expected behavior:
/// - the answers elsewhere are 404 `no_organisation`, and those of no token 401 `not_signed_in`, with no store made;
/// - the last requests, of the made-up token to `local`, make their stores once each.
#[tokio::test]
async fn a_request_refused_by_its_tokens_text_makes_no_store() {
    let made = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&made);
    let endpoints = endpoints_over(move || -> ! {
        counted.fetch_add(1, Ordering::SeqCst);
        panic!("A request asked for its stores, which this test never makes.")
    });
    let socket = TcpListener::bind(LOOPBACK).await.unwrap();
    let listen = socket.local_addr().unwrap();

    let asking = tokio::task::spawn_blocking(move || {
        let ours = made_up(LOCAL);
        let elsewhere = OTHERS.map(|org| at_each_address_of(listen, org, &ours));
        let unknown = at_each_endpoint(listen, LOCAL, "no-token");
        let refused = made.load(Ordering::SeqCst);
        let own = at_each_endpoint(listen, LOCAL, &ours);
        let made = [refused, made.load(Ordering::SeqCst)];
        (elsewhere, unknown, own.len(), made)
    });
    let (elsewhere, unknown, own, made) = tokio::select! {
        asked = asking => asked.unwrap(),
        ended = axum::serve(socket, endpoints) => panic!("the server ended: {ended:?}"),
    };

    for (_, answer) in elsewhere.iter().flatten() {
        assert_eq!(refusal(answer), no_organisation());
    }
    for (asks, answer) in &unknown {
        assert_eq!(refusal(answer), not_signed_in(*asks));
    }
    assert_eq!(made, [0, own]);
}

/// How many times each of two organisations reads its card while the other reads its own.
const ROUNDS: usize = 8;

/// Two organisations that hold a card of one id, made under one command key on a board of one prefix, each reach their own alone, by its id and by its key, though both ask at once: this holds the endpoints with the row rule under them, since the front runs its stores as the callers' database role, which that rule binds, and so it would pass though a store's statement forgot its organisation. That a store's own statements alone keep to one organisation is held by the stores' own tests, which run them as the migrations' database role too, which no row rule binds.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; the organisation `beta` is made there, with the same policy and a live token of its own; each creates the card 1 on `fo` under the key `create-1`, `local` titled `Ours` and `beta` titled `Theirs`; `local` sends its card a comment; then both read the card 1 at once, each by its own token at its own address, by the card's id and by its key, [`ROUNDS`] times.
///
/// Expected behavior:
/// - both creates are answered 200, neither as the other's receipt nor as a duplicate;
/// - both cards have one key;
/// - each read answers the reader's own card: `Ours`, with its comment, at the revision 2, and `Theirs`, with none, at the revision 1.
#[tokio::test]
async fn two_organisations_reach_their_own_card_of_one_id_and_one_key() {
    let test = fresh().await;
    let policy = folder("organisations two", "OPS", "grace@example.com");
    let server = served(&test, &policy, "organisations two", &[]);
    let listen = server.listen;
    let callers = [
        (LOCAL, server.token.clone(), "Ours"),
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
    let comment = json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": "Words." });
    let commented = http(
        listen,
        "POST",
        &format!("{}/{CARD}/comment", cards_of(LOCAL)),
        &pairs(&by(ours, Some("comment-1"))),
        &comment.to_string(),
    );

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
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; the card 1 is created; the first token then creates the card 2, comments on the card 1 and reads it, each at its address with no organisation in it; the cards are read at `local`.
///
/// Expected behavior:
/// - each of the three is 422 `bad_request`, that no endpoint answers it, by its method and its path, and its fix names each endpoint as it is;
/// - the card 1 stands at its revision 1, and there is no card 2.
#[tokio::test]
async fn an_address_that_names_no_organisation_is_no_endpoints() {
    let test = fresh().await;
    let policy = folder("organisations unnamed", "OPS", "grace@example.com");
    let server = served(&test, &policy, "organisations unnamed", &[]);
    let token = server.token.clone();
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
        assert_eq!(fix, ENDPOINTS);
    }
    assert_eq!(first["result"]["revision"], 1, "{first}");
    assert_eq!(second["error"]["code"], "no_card", "{second}");
}
