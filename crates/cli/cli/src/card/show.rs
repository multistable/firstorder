// SPDX-License-Identifier: Apache-2.0
//! `card show`: a card, named by its id or its key, as the server answers it, but for what its reader may do on it, which `--detail full` adds.

use client::{Client, Read};
use wire::board::CardView;
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{called, linking, moving};
use crate::commands::Command;
use crate::words::{DETAIL, Form, Given, Place, Places, Unread, in_full};

/// A card, to look at or to act on.
pub(crate) const CARD_SHOW: Command = Command {
    words: "card show",
    says: "Show a card, to look at or to act on: the one named after these words, by its id or its key; `--detail full` adds what its reader may do on it.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Zero,
    examples: &["card show ABC-1"],
    given: "and one card",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[DETAIL],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card show` with what its form read of the words after its own, one card by its id or its key: the card as the server answers it, whole where `--detail full` is given and else as [`without_may`] leaves it, or the refusal whole. Where a turn runs the line, it is the turn's own card, of which the server says no `may`, so that the flag adds nothing; and a line that names another is refused before any call.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<CardView>> {
    let &[card] = given.places.as_slice() else {
        return misread(&CARD_SHOW, &Unread::Places(given.places.len()));
    };
    let next = vec![moving(card), linking(card)];
    let read = Client::new(program.transport).card(card);
    let shown = if in_full(given) {
        read
    } else {
        read.map(without_may)
    };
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

/// Returns `card` as the command line prints it where it is not asked in full: without `may`, what its reader may do on it. A page reads that to draw each act as on or off before anybody tries it; a reader of a line, a person or an agent, learns what may be done next from what the line offers and from a refusal.
fn without_may(mut card: Read<CardView>) -> Read<CardView> {
    card.value.may = None;
    if let Some(fields) = card.written.as_object_mut() {
        fields.shift_remove("may");
    }
    card
}
