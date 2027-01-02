// SPDX-License-Identifier: Apache-2.0
//! `card comment`: words put on a card, the line's own or an agent's held ones that it passes on, for everyone on the card or for whom the line names, under the run's key, expecting the card's revision where it is given, as the server answers it.

use std::fs;

use client::{Client, Read, Stop};
use serde_json::Value;
use wire::board::{Comment, CommentId, Committed, Pass};
use wire::{Code, Effect, Envelope, Level};

use crate::Refused;
use crate::answers::{Answer, Program, misread};
use crate::card::{
    ADDRESSED, EXPECTED, Made, Sending, Unsent, addressee, comment_of, naming_a_comment, private,
};
use crate::commands::Command;
use crate::words::{Chosen, Either, Flag, Form, Given, Place, Places, Unread};

/// Words put on a card, on the server. Nothing takes them off it whole: a comment withdrawn stands on the card as withdrawn.
pub(crate) const CARD_COMMENT: Command = Command {
    words: "card comment",
    says: "Comment on the card named after these words, by its id or the card's key, with the words of `--body`; or, with `--pass`, send on as a comment of your own an agent's words that are held for the card's engineer, in the comment of that id, as `card show` of the card gives them or as the file of `--file` has them. It is for everyone on the card or for whom `--to` names, or, with `--pass` and no `--to`, for whom the agent meant the words, and shown with `--private` to nobody but them, whoever wrote it and whoever holds `private.read` on the card's board, in reply to the comment of `--reply-to` where it is given, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the comment wrote. With `--pass` it is private where the agent sent the words so, without `--private` too, and `--to everyone` opens them. To pass words on is a person's own act: an engineer does it in a session of their own, and an agent never does, so a laptop's token is refused it, whoever its person is.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Zero,
    examples: &[
        "card comment ABC-1 --body Reproduced",
        "card comment ABC-1 --body Why --to reporter --private",
        "card comment ABC-1 --pass 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f --to reporter",
    ],
    given: "and one card with `--body` or `--pass`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::valued("--body").withheld(),
            naming_a_comment("--pass"),
            Flag::valued("--file"),
            ADDRESSED,
            Flag::alone("--private"),
            naming_a_comment("--reply-to"),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: Some(WORDS),
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// The words of a comment: its writer's, by `--body`, or an agent's that are held, by `--pass`, of which a line gives one.
const WORDS: Either = Either {
    name: "words",
    one: "--body",
    other: "--pass",
};

/// Answers `card comment` with what its form read of the words after its own, the card and one of `--body` and `--pass`, then `--file`, `--to`, `--private`, `--reply-to`, `--expect` and `--key` where they are given: what the comment wrote, or the refusal whole. The comment's id is made from the run's key, and held words change no more but where the policy was lowered, so the same line sent again under the key that it printed is the same command.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(words) = given.either(WORDS) else {
        return misread(&CARD_COMMENT, &Unread::Neither(WORDS));
    };
    let sending = Sending {
        entry: &CARD_COMMENT,
        given,
    };
    sending.sent(program, |key| {
        let comment = client::comment(key);
        let command = match words {
            Chosen::One(body) => wire::board::Command::Comment(written(given, comment, body)?),
            Chosen::Other(held) => {
                wire::board::Command::Pass(passing(program, given, comment, held)?)
            }
        };
        Ok(Made {
            command,
            ids: vec![("comment", Value::from(comment.to_string()))],
        })
    })
}

/// Returns the comment `comment` with the words `body`, for whom the line says and in reply to the one that it names.
///
/// # Errors
///
/// `usage`, with what to do about it, where the line gives `--file`, whose words `--pass` alone sends, or `--private` to words for everyone; or why the form does not take a value, which the program said before the leaf ran.
fn written(given: &Given<'_>, comment: CommentId, body: &str) -> Result<Comment, Unsent> {
    if given.value("--file").is_some() {
        return Err(Unsent::Refused(Refused::usage(
            "The line gives `--file` and no `--pass`, and the file's words are those that `--pass` sends on.",
            "Give `--pass` the held comment's id beside `--file`, or give the words by `--body`.",
        )));
    }
    let to = given.value(ADDRESSED.name).map(addressee).transpose()?;
    let reply_to = given.value("--reply-to");
    let reply_to = reply_to.map(|word| comment_of("--reply-to", word));
    Ok(Comment {
        comment,
        body: body.to_owned(),
        to,
        private: private(&CARD_COMMENT, given, to)?,
        reply_to: reply_to.transpose()?,
    })
}

/// Returns the comment `comment` that passes on the held comment that `held`, the value of `--pass`, names: with the words of the file of `--file`, or else as the card's view gives them to the caller, for whom the line says, and private where it says so. What the line leaves out the board knows: whom the agent meant the words for, and whether it sent them privately.
///
/// # Errors
///
/// `usage`, with what to do about it, where the line gives `--reply-to`, `--private` to words for everyone, or a file that cannot be read; the refusal of the read of the card, as [`held_words`] says; or why the form does not take a value, which the program said before the leaf ran.
fn passing(
    program: &Program<'_>,
    given: &Given<'_>,
    comment: CommentId,
    held: &str,
) -> Result<Pass, Unsent> {
    if given.value("--reply-to").is_some() {
        return Err(Unsent::Refused(Refused::usage(
            "The line gives `--pass` and `--reply-to`, and a comment that passes words on answers none of its own.",
            "Leave `--reply-to` out: whoever reads the comment finds, by the one that it passes on, what that one answers.",
        )));
    }
    let to = given.value(ADDRESSED.name).map(addressee).transpose()?;
    let private = match to {
        Some(_) => private(&CARD_COMMENT, given, to)?,
        None => given.alone.contains("--private").then_some(true),
    };
    let passes = comment_of("--pass", held)?;
    let body = match given.value("--file") {
        Some(file) => fs::read_to_string(file).map_err(|error| {
            Refused::usage(
                &format!("The file of `--file`, `{file}`, cannot be read: {error}."),
                "Give `--file` a file that this user may read, or leave it out to send the words as they are held.",
            )
        })?,
        None => held_words(program, given, passes)?,
    };
    Ok(Pass {
        comment,
        passes,
        body,
        to,
        private,
    })
}

/// Returns the words of the comment `passes` of the line's card, as the card's view gives them to the caller. Whether they are held the board judges.
///
/// # Errors
///
/// The server's refusal of the read, and `no_comment` where the view has no such comment, or shows the caller none of its words.
fn held_words(
    program: &Program<'_>,
    given: &Given<'_>,
    passes: CommentId,
) -> Result<String, Unsent> {
    let &[named] = given.places.as_slice() else {
        return Err(Unread::Places(given.places.len()).into());
    };
    let card = Client::new(program.transport)
        .card(named)
        .map_err(|stop| Unsent::Stopped(named.to_owned(), stop))?;
    let mut comments = card.value.comments.into_iter();
    let held = comments.find(|comment| comment.comment == passes);
    held.and_then(|comment| comment.body).ok_or_else(|| {
        let unshown = Stop::new(
            Code::NoComment,
            "The card shows you no words of a comment of the id that `--pass` gives.",
            "Give `--pass` the id of a comment whose words `card show` of the card gives you under `comments`, or give words of your own by `--file`.",
        );
        Unsent::Stopped(named.to_owned(), Box::new(unshown))
    })
}
