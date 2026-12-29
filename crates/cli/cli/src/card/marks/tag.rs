// SPDX-License-Identifier: Apache-2.0
//! `card tag`: a tag put on a card, by its name, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use wire::board::{Committed, Tag};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::marks::{NAMED, tag_named};
use crate::card::{EXPECTED, Made, Sending};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places, Unread};

/// A tag put on a card, on the server. An untag does not always put the card back whole: a tag that the policy declares may give the card its type, which stays.
pub(crate) const CARD_TAG: Command = Command {
    words: "card tag",
    says: "Tag the card named after these words, by its id or the card's key, with the tag of `--name`, which takes the effects that the policy declares of a tag of that name, where it declares one, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the tag wrote.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &[
        "card tag ABC-1 --name needs-data",
        "card tag ABC-1 --name needs-data --expect 3",
    ],
    given: "and one card with `--name`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[NAMED, EXPECTED, Flag::valued("--key")],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card tag` with what its form read of the words after its own, the card and `--name`, then `--expect` and `--key` where they are given: what the tag wrote, or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(name) = given.value(NAMED.name) else {
        return misread(&CARD_TAG, &Unread::Missing(NAMED.name));
    };
    let sending = Sending {
        entry: &CARD_TAG,
        given,
    };
    sending.sent(program, |_| {
        Ok(Made {
            command: wire::board::Command::Tag(Tag {
                name: tag_named(name)?,
            }),
            ids: Vec::new(),
        })
    })
}
