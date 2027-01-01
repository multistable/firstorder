// SPDX-License-Identifier: Apache-2.0
//! `card pause`: a card paused, saying why where the line does, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use wire::board::{Committed, Pause};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program};
use crate::card::{EXPECTED, Made, Sending};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places};

/// A card paused, on the server. A resume does not put it back whole: a turn that the pause asked to stop ends, and another turn begins in its place.
pub(crate) const CARD_PAUSE: Command = Command {
    words: "card pause",
    says: "Pause the card named after these words, by its id or the card's key, saying why by `--reason` where it is given, so that a turn that runs on it is asked to stop and none begins until `card resume`, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the pause wrote. An engineer pauses a card, and so does an agent on their laptop, in their name, whoever else paused it already.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &[
        "card pause ABC-1",
        "card pause ABC-1 --reason 'The brief names the wrong repository.'",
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

/// Answers `card pause` with what its form read of the words after its own, the card, and `--reason`, `--expect` and `--key` where they are given: what the pause wrote, or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let sending = Sending {
        entry: &CARD_PAUSE,
        given,
    };
    sending.sent(program, |_| {
        Ok(Made {
            command: wire::board::Command::Pause(Pause {
                reason: given.value("--reason").map(str::to_owned),
            }),
            ids: Vec::new(),
        })
    })
}
