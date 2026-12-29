// SPDX-License-Identifier: Apache-2.0
//! `card untag`: a tag taken off a card, by its name, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use wire::board::{Committed, Untag};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::marks::{NAMED, tag_named};
use crate::card::{EXPECTED, Made, Sending};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places, Unread};

/// A tag taken off a card, on the server. A tag added again does not always put the card back whole: one that the card carried plain takes the effects that the policy has declared of its name since.
pub(crate) const CARD_UNTAG: Command = Command {
    words: "card untag",
    says: "Untag the card named after these words, by its id or the card's key: remove the tag of `--name` from it, and the tag's effects with it, but for a type that the tag gave the card, which stays, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the untag wrote.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &[
        "card untag ABC-1 --name needs-data",
        "card untag ABC-1 --name needs-data --expect 3",
    ],
    given: "and one card with `--name`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[NAMED, EXPECTED, Flag::valued("--key")],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card untag` with what its form read of the words after its own, the card and `--name`, then `--expect` and `--key` where they are given: what the untag wrote, or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(name) = given.value(NAMED.name) else {
        return misread(&CARD_UNTAG, &Unread::Missing(NAMED.name));
    };
    let sending = Sending {
        entry: &CARD_UNTAG,
        given,
    };
    sending.sent(program, |_| {
        Ok(Made {
            command: wire::board::Command::Untag(Untag {
                name: tag_named(name)?,
            }),
            ids: Vec::new(),
        })
    })
}
