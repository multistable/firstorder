// SPDX-License-Identifier: Apache-2.0
//! What a turn is answered whose words are held: that they are kept and held, in a sentence, and the same again under the same key; and what every other caller and every other turn is answered, which says nothing of it.

use firstorder_board_application::{Judging, MayRead};
use serde_json::{Value, json};
use wire::access::{Caller, Classification, Kind, Turn};
use wire::board::{ActorId, AskId, Command, Committed};

use crate::given::{caller, card, comment, commit, judging, kept, key, sent, untaken};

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
