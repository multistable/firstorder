// SPDX-License-Identifier: Apache-2.0
//! `card withdraw-ask`: an ask on a card taken back before it is answered, by its id, saying why, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use wire::board::{Committed, WithdrawAsk};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, NAMING_AN_ASK, Sending, ask_of};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places, Unread};

/// An ask on a card taken back, on the server. It writes and destroys nothing: the card shows the ask still, as withdrawn. No command opens a withdrawn ask again, and one put again has an id of its own.
pub(crate) const CARD_WITHDRAW_ASK: Command = Command {
    words: "card withdraw-ask",
    says: "Withdraw an ask from the card named after these words, by its id or the card's key: take back the ask of `--ask`, by its id, while no one has answered it, saying why by `--reason`, which leaves the ask on the card as withdrawn, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the withdrawal wrote.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &[
        "card withdraw-ask ABC-1 --ask 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f --reason 'The schema answers it.'",
    ],
    given: "and one card with `--ask` and `--reason`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            NAMING_AN_ASK,
            Flag::valued("--reason").withheld().required(),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card withdraw-ask` with what its form read of the words after its own, the card, `--ask` and `--reason`, then `--expect` and `--key` where they are given: what the withdrawal wrote, or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(ask) = given.value(NAMING_AN_ASK.name) else {
        return misread(&CARD_WITHDRAW_ASK, &Unread::Missing(NAMING_AN_ASK.name));
    };
    let Some(reason) = given.value("--reason") else {
        return misread(&CARD_WITHDRAW_ASK, &Unread::Missing("--reason"));
    };
    let sending = Sending {
        entry: &CARD_WITHDRAW_ASK,
        given,
    };
    sending.sent(program, |_| {
        Ok(Made {
            command: wire::board::Command::WithdrawAsk(WithdrawAsk {
                ask: ask_of(ask)?,
                reason: reason.to_owned(),
            }),
            ids: Vec::new(),
        })
    })
}
