// SPDX-License-Identifier: Apache-2.0
//! `card comment`: words put on a card, for everyone on it or for whom the line names, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use serde_json::Value;
use wire::board::{Comment, Committed};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{
    ADDRESSED, EXPECTED, Made, Sending, addressee, comment_of, naming_a_comment, private,
};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places, Unread};

/// Words put on a card, on the server. Nothing takes them off it whole: a comment withdrawn stands on the card as withdrawn.
pub(crate) const CARD_COMMENT: Command = Command {
    words: "card comment",
    says: "Comment on the card named after these words, by its id or the card's key, with the words of `--body`, for everyone on it or for whom `--to` names, and shown with `--private` to nobody but them, whoever wrote it and whoever holds `private.read` on the card's board, in reply to the comment of `--reply-to` where it is given, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the comment wrote.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Zero,
    examples: &[
        "card comment ABC-1 --body Reproduced",
        "card comment ABC-1 --body Why --to reporter --private",
        "card comment ABC-1 --body Both --reply-to 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f",
    ],
    given: "and one card with `--body`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::valued("--body").withheld().required(),
            ADDRESSED,
            Flag::alone("--private"),
            naming_a_comment("--reply-to"),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card comment` with what its form read of the words after its own, the card and `--body`, then `--to`, `--private`, `--reply-to`, `--expect` and `--key` where they are given: what the comment wrote, or the refusal whole. The comment's id is made from the run's key, so the same line sent again under the key that it printed is the same command.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(body) = given.value("--body") else {
        return misread(&CARD_COMMENT, &Unread::Missing("--body"));
    };
    let sending = Sending {
        entry: &CARD_COMMENT,
        given,
    };
    sending.sent(program, |key| {
        let to = given.value(ADDRESSED.name).map(addressee).transpose()?;
        let private = private(&CARD_COMMENT, given, to)?;
        let reply_to = given.value("--reply-to");
        let reply_to = reply_to.map(|word| comment_of("--reply-to", word));
        let comment = client::comment(key);
        Ok(Made {
            command: wire::board::Command::Comment(Comment {
                comment,
                body: body.to_owned(),
                to,
                private,
                reply_to: reply_to.transpose()?,
            }),
            ids: vec![("comment", Value::from(comment.to_string()))],
        })
    })
}
