// SPDX-License-Identifier: Apache-2.0
//! The board's commands as a turn sends them, asked over HTTP on the stand-in of what a turn host asks: that each is handed on whole, and what a turn is told to do about each refusal. Which of them a turn may send is no question of the endpoint's: the engine's own `turn_endpoints/commands.rs` asks the program.

use flow_application::NotLive;
use serde_json::{Value, json};
use wire::board::Command;
use wire::{Code, Refusal, Sample as _};

use super::{CARD, Does, LASTS, own, stood};
use crate::asking::command;

/// Returns the path by which the command `name` is sent for the turn 1 of the card [`CARD`], in the organisation `local`.
fn path(name: &str) -> String {
    format!("/v1/orgs/local/turns/{CARD}/1/commands/{name}")
}

/// Sends a comment for the turn over a stand-in that does `does`, and returns what it is answered.
async fn commented(does: Does) -> (u16, Value) {
    let args = json!({ "comment": CARD, "body": "It drops a line." }).to_string();
    let (answer, _) = stood(does, move |listen| {
        command(listen, &path("comment"), &own(), "comment-1", &args)
    })
    .await;
    answer
}

/// Every command that the board has is handed on whole, by its name, with its key, the revision that the turn expects and what the attempt's token says, and is answered in the envelope that every command answers.
///
/// Scenario: a sample of each command is sent for a turn by its attempt's token, under the command's name as its key; each but a create says that it expects its card's revision 4, which a create is sent without.
///
/// Expected behavior:
/// - each is 200, with the command's name, and what the stand-in answered as its result;
/// - the stand-in was asked each time whether the token lasts, and then handed the command as it was sent, with its key and the revision.
#[tokio::test]
async fn each_command_of_a_turn_is_handed_on_whole() {
    let samples: Vec<Value> = Command::samples().iter().map(|one| json!(one)).collect();
    let sent: Vec<(&str, Value)> = Command::NAMES
        .iter()
        .map(|name| {
            let own = samples.iter().find(|sample| sample["command"] == *name);
            (*name, own.unwrap().clone())
        })
        .collect();
    let sending = sent.clone();
    let (answers, asked) = stood(Does::Answers, move |listen| {
        let each = sending.iter().map(|(name, sample)| {
            let query = if *name == "create" { "" } else { "?expect=4" };
            let path = path(name) + query;
            command(listen, &path, &own(), name, &sample["args"].to_string())
        });
        each.collect::<Vec<_>>()
    })
    .await;

    let result = json!({ "card": CARD, "revision": 3, "seqs": [7, 8] });
    let expected = sent.iter().map(|(name, _)| {
        let answer = json!({ "ok": true, "command": name, "result": result, "next_actions": [] });
        (200, answer)
    });
    assert_eq!(answers, expected.collect::<Vec<_>>());
    let attempt = json!({ "card": CARD, "turn": 1, "attempt": 1 });
    let mut bearer = attempt.clone();
    bearer["kind"] = json!("build");
    bearer["ends"] = json!(LASTS);
    let handed = sent.iter().flat_map(|(name, sample)| {
        let expects = if *name == "create" {
            Value::Null
        } else {
            json!(4)
        };
        [
            json!(["local", "lasting", attempt]),
            json!(["local", "act", bearer, sample, name, expects]),
        ]
    });
    assert_eq!(asked, handed.collect::<Vec<_>>());
}

/// The whole fix of an act that is a person's own. That each kind of ask that it names is the one that leads to the act, the engine's own `turn_endpoints/commands/persons.rs` asks the program.
const A_PERSONS: &str = "Do not send it again: from a turn it is refused, whatever anybody answers. Put one ask on the card, unless the card holds one for it already, for a person to do the act themselves, by its name, and go on with what does not wait for it. Its kind is `acceptance` for the card's yes or no, `signoff` for its sign-off, `trial` for a trial's verdict, and `question` for any other act; it is to `engineer`, or to `everyone` where the card has no engineer. Of `ci` ask nothing: landing settles it.";

/// A code by which the board refuses a command, for each thing that a turn may do about one, with the status of its answer and how the fix opens.
const FIXES: [(Code, u16, &str); 21] = [
    (
        Code::NoComment,
        404,
        "Read the turn's card, name what it holds",
    ),
    (
        Code::BadRef,
        422,
        "Send no `attach`: no file can be attached yet",
    ),
    (
        Code::NotPermitted,
        403,
        "Leave it: the same command from a turn of this kind",
    ),
    (Code::PersonOnly, 403, A_PERSONS),
    (Code::PersonAcceptance, 409, A_PERSONS),
    (
        Code::Duplicate,
        409,
        "Read the turn's card, and send nothing where it holds",
    ),
    (
        Code::BeforeAcceptance,
        409,
        "Read the turn's card. Where its `gate` is `gated` and nobody has said yes to it, put one ask of the kind `acceptance` on it, once",
    ),
    (
        Code::NoSuchMove,
        409,
        "Read the turn's card, and send what its role allows now",
    ),
    (
        Code::Held,
        409,
        "Read the turn's card, and send it nothing more: it stands paused",
    ),
    (
        Code::ReservedTag,
        422,
        "Leave it: the same command from a turn of this kind",
    ),
    (
        Code::Stale,
        409,
        "Read the turn's card again and decide on it as it stands",
    ),
    (
        Code::KeyReused,
        409,
        "Send this command under a key that no other command",
    ),
    (
        Code::EmptyWords,
        422,
        "Give the words that the refusal names",
    ),
    (
        Code::BadRequest,
        422,
        "Send the command again as the refusal's sentence says",
    ),
    (
        Code::NewerCard,
        409,
        "Send it again once the server runs a program as new",
    ),
    (
        Code::Busy,
        503,
        "Send the same command again, under the same key",
    ),
    (
        Code::Taken,
        409,
        "Send the card nothing more: a person holds it",
    ),
    (
        Code::ReopenWindow,
        409,
        "Leave it: the same command from a turn of this kind",
    ),
    (
        Code::TagConflict,
        409,
        "Keep one of the two tags that the refusal names",
    ),
    (
        Code::OverCap,
        409,
        "Send the command again as the refusal's sentence says",
    ),
    (
        Code::Leak,
        422,
        "Write it again without it: say which credential it is",
    ),
];

/// A refusal of a turn's command is told in the board's words, and says what the turn does about it, as one that acts for no person and on one card; and a turn whose attempt is not live is told that, by a command as by a read.
///
/// Scenario: a comment is sent over a stand-in that refuses it by one code after another; then over one that says that the attempt was stopped.
///
/// Expected behavior:
/// - each is answered by its code, in the refusal's own sentence, with a fix that opens as [`FIXES`] says;
/// - the last is 409 `not_live`, for the reason `stopped`, and says to end what runs the attempt.
#[tokio::test]
async fn each_refusal_of_a_turns_command_says_what_the_turn_does() {
    let mut answers = Vec::new();
    for (code, ..) in FIXES {
        let refusal = Refusal::new(code, "Tapirwords.");
        answers.push(commented(Does::Refuses(Box::new(refusal))).await);
    }
    let (status, over) = commented(Does::IsNotLive(NotLive::Stopped)).await;

    for ((status, answer), (code, expected, fix)) in answers.iter().zip(FIXES) {
        let error = &answer["error"];
        assert_eq!(
            (*status, &error["code"], &error["message"]),
            (expected, &json!(code), &json!("Tapirwords."))
        );
        assert!(answer["fix"].as_str().unwrap().starts_with(fix), "{answer}");
    }
    let error = &over["error"];
    assert_eq!(
        (status, &error["code"], &error["reason"], &over["fix"]),
        (
            409,
            &json!("not_live"),
            &json!("stopped"),
            &json!("End what runs the attempt: an attempt that is no longer live never is again.")
        )
    );
}
