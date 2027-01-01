// SPDX-License-Identifier: Apache-2.0
//! `card reopen`: a closed card opened again, saying why, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use wire::board::{Committed, Reopen};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, Sending};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places, Unread};

/// A closed card opened again, on the server. No later command puts it back whole: a card closed again is closed at a new time.
pub(crate) const CARD_REOPEN: Command = Command {
    words: "card reopen",
    says: "Reopen the closed card named after these words, by its id or the card's key, saying why by `--reason`, so that a card that was done goes back to working and one that was dropped to intake, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the reopen wrote. An agent on an engineer's laptop reopens what that engineer closed, and a card that anybody else or the program closed is reopened by a person, signed in from a browser.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Zero,
    examples: &[
        "card reopen ABC-1 --reason Regressed",
        "card reopen ABC-1 --reason Regressed --expect 3",
    ],
    given: "and one card with `--reason`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::valued("--reason").withheld().required(),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card reopen` with what its form read of the words after its own, the card and `--reason`, then `--expect` and `--key` where they are given: what the reopen wrote, or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(reason) = given.value("--reason") else {
        return misread(&CARD_REOPEN, &Unread::Missing("--reason"));
    };
    let sending = Sending {
        entry: &CARD_REOPEN,
        given,
    };
    sending.sent(program, |_| {
        Ok(Made {
            command: wire::board::Command::Reopen(Reopen {
                reason: reason.to_owned(),
            }),
            ids: Vec::new(),
        })
    })
}
