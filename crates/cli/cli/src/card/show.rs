// SPDX-License-Identifier: Apache-2.0
//! `card show`: a card, named by its id or its key, as the server answers it.

use client::{Client, Read};
use serde_json::{Map, Value};
use wire::Envelope;
use wire::board::CardView;

use crate::answers::{Program, misread};
use crate::card::{answered, linking, moving, show};
use crate::commands::CARD_SHOW;
use crate::words::{Given, Unread};

/// Answers `card show` with what its form read of the words after its own, one card by its id or its key: the card as the server answers it, whole, or the refusal whole.
pub(crate) fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<CardView>> {
    let command = CARD_SHOW.line();
    let &[card] = given.places.as_slice() else {
        return misread(&CARD_SHOW, &Unread::Places(given.places.len()));
    };
    let args = Map::from_iter([("card".to_owned(), Value::from(card))]);
    let next = vec![moving(card), linking(card)];
    let shown = Client::new(program.transport).card(card);
    answered(&command, shown, args, next, show(card))
}
