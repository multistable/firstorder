// SPDX-License-Identifier: Apache-2.0
//! `card edit-comment`: a comment on a card written again by its author, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use wire::board::{Committed, EditComment};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, Sending, comment_of, naming_a_comment};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Need, Place, Places, Unread};

/// A comment on a card written again, on the server. Its first words written back do not put it back whole: each writing raises the comment's revision.
pub(crate) const CARD_EDIT_COMMENT: Command = Command {
    words: "card edit-comment",
    says: "Edit a comment of your own on the card named after these words, by its id or the card's key: write the comment of `--comment`, by its id, again with the words of `--body`, which its author alone may, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the edit wrote.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &[
        "card edit-comment ABC-1 --comment 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f --body Reproduced",
    ],
    given: "and one card with `--comment` and `--body`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag {
                need: Need::Required,
                ..naming_a_comment("--comment")
            },
            Flag::required("--body").withheld(),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card edit-comment` with what its form read of the words after its own, the card, `--comment` and `--body`, then `--expect` and `--key` where they are given: what the edit wrote, or the refusal whole.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(comment) = given.value("--comment") else {
        return misread(&CARD_EDIT_COMMENT, &Unread::Missing("--comment"));
    };
    let Some(body) = given.value("--body") else {
        return misread(&CARD_EDIT_COMMENT, &Unread::Missing("--body"));
    };
    let sending = Sending {
        entry: &CARD_EDIT_COMMENT,
        given,
    };
    sending.sent(program, |_| {
        Ok(Made {
            command: wire::board::Command::EditComment(EditComment {
                comment: comment_of("--comment", comment)?,
                body: body.to_owned(),
            }),
            ids: Vec::new(),
        })
    })
}
