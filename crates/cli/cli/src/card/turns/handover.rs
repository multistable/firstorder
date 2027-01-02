// SPDX-License-Identifier: Apache-2.0
//! `card handover`: the answer that an investigation's turn gives the consult that stands on its own card, as a comment, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use serde_json::Value;
use wire::board::{Committed, Handover};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, Sending};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places, Unread};

/// An investigation's answer to the question that a build of its card asked, on the server. No command takes it back: a consult is answered once, and stays answered though its comment is withdrawn.
pub(crate) const CARD_HANDOVER: Command = Command {
    words: "card handover",
    says: "Hand over to the build that asked, on the card named after these words, by its id or the card's key: answer the consult that stands there with the words of `--text`, as a comment of this turn's, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the hand-over wrote. An investigation's turn sends it, once for each consult. Where this turn's words are held, the comment is held too, and the answer says so. A build of the card goes on once this turn has ended and nothing holds the answer.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &["card handover ABC-1 --text 'The second table holds the old rows.'"],
    given: "and one card with `--text`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::valued("--text").withheld().required(),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card handover` with what its form read of the words after its own, the card and `--text`, then `--expect` and `--key` where they are given: what the hand-over wrote, or the refusal whole. The id of the comment that holds the answer is made from the run's key, so the same line sent again under the key that it printed is the same command.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(text) = given.value("--text") else {
        return misread(&CARD_HANDOVER, &Unread::Missing("--text"));
    };
    let sending = Sending {
        entry: &CARD_HANDOVER,
        given,
    };
    sending.sent(program, |key| {
        let comment = client::comment(key);
        Ok(Made {
            command: wire::board::Command::Handover(Handover {
                comment,
                text: text.to_owned(),
            }),
            ids: vec![("comment", Value::from(comment.to_string()))],
        })
    })
}
