// SPDX-License-Identifier: Apache-2.0
//! `card assign`: the engineer who answers for how a card is done, or the owner who answers for what is wanted, set under the run's key, expecting the card's revision where it is given, as the server answers it. The board has a command for each, and the flag says which is sent.

use client::Read;
use wire::board::{ActorId, Assign, Committed, SetOwner};
use wire::{Effect, Envelope, Level};

use crate::Refused;
use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, Sending, unread};
use crate::commands::Command;
use crate::words::{Chosen, Either, Flag, Form, Given, Place, Places, Unread};

/// A card's engineer or its owner set, on the server. A later one does not put it back whole: a card that had no engineer is given one, and no command takes them away.
pub(crate) const CARD_ASSIGN: Command = Command {
    words: "card assign",
    says: "Assign the card named after these words, by its id or the card's key, to the engineer of `--engineer`, who answers for how it is done, or set its owner to that of `--owner`, who answers for what is wanted, each by their actor's id, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the assignment wrote.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Two,
    examples: &[
        "card assign ABC-1 --engineer 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f",
        "card assign ABC-1 --owner 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f",
    ],
    given: "and one card with `--engineer` or `--owner`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::valued("--engineer").read_by(|word| word.parse::<ActorId>().is_ok()),
            Flag::valued("--owner").read_by(|word| word.parse::<ActorId>().is_ok()),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: Some(ASSIGNED),
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Whom a card is assigned to: its engineer, by `--engineer`, or its owner, by `--owner`, of which a line gives one, since each is a command of its own to the board.
const ASSIGNED: Either = Either {
    name: "actor",
    one: "--engineer",
    other: "--owner",
};

/// Answers `card assign` with what its form read of the words after its own, the card, one of `--engineer` and `--owner`, and `--expect` and `--key` where they are given: what the assignment wrote, or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let &[card] = given.places.as_slice() else {
        return misread(&CARD_ASSIGN, &Unread::Places(given.places.len()));
    };
    let Some(assigned) = given.either(ASSIGNED) else {
        return misread(&CARD_ASSIGN, &Unread::Neither(ASSIGNED));
    };
    let sending = Sending {
        entry: &CARD_ASSIGN,
        given,
        card,
    };
    sending.sent(program, |_| {
        Ok(Made {
            command: assigning(assigned)?,
            ids: Vec::new(),
        })
    })
}

/// Returns the board's command that assigns a card to `assigned`: `assign` for its engineer, and `set-owner` for its owner.
///
/// # Errors
///
/// The refusal of an actor's id that is none, with what to do about it.
fn assigning(assigned: Chosen<'_>) -> Result<wire::board::Command, Box<Refused>> {
    match assigned {
        Chosen::One(engineer) => {
            let engineer = engineer.parse::<ActorId>().map_err(unread(
                "The value of `--engineer` is no actor's id: an id is a UUID.",
                "Give `--engineer` the id of an engineer, as the view of a card that they answer for gives it under `engineer`.",
            ))?;
            Ok(wire::board::Command::Assign(Assign { engineer }))
        }
        Chosen::Other(owner) => {
            let owner = owner.parse::<ActorId>().map_err(unread(
                "The value of `--owner` is no actor's id: an id is a UUID.",
                "Give `--owner` the id of a person, as the view of a card that they own gives it under `owner`.",
            ))?;
            Ok(wire::board::Command::SetOwner(SetOwner { owner }))
        }
    }
}
