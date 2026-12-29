// SPDX-License-Identifier: Apache-2.0
//! `card unlink`: a link taken off a card, by its id, saying why, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use wire::board::{Committed, LinkId, Unlink};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, Sending, an_id, id_of};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places, Unread, Written};

/// A link taken off a card, on the server. A link added again does not put it back whole: it has an id of its own.
pub(crate) const CARD_UNLINK: Command = Command {
    words: "card unlink",
    says: "Unlink the card named after these words, by its id or the card's key: remove the link of `--link` from it, by the link's id, saying why by `--reason`, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the unlink wrote.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &[
        "card unlink ABC-1 --link 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f --reason Superseded",
    ],
    given: "and one card with `--link` and `--reason`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::written("--link", LINK).required(),
            Flag::valued("--reason").withheld().required(),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// The id of a link on the card of a line.
const LINK: Written = an_id::<LinkId>("as `card show` of the card gives it under `links`");

/// Answers `card unlink` with what its form read of the words after its own, the card, `--link` and `--reason`, then `--expect` and `--key` where they are given: what the unlink wrote, or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(link) = given.value("--link") else {
        return misread(&CARD_UNLINK, &Unread::Missing("--link"));
    };
    let Some(reason) = given.value("--reason") else {
        return misread(&CARD_UNLINK, &Unread::Missing("--reason"));
    };
    let sending = Sending {
        entry: &CARD_UNLINK,
        given,
    };
    sending.sent(program, |_| {
        Ok(Made {
            command: wire::board::Command::Unlink(Unlink {
                link: id_of("--link", link, LINK)?,
                reason: reason.to_owned(),
            }),
            ids: Vec::new(),
        })
    })
}
