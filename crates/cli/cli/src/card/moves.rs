// SPDX-License-Identifier: Apache-2.0
//! `card move`: a card moved to a role, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use wire::board::{Committed, Move, Role};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, Sending, comment_of, naming_a_comment, roles};
use crate::commands::Command;
use crate::words::{Choice, Flag, Form, Given, Place, Places, Unread};

/// A card moved to a role, on the server.
pub(crate) const CARD_MOVE: Command = Command {
    words: "card move",
    says: "Move the card named after these words, by its id or the card's key, to the role named after it, citing the comment of `--cites` where it is given, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the move wrote.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Zero,
    examples: &[
        "card move ABC-1 working",
        "card move --key k1 ABC-1 done --cites 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f",
    ],
    given: "and one card and a role",
    form: Form {
        places: Places::These(&[Place::any("card"), MOVED_TO]),
        flags: &[naming_a_comment("--cites"), EXPECTED, Flag::valued("--key")],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// The roles that a card may be moved to: each role of the published language, so that the choice and the move that reads its value cannot disagree.
const ROLE: Choice = Choice { valid: roles };

/// The role that `card move` moves a card to, its second word by place, held to the roles, and printed as `to`, as the board's command names it: the one statement of it, which its form and its leaf read.
const MOVED_TO: Place = Place {
    name: "to",
    ..Place::one_of("role", ROLE)
};

/// Answers `card move` with what its form read of the words after its own, the card and a role of the published language, then `--cites`, `--expect` and `--key` where they are given: what the move wrote, or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let &[_, to] = given.places.as_slice() else {
        return misread(&CARD_MOVE, &Unread::Places(given.places.len()));
    };
    let Ok(to) = to.parse::<Role>() else {
        let unread = Unread::NotOneOf {
            what: MOVED_TO.what,
            valid: roles(),
        };
        return misread(&CARD_MOVE, &unread);
    };
    let sending = Sending {
        entry: &CARD_MOVE,
        given,
    };
    sending.sent(program, |_| {
        let cites = given.value("--cites");
        let cites = cites.map(|word| comment_of("--cites", word)).transpose()?;
        Ok(Made {
            command: wire::board::Command::Move(Move { to, cites }),
            ids: Vec::new(),
        })
    })
}
