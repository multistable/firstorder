// SPDX-License-Identifier: Apache-2.0
//! `card consult`: a question that a build's turn puts to an investigation of its own card, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use serde_json::Value;
use wire::board::{Committed, Consult};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, Sending};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places, Unread};

/// A build's question to an investigation of its card, on the server. No command takes it back: it stands until it is settled.
pub(crate) const CARD_CONSULT: Command = Command {
    words: "card consult",
    says: "Consult an investigation on the card named after these words, by its id or the card's key: put the question of `--question`, which everyone who reads the card is shown, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the consult wrote. A build's turn sends it, on its own card and one question at a time. Nothing comes back to this turn, so finish it: an investigation begins once this turn has ended, and may answer by `card handover`. A build begins after that, once nothing holds the answer; or with no answer, where the investigation gave none or the pool has no slot for one.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &["card consult ABC-1 --question 'Which of the two tables holds the old rows?'"],
    given: "and one card with `--question`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::valued("--question").withheld().required(),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card consult` with what its form read of the words after its own, the card and `--question`, then `--expect` and `--key` where they are given: what the consult wrote, or the refusal whole. The consult's id is made from the run's key, so the same line sent again under the key that it printed is the same command.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(question) = given.value("--question") else {
        return misread(&CARD_CONSULT, &Unread::Missing("--question"));
    };
    let sending = Sending {
        entry: &CARD_CONSULT,
        given,
    };
    sending.sent(program, |key| {
        let consult = client::consult(key);
        Ok(Made {
            command: wire::board::Command::Consult(Consult {
                consult,
                question: question.to_owned(),
            }),
            ids: vec![("consult", Value::from(consult.to_string()))],
        })
    })
}
