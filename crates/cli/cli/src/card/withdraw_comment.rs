// SPDX-License-Identifier: Apache-2.0
//! `card withdraw-comment`: a comment on a card taken back by its author, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use wire::board::{Committed, WithdrawComment};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, Sending, comment_of, naming_a_comment};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Need, Place, Places, Unread};

/// A comment on a card taken back, on the server. It writes and destroys nothing: the log keeps the comment, and the card shows it still, its words with it, as withdrawn. No command makes a withdrawn comment stand again.
pub(crate) const CARD_WITHDRAW_COMMENT: Command = Command {
    words: "card withdraw-comment",
    says: "Withdraw a comment of your own from the card named after these words, by its id or the card's key: take back the comment of `--comment`, by its id, which its author alone may, and which stays on the card as withdrawn, its words with it, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the withdrawal wrote.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &["card withdraw-comment ABC-1 --comment 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f"],
    given: "and one card with `--comment`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag {
                need: Need::Required,
                ..naming_a_comment("--comment")
            },
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card withdraw-comment` with what its form read of the words after its own, the card and `--comment`, then `--expect` and `--key` where they are given: what the withdrawal wrote, or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(comment) = given.value("--comment") else {
        return misread(&CARD_WITHDRAW_COMMENT, &Unread::Missing("--comment"));
    };
    let sending = Sending {
        entry: &CARD_WITHDRAW_COMMENT,
        given,
    };
    sending.sent(program, |_| {
        Ok(Made {
            command: wire::board::Command::WithdrawComment(WithdrawComment {
                comment: comment_of("--comment", comment)?,
            }),
            ids: Vec::new(),
        })
    })
}
