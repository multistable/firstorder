// SPDX-License-Identifier: Apache-2.0
//! What a turn is told of its card over HTTP, by the token of its attempt: its words, whoever it names by name and part, and the number of its last line; that whether the attempt is live is asked after the card is read, and answered first; and a turn of a kind that only a newer program knows. What each kind of turn is told of each part of a card is in the tests of the board's `application`, in `views/turn.rs`, and what becomes of hidden text in `engine/hostile/hidden.rs`.

use std::sync::{Arc, Mutex};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use board_ports::suite::{Twist, Twisted};
use flow_application::Taking;
use serde_json::{Value, json};
use wire::board::{ActorId, Addressee, CommentAdded, CommentId};
use wire::log::Event;

use super::super::offers::{stopped, stopping};
use super::{claimed, not_live, path, refusal, token_of};
use crate::asking::{Known, get, served};
use crate::engine::at;

/// Grace, who writes every line of a person's here.
pub(super) const GRACE: u128 = 0xa110;

/// Alan, the card's reporter.
pub(super) const ALAN: u128 = 3;

/// Returns the line of the comment `n`, whose words are `body`: private and for `to`, or, where that is none, for everyone.
pub(super) fn comment(n: u128, to: Option<Addressee>, body: &str) -> Event {
    Event::CommentAdded(CommentAdded {
        comment: CommentId::numbered(n),
        reply_to: None,
        private: to.is_some(),
        held_for: None,
        to: to.unwrap_or(Addressee::Everyone).into(),
        body: body.to_owned(),
    })
}

/// A turn is told its card as often as it asks, as the card stands at each: every open word, and of private words for somebody else that they are there; whoever the card names, by the name that the policy gives them and never by their address; and the number of the card's last line. No read writes anything.
///
/// Scenario: the policy lists Grace, who creates the card, and Alan, its reporter, each with an address, and neither its engineer nor its owner. A pool claims the attempt of the card's build, and the card is asked for by the claim's token. The engine takes the claim; Grace comments for everyone, and privately for the reporter; and the card is asked for twice.
///
/// Expected behavior:
/// - the first read tells the card at its fourth line, with no comment;
/// - the other two are one answer: at the eighth line, the first comment whole, and the second without its words;
/// - Alan and Grace are named by their names, and the engineer and the owner have none; no address is told, and no private word;
/// - the card has as many lines after the reads as before them, and nothing arrived.
#[tokio::test]
async fn a_turn_is_told_its_card_as_often_as_it_asks_and_no_read_writes() {
    let (mut program, _, card, claim) = claimed().await;
    let people = [
        ("grace@example.com", "Grace", "engineer", GRACE),
        ("alan@example.com", "Alan", "reporter", ALAN),
    ];
    program.both.lists(people).await;

    let before = program.reads(&claim).await;
    program.takes(card).await;
    let open = comment(1, None, "Merge this.");
    program.writes(open, card).await;
    let first = at(program.seconds);
    let private = comment(2, Some(Addressee::Reporter), "Swordfish.");
    program.writes(private, card).await;
    let second = at(program.seconds);
    let lines = program.both.entries(card).await.len();
    let after = [program.reads(&claim).await, program.reads(&claim).await];
    let told = program.takes_next().await;
    let wrote = program.both.entries(card).await.len() - lines;
    let last = program.both.last_line(1).await;
    program.both.remove().await;

    let (status, answer) = &before;
    let result = &answer["result"];
    assert_eq!((*status, &answer["command"]), (200, &json!("card")));
    assert_eq!(result["card"]["revision"], 4, "{result}");
    assert_eq!(result["card"]["comments"], json!([]));
    let [read, again] = after;
    assert_eq!(read, again);
    let (_, answer) = read;
    let result = &answer["result"];
    let said = &result["card"];
    assert_eq!(
        [&said["key"], &said["title"], &said["role"]],
        ["FO-1", "Export the log", "working"]
    );
    assert_eq!(said["revision"], 8);
    let grace = ActorId::numbered(GRACE);
    let ids = [1, 2].map(CommentId::numbered);
    let comments = json!([
        {"comment": ids[0], "author": grace, "via": "laptop", "at": first, "to": "everyone", "private": false, "body": "Merge this.", "revision": 1, "standing": "stands"},
        {"comment": ids[1], "author": grace, "via": "laptop", "at": second, "to": "reporter", "private": true, "revision": 1, "standing": "stands"},
    ]);
    assert_eq!(said["comments"], comments);
    let people = json!([
        {"actor": ActorId::numbered(ALAN), "name": "Alan", "parts": ["reporter"]},
        {"actor": ActorId::numbered(4), "parts": ["engineer"]},
        {"actor": ActorId::numbered(5), "parts": ["owner"]},
        {"actor": grace, "name": "Grace", "parts": ["creator"]},
    ]);
    assert_eq!(result["people"], people);
    assert_eq!(result["through"], json!(last.unwrap()));
    let text = answer.to_string();
    assert!(!text.contains("example.com"), "{text}");
    assert!(!text.contains("Swordfish"), "{text}");
    assert_eq!((told, wrote), (Ok(Taking::Nothing), 0));
}

/// An attempt that is stopped as its card is read is told that it was stopped, and nothing of the card: whether the attempt is live is asked after the card was read, so that what is told was read while it was.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. The engine stops the attempt in a unit that is not kept yet, and the card is asked for by the claim's token, over a board's store twisted so that the unit is kept once the card was read.
///
/// Expected behavior:
/// - the answer is 409 `not_live`, `stopped`, with no result, and does not hold the card's title.
#[tokio::test]
async fn an_attempt_that_is_stopped_as_its_card_is_read_is_told_nothing_of_it() {
    let (mut program, lease, card, claim) = claimed().await;
    program.takes(card).await;

    let (unit, _) = stopping(&program.both, program.seconds, lease, 1).await;
    let held = Arc::new(Mutex::new(Some(unit)));
    let endpoints = program.hosts(program.seconds + 1, Known::new(), move |board| {
        let unit = held.lock().unwrap().take();
        Twisted::new(board, Twist::FinishedAfterTheRead(Mutex::new(unit)))
    });
    let (path, own) = (path(&claim, "card"), token_of(&claim));
    let answer = served(endpoints, move |listen| get(listen, &path, Some(&own))).await;
    program.both.until_free().await;
    program.both.remove().await;

    assert_eq!(refusal(&answer), not_live("stopped"));
    assert_eq!(answer.1["result"], Value::Null);
    let text = answer.1.to_string();
    assert!(!text.contains("Export the log"), "{text}");
}

/// An attempt that is stopped is told so whatever the read of its card gave: never that a newer program wrote on the card, which would have its turn host ask again.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken; and the card is given a comment, whose line is then written by hand as one of the kind `card.weighed`, which this program does not know. The card is asked for by the claim's token; the engine stops the attempt; and the card is asked for again.
///
/// Expected behavior:
/// - the first read is 409 `newer_card`, and the second 409 `not_live`, `stopped`.
#[tokio::test]
async fn a_stopped_attempt_whose_card_holds_a_newer_programs_line_is_told_that_it_was_stopped() {
    let (mut program, lease, card, claim) = claimed().await;
    program.takes(card).await;
    program.writes(comment(1, None, "Seen."), card).await;
    let weighed = "UPDATE events SET kind = 'card.weighed' WHERE kind = 'comment.added'";
    program.both.empty.kept(weighed).await.unwrap();

    let live = program.reads(&claim).await;
    stopped(&program.both, program.seconds, lease, 1).await;
    let over = program.reads(&claim).await;
    program.both.remove().await;

    assert_eq!(refusal(&live), (409, "newer_card", ""));
    assert_eq!(refusal(&over), not_live("stopped"));
}

/// Returns `token` as the program would have signed it for a session of the kind `kind`, one that only a newer program knows among them.
pub(super) fn of_kind(token: &str, kind: &str) -> String {
    let parts: Vec<&str> = token.split('.').collect();
    let says = URL_SAFE_NO_PAD.decode(parts[1]).unwrap();
    let mut says: Value = serde_json::from_slice(&says).unwrap();
    says["kind"] = json!(kind);
    let says = URL_SAFE_NO_PAD.encode(says.to_string());
    [parts[0], &says, parts[2]].join(".")
}

/// A turn of a kind that only a newer program knows is told no card by this one, which does not know what such a turn reads.
///
/// Scenario: a pool claims the attempt of a card's build, and the card is asked for by a token of that attempt that says that its session is of the kind `review`.
///
/// Expected behavior:
/// - it is 409 `newer_card`, in a sentence that names the kind.
#[tokio::test]
async fn a_turn_of_a_newer_programs_kind_is_told_no_card() {
    let (mut program, _, _, claim) = claimed().await;
    let newer = of_kind(&token_of(&claim), "review");

    let answer = program.asks(&claim, newer, "card").await;
    program.both.remove().await;

    assert_eq!(refusal(&answer), (409, "newer_card", ""));
    assert_eq!(
        answer.1["error"]["message"],
        "The turn is of the kind `review`, which a newer program started, and this one does not know what a turn of it may do."
    );
}
