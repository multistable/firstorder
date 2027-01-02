// SPDX-License-Identifier: Apache-2.0
//! What a turn is answered whose words are held: that they are kept and held, in a sentence, and the same again under the same key; what every other caller and every other turn is answered, which says nothing of it; and what an engineer is answered who passes held words on.

use firstorder_board_application::{Judging, MayRead};
use serde_json::{Value, json};
use wire::access::{Caller, Classification, Kind, Turn};
use wire::board::{ActorId, AskId, Command, Committed};

use crate::given::{caller, card, comment, commit, judging, kept, key, pass, sent, untaken};

/// Returns the live turn of `kind` on the card 1.
fn turn(kind: Kind) -> Caller {
    Caller::Turn(Turn {
        actor: ActorId::numbered(0xd001),
        kind,
        card: card(1),
        number: wire::flow::TurnNumber::FIRST,
        live: true,
    })
}

/// Returns the policy of the board `main` under which an investigation may read data of `class` at the most, and a build internal data.
fn reading(class: Classification) -> Judging {
    let mut judging = judging(&["main"]);
    judging.may_read = MayRead {
        build: Classification::Internal,
        investigate: class,
    };
    judging
}

/// Returns an ask of the card's reporter.
fn ask() -> Command {
    let args = json!({
        "ask": AskId::numbered(1),
        "kind": "question",
        "to": "reporter",
        "question": "Which customer is it?",
        "options": [],
        "need": "missing_context",
    });
    serde_json::from_value(json!({ "command": "ask", "args": args })).unwrap()
}

/// Returns a note.
fn note() -> Command {
    let text = "Read the customer's record.".to_owned();
    serde_json::from_value(json!({ "command": "note", "args": { "text": text } })).unwrap()
}

/// Returns a close of a card, as one that was answered.
fn close() -> Command {
    let args = json!({ "how": "answer" });
    serde_json::from_value(json!({ "command": "close", "args": args })).unwrap()
}

/// Whoever passes a held comment on is answered what stands of the card's asks: that this one is settled, and whether another still waits or the card is closed; the same is answered when the key is sent again; and nobody else is answered it.
///
/// Scenario: an engineer creates the card 1, and an investigation that may read private data comments on it. The engineer passes the comment on; the investigation comments once more; the engineer passes the first comment on again, sends that once more under its key, and comments themselves. Then they close the card, on which the second comment waits still, and pass it on.
///
/// Expected behavior:
/// - of the first, no other ask waits; of the second, and when its key is sent again, another does; and of the last, the card is closed: each in the sentence that this test writes out, as `passed`, and with no `held`;
/// - every other answer says nothing of it.
#[tokio::test]
async fn whoever_passes_held_words_on_is_answered_what_still_waits() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    let private = reading(Classification::Restricted);
    let (investigation, engineer) = (turn(Kind::Investigate), caller());

    let mut met = Vec::new();
    for (by, command, under) in [
        (&investigation, comment(1, "Theirs."), "first"),
        (&engineer, pass(11, 1, "Theirs."), "passes"),
        (&investigation, comment(2, "Theirs too."), "second"),
        (&engineer, pass(12, 1, "One's."), "again"),
        (&engineer, pass(12, 1, "One's."), "again"),
        (&engineer, comment(3, "Read."), "says"),
        (&engineer, close(), "closes"),
        (&engineer, pass(13, 2, "Theirs too."), "late"),
    ] {
        let key = key(under);
        let answer = commit(&store, &private, card(1), &command, by, &key, None).await;
        met.push(json!(answer.unwrap()));
    }
    empty.remove().await.unwrap();

    let alone = "The ask to pass these words on is settled, and no other ask on the card waits. The card stays where it is until it is moved.";
    let beside = "The ask to pass these words on is settled. Another ask on the card still waits, and the card stays where it is until it is moved.";
    let closed = "The ask to pass these words on is settled, and the card is closed already.";
    let passed: Vec<Option<&str>> = met.iter().map(|answer| answer["passed"].as_str()).collect();
    let said = [alone, beside, beside, closed].map(Some);
    assert_eq!([passed[1], passed[3], passed[4], passed[7]], said);
    assert_eq!([passed[0], passed[2], passed[5], passed[6]], [None; 4]);
    for answer in [&met[1], &met[3], &met[7]] {
        assert_eq!(answer.get("held"), None, "{answer}");
    }
    assert_eq!(met[4], met[3]);
}

/// An ask of the card's that holds no comment is another that waits too: whoever passes held words on while one is open is told that another ask still waits.
///
/// Scenario: an engineer creates the card 1, a build asks its reporter a question, and an investigation that may read private data comments on it. The engineer passes the comment on, and the question is open still.
///
/// Expected behavior:
/// - the engineer is answered that another ask on the card still waits, in the sentence that this test writes out, as `passed`.
#[tokio::test]
async fn an_open_question_is_another_ask_that_waits_once_held_words_are_passed_on() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    let private = reading(Classification::Restricted);

    let mut met = Vec::new();
    for (by, command, under) in [
        (turn(Kind::Build), ask(), "asks"),
        (turn(Kind::Investigate), comment(1, "Theirs."), "comments"),
        (caller(), pass(11, 1, "Theirs."), "passes"),
    ] {
        let key = key(under);
        let answer = commit(&store, &private, card(1), &command, &by, &key, None).await;
        met.push(answer.unwrap().passed);
    }
    empty.remove().await.unwrap();

    let beside = "The ask to pass these words on is settled. Another ask on the card still waits, and the card stays where it is until it is moved.";
    assert_eq!(met, [None, None, Some(beside.to_owned())]);
}

/// A turn whose comment or ask is held is answered that it is kept and held, in one sentence that names nobody and that says it is no refusal; the same is answered when its key is sent again; and nobody else is answered it.
///
/// Scenario: an engineer creates the card 1. An investigation that may read private data comments on it, sends the same comment again under its key, asks its reporter something and writes a note; a build and the engineer each comment; and an investigation that reads internal data alone comments and asks.
///
/// Expected behavior:
/// - the comment and the ask are each answered the sentence that this test writes out, as `held`, and the comment again the same as at first;
/// - the note, the build's comment, the engineer's and both of the last investigation's are each answered with no `held`.
#[tokio::test]
async fn a_turn_whose_words_are_held_is_answered_so_and_again_under_its_key() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    let private = reading(Classification::Restricted);
    let internal = reading(Classification::Internal);
    let other = AskId::numbered(2);
    let mut asked = ask();
    if let Command::Ask(ask) = &mut asked {
        ask.ask = other;
    }
    let (investigation, build) = (turn(Kind::Investigate), turn(Kind::Build));

    let mut met = Vec::new();
    for (judging, by, command, under) in [
        (&private, &investigation, comment(1, "Theirs."), "comment"),
        (&private, &investigation, comment(1, "Theirs."), "comment"),
        (&private, &investigation, ask(), "ask"),
        (&private, &investigation, note(), "note"),
        (&private, &build, comment(2, "Built."), "build"),
        (&private, &caller(), comment(3, "Read."), "engineer"),
        (&internal, &investigation, comment(4, "Ours."), "open"),
        (&internal, &investigation, asked, "open-ask"),
    ] {
        let key = key(under);
        let answer = commit(&store, judging, card(1), &command, by, &key, None).await;
        met.push(answer.unwrap());
    }
    empty.remove().await.unwrap();

    let held = "Kept, and held for the card's engineer, who decides whether to pass it on: this is no refusal, so do not write it again.";
    let said = |answer: &Committed| json!(answer).get("held").cloned();
    let told: Vec<Option<Value>> = met.iter().map(said).collect();
    let sentence = Some(json!(held));
    assert_eq!(told[..3], [sentence.clone(), sentence.clone(), sentence]);
    assert_eq!(told[3..], [const { None::<Value> }; 5]);
    assert_eq!(met[1], met[0]);
}
