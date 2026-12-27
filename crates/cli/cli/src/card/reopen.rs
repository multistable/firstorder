// SPDX-License-Identifier: Apache-2.0
//! `card reopen`: a closed card opened again, saying why, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use wire::board::{Committed, Reopen};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, Sending};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places, Unread};

/// A closed card opened again, on the server. A close does not put it back whole: a card closed by a move says no how, and a close always says one.
pub(crate) const CARD_REOPEN: Command = Command {
    words: "card reopen",
    says: "Reopen the closed card named after these words, by its id or the card's key, saying why by `--reason`, so that a card that was done goes back to working and one that was dropped to intake, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the reopen wrote.",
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
            Flag::required("--reason").withheld(),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card reopen` with what its form read of the words after its own, the card and `--reason`, then `--expect` and `--key` where they are given: what the reopen wrote, or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let &[card] = given.places.as_slice() else {
        return misread(&CARD_REOPEN, &Unread::Places(given.places.len()));
    };
    let Some(reason) = given.value("--reason") else {
        return misread(&CARD_REOPEN, &Unread::Missing("--reason"));
    };
    let sending = Sending {
        entry: &CARD_REOPEN,
        given,
        card,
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
