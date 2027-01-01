// SPDX-License-Identifier: Apache-2.0
//! `card resume`: a paused card's work let go on, saying why where the line does, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use wire::board::{Committed, Resume};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program};
use crate::card::{EXPECTED, Made, Sending};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places};

/// A paused card resumed, on the server. A pause given again does not put it back whole: it is another pause, at its own time.
pub(crate) const CARD_RESUME: Command = Command {
    words: "card resume",
    says: "Resume the paused card named after these words, by its id or the card's key, saying why by `--reason` where it is given, so that its work goes on, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the resume wrote. An agent on an engineer's laptop resumes what that engineer alone paused, and a card that anybody else or the program paused, alone or as well, is resumed by a person, signed in from a browser.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &[
        "card resume ABC-1",
        "card resume ABC-1 --reason 'The brief is written again.' --expect 3",
    ],
    given: "and one card",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::valued("--reason").withheld(),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card resume` with what its form read of the words after its own, the card, and `--reason`, `--expect` and `--key` where they are given: what the resume wrote, or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let sending = Sending {
        entry: &CARD_RESUME,
        given,
    };
    sending.sent(program, |_| {
        Ok(Made {
            command: wire::board::Command::Resume(Resume {
                reason: given.value("--reason").map(str::to_owned),
            }),
            ids: Vec::new(),
        })
    })
}
