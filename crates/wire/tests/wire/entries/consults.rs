// SPDX-License-Identifier: Apache-2.0
//! A consult, as the command that asks it, the lines about it and the card's view write it.

use firstorder_wire::board::{Command, ConsultAsked, ConsultUnanswered, ConsultView};
use firstorder_wire::{Open, Sample};
use serde_json::{Value, json};

use crate::contracts::{COMMANDS, EVENTS, admits, definition, schema};

/// The question of the samples.
const ASKED: &str = "Does any export of this year hold a policy with no end date?";

/// Returns the id numbered `n`, as it is written.
fn id(n: u32) -> Value {
    json!(format!("00000000-0000-0000-0000-{n:012x}"))
}

/// A consult's lines and its command are written in their published forms, which their definitions admit, and read back; and why one goes unanswered is a word of a set that may grow.
///
/// Scenario: each sample of `consult.asked` and of `consult.unanswered` is written as JSON, held to the committed definition of its kind, and read again; the first is held to the definition of the command `consult` too, and read as its arguments; and the second is given a reason that no program knows.
///
/// Expected behavior:
/// - the first says the consult's id and its question, and the command takes the same words;
/// - the second says the consult's id and why, `turn_ended` or `no_slot`;
/// - each reads back as its sample, and a reason that the program does not know is kept as it came.
#[test]
fn a_consults_lines_are_written_in_their_published_forms() {
    let (events, commands) = (schema(EVENTS), schema(COMMANDS));
    let (asked, unanswered) = (ConsultAsked::samples(), ConsultUnanswered::samples());

    let question = json!({"consult": id(70), "question": ASKED});
    assert_eq!(json!(asked), json!([question]));
    assert!(admits(&definition(&events, "consult.asked"), &question));
    assert!(admits(&definition(&commands, "consult"), &question));
    let command = json!({"command": "consult", "args": question});
    let read: Command = serde_json::from_value(command.clone()).unwrap();
    assert_eq!(json!(read), command);
    assert_eq!(
        serde_json::from_value::<ConsultAsked>(question).unwrap(),
        asked[0]
    );

    let of_kind = definition(&events, "consult.unanswered");
    assert_eq!(
        json!(unanswered),
        json!([
            {"consult": id(70), "why": "turn_ended"},
            {"consult": id(70), "why": "no_slot"},
        ])
    );
    for sample in &unanswered {
        let written = json!(sample);
        assert!(admits(&of_kind, &written), "{written}");
        assert_eq!(
            &serde_json::from_value::<ConsultUnanswered>(written).unwrap(),
            sample
        );
    }
    let newer = json!({"consult": id(70), "why": "newer"});
    let kept: ConsultUnanswered = serde_json::from_value(newer.clone()).unwrap();
    assert!(admits(&of_kind, &newer));
    assert_eq!(kept.why, Open::Unknown(json!("newer")));
    assert_eq!(json!(kept), newer);
}

/// A card's view says of a consult what it asks, who asked it and when, and, once it is settled, how, when and why, each only where it is so.
///
/// Scenario: each sample of a consult on a card's view is written as JSON, and read again.
///
/// Expected behavior:
/// - one that went unanswered says so, when and why, and that its question hides something;
/// - one whose card was closed says so and when, and no reason;
/// - one that stands says none of them, and nothing of hidden text;
/// - each reads back as its sample.
#[test]
fn a_consult_on_a_cards_view_says_how_it_was_settled_only_once_it_is() {
    let samples = ConsultView::samples();
    let written = json!(samples);

    let time = written[0]["at"].clone();
    let stands = |n: u32| json!({"consult": id(n), "asker": id(7), "at": time, "question": ASKED});
    let with = |mut told: Value, fields: Value| {
        let fields = fields.as_object().unwrap().clone();
        told.as_object_mut().unwrap().extend(fields);
        told
    };
    let unanswered = json!({
        "question": format!("{ASKED}\u{e0041}"),
        "question_hides": true,
        "settled": "unanswered",
        "settled_at": time,
        "why": "turn_ended",
    });
    let closed = json!({"settled": "card_closed", "settled_at": time});
    assert_eq!(
        written,
        json!([
            with(stands(70), unanswered),
            with(stands(71), closed),
            stands(72)
        ])
    );
    assert_eq!(
        serde_json::from_value::<Vec<ConsultView>>(written).unwrap(),
        samples
    );
}
