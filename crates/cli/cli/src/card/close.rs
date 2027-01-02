// SPDX-License-Identifier: Apache-2.0
//! `card close`: a card ended, saying how, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use wire::board::{Close, Closing, Committed};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, Sending, named, names};
use crate::commands::Command;
use crate::words::{Choice, Flag, Form, Given, Place, Places, Unread};

/// A card ended, on the server. A reopen takes it to working or intake, whichever role it left; a move back to its role puts it back, but may give an engineer to a card that had none, and no command takes them away.
pub(crate) const CARD_CLOSE: Command = Command {
    words: "card close",
    says: "Close the card named after these words, by its id or the card's key, saying by `--how` whether its work merged, was done to data, was answered, is another card's that it links to as its duplicate, or is not planned, with the closer's words of `--words` where they are given, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the close wrote.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Zero,
    examples: &[
        "card close ABC-1 --how merged",
        "card close ABC-1 --how not_planned --words Superseded",
    ],
    given: "and one card with `--how`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::one_of("--how", HOW).required(),
            Flag::valued("--words").withheld(),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// How a card may be closed.
const HOW: Choice = Choice { valid: closings };

/// Returns each way to close a card, by its name.
fn closings() -> Vec<String> {
    names(&CLOSINGS)
}

/// Returns each way to close a card that needs no link of it, by its name: each but as a duplicate, which needs the card's link to the one that stays.
pub(crate) fn closings_with_no_link() -> Vec<String> {
    let mut ways = CLOSINGS.to_vec();
    ways.retain(|how| *how != Closing::Duplicate);
    names(&ways)
}

/// Each way to close a card of the published language, in its order. The language gives no list of them, so a test holds this one to the ways that its contract publishes.
const CLOSINGS: [Closing; 5] = [
    Closing::Merged,
    Closing::Data,
    Closing::Answer,
    Closing::Duplicate,
    Closing::NotPlanned,
];

/// Answers `card close` with what its form read of the words after its own, the card and `--how`, then `--words`, `--expect` and `--key` where they are given: what the close wrote, or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(how) = given.value("--how") else {
        return misread(&CARD_CLOSE, &Unread::Missing("--how"));
    };
    let Some(how) = named(&CLOSINGS, how) else {
        return misread(&CARD_CLOSE, &HOW.unread("--how"));
    };
    let sending = Sending {
        entry: &CARD_CLOSE,
        given,
    };
    sending.sent(program, |_| {
        Ok(Made {
            command: wire::board::Command::Close(Close {
                how,
                words: given.value("--words").map(ToOwned::to_owned),
            }),
            ids: Vec::new(),
        })
    })
}
