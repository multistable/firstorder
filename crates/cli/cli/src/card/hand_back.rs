// SPDX-License-Identifier: Apache-2.0
//! `card hand-back`: a card that a person holds given back to the program, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use wire::board::{Committed, HandBack};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, Sending};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places, Unread};

/// A card given back to the program, on the server. A take does not put it back whole: it gives the card to its caller, and the card may have been another person's.
pub(crate) const CARD_HAND_BACK: Command = Command {
    words: "card hand-back",
    says: "Hand the card named after these words, by its id or the card's key, back to the program, whichever person holds it, so that its agents may act on it again, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the hand back wrote.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Zero,
    examples: &["card hand-back ABC-1", "card hand-back ABC-1 --expect 3"],
    given: "and one card",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[EXPECTED, Flag::valued("--key")],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card hand-back` with what its form read of the words after its own, the card, and `--expect` and `--key` where they are given: what the hand back wrote, or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let &[card] = given.places.as_slice() else {
        return misread(&CARD_HAND_BACK, &Unread::Places(given.places.len()));
    };
    let sending = Sending {
        entry: &CARD_HAND_BACK,
        given,
        card,
    };
    sending.sent(program, |_| {
        Ok(Made {
            command: wire::board::Command::HandBack(HandBack {}),
            ids: Vec::new(),
        })
    })
}
