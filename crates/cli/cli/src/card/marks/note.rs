// SPDX-License-Identifier: Apache-2.0
//! `card note`: a step that an agent took, put on a card for people to see, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use wire::board::{Committed, Note};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, Sending};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places, Unread};

/// A step noted on a card, on the server. No command changes a note or takes one off its card.
pub(crate) const CARD_NOTE: Command = Command {
    words: "card note",
    says: "Note a step on the card named after these words, by its id or the card's key: put the words of `--text`, which say what an agent did, there for people to see, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the note wrote. A note is an agent's, sent by a turn or by an engineer's laptop, and stays as it was written; a person says the same by `card comment`.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &["card note ABC-1 --text 'Reproduced it on an empty export.'"],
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

/// Answers `card note` with what its form read of the words after its own, the card and `--text`, then `--expect` and `--key` where they are given: what the note wrote, or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(text) = given.value("--text") else {
        return misread(&CARD_NOTE, &Unread::Missing("--text"));
    };
    let sending = Sending {
        entry: &CARD_NOTE,
        given,
    };
    sending.sent(program, |_| {
        Ok(Made {
            command: wire::board::Command::Note(Note {
                text: text.to_owned(),
            }),
            ids: Vec::new(),
        })
    })
}
