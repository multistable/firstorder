// SPDX-License-Identifier: Apache-2.0
//! `card comment`: words put on a card, for everyone on it or for whom the line names, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use serde_json::Value;
use wire::board::{Addressee, Comment, Committed};
use wire::{Effect, Envelope, Level};

use crate::Refused;
use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, Sending, comment_of, named, names, naming_a_comment};
use crate::commands::Command;
use crate::words::{Choice, Flag, Form, Given, Need, Place, Places, Takes, Unread};

/// Words put on a card, on the server. Nothing takes them off it whole: a comment withdrawn stands on the card as withdrawn.
pub(crate) const CARD_COMMENT: Command = Command {
    words: "card comment",
    says: "Comment on the card named after these words, by its id or the card's key, with the words of `--body`, for everyone on it or for whom `--to` names, and for them alone with `--private`, in reply to the comment of `--reply-to` where it is given, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the comment wrote.",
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
            Flag::required("--body").withheld(),
            Flag::one_of("--to", TO),
            Flag {
                name: "--private",
                takes: Takes::Nothing,
                need: Need::Optional,
            },
            naming_a_comment("--reply-to"),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Whom a comment may be for.
const TO: Choice = Choice { valid: addressees };

/// Each addressee of the published language: those who are someone in particular, and then everyone on the card, whom a line that leaves `--to` out is for too. The language gives no list of them, so a test holds this one to the addressees that its contract publishes.
const ADDRESSEES: [Addressee; 4] = [
    Addressee::Reporter,
    Addressee::Engineer,
    Addressee::DuplicateReporters,
    Addressee::Everyone,
];

/// Returns the name of each of [`ADDRESSEES`], in their order.
fn addressees() -> Vec<String> {
    names(&ADDRESSEES)
}

/// Answers `card comment` with what its form read of the words after its own, the card and `--body`, then `--to`, `--private`, `--reply-to`, `--expect` and `--key` where they are given: what the comment wrote, or the refusal whole. The comment's id is made from the run's key, so the same line sent again under the key that it printed is the same command.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(body) = given.value("--body") else {
        return misread(&CARD_COMMENT, &Unread::Missing("--body"));
    };
    let to = given.value("--to").map(|word| named(&ADDRESSEES, word));
    if to == Some(None) {
        let unread = Unread::NotOneOf {
            what: "--to",
            valid: addressees(),
        };
        return misread(&CARD_COMMENT, &unread);
    }
    let to = to.flatten();
    let sending = Sending {
        entry: &CARD_COMMENT,
        given,
    };
    sending.sent(program, |key| {
        let private = private(given, to)?;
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

/// Returns whether the comment for `to` is private, as `given` says it: absent where the line leaves `--private` out.
///
/// # Errors
///
/// `usage`, with what to do about it, where the line gives `--private` and the comment is for everyone on the card: the board keeps such words as private and shows them to every reader, whom they are for, so that a caller who meant to hide them would show them.
fn private(given: &Given<'_>, to: Option<Addressee>) -> Result<Option<bool>, Box<Refused>> {
    if !given.alone.contains("--private") {
        return Ok(None);
    }
    match to {
        Some(Addressee::Reporter | Addressee::Engineer | Addressee::DuplicateReporters) => {
            Ok(Some(true))
        }
        Some(Addressee::Everyone) | None => Err(Refused::usage(
            "The line gives `--private` to words that are for everyone on the card.",
            "Give `card comment` `--to` with whom alone the words are for, `reporter`, `engineer` or `duplicate_reporters`, beside `--private`; or leave `--private` out.",
        )),
    }
}
