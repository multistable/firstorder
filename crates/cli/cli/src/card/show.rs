// SPDX-License-Identifier: Apache-2.0
//! `card show`: a card, named by its id or its key, as the server answers it.

use client::{Client, Read};
use wire::board::CardView;
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{called, linking, moving};
use crate::commands::Command;
use crate::words::{Form, Given, Place, Places, Unread};

/// A card, as the server answers it.
pub(crate) const CARD_SHOW: Command = Command {
    words: "card show",
    says: "Show a card as the server answers it, to look at or to act on: the one named after these words, by its id or its key.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Zero,
    examples: &["card show ABC-1"],
    given: "and one card",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card show` with what its form read of the words after its own, one card by its id or its key: the card as the server answers it, whole, or the refusal whole. Where a turn runs the line, it is the turn's own card, and a line that names another is refused before any call.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<CardView>> {
    let &[card] = given.places.as_slice() else {
        return misread(&CARD_SHOW, &Unread::Places(given.places.len()));
    };
    let next = vec![moving(card), linking(card)];
    let shown = Client::new(program.transport).card(card);
    called(
        program,
        &CARD_SHOW,
        card,
        shown,
        CARD_SHOW.args(given),
        next,
        CARD_SHOW.again(given),
    )
}
