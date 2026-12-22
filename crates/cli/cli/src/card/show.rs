// SPDX-License-Identifier: Apache-2.0
//! `card show`: a card, named by its id or its key, as the server answers it.

use std::ffi::OsString;

use client::{Client, Read};
use serde_json::{Map, Value};
use wire::Envelope;
use wire::board::CardView;

use crate::answers::Program;
use crate::card::{answered, linking, moving, show, unread};
use crate::commands::CARD_SHOW;
use crate::words::read;

/// Returns the card that `words`, those after `card show`'s own, name: one word, by its id or its key.
pub(crate) fn card(words: &[OsString]) -> Option<&str> {
    match read(&CARD_SHOW.form, words)?.places.as_slice() {
        [card] => Some(card),
        _ => None,
    }
}

/// Answers `card show` with `words` after its own: the card as the server answers it, whole, or the refusal whole.
pub(crate) fn answer(program: &Program<'_>, words: &[OsString]) -> Envelope<Read<CardView>> {
    let command = format!("firstorder {}", CARD_SHOW.words);
    let Some(card) = card(words) else {
        return unread(
            &command,
            "`card show` takes one card, by its id or its key, and this line gives it none, or more than one.",
            "Give `card show` the card's id or its key.",
        );
    };
    let args = Map::from_iter([("card".to_owned(), Value::from(card))]);
    let next = vec![moving(card), linking(card)];
    let shown = Client::new(program.transport).card(card);
    answered(&command, shown, args, next, show(card))
}
