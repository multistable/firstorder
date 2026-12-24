// SPDX-License-Identifier: Apache-2.0
//! `card move`: a card moved to a role, under the run's key, expecting the card's revision where it is given, as the server answers it.

use std::ffi::OsString;

use client::{Client, Read, Stop};
use serde_json::{Map, Value};
use wire::board::{Command, CommentId, Committed, Move, Role};
use wire::{Envelope, NextAction, Refusal};

use crate::answers::Program;
use crate::card::{answered, expect, key, role, roles, show, unread};
use crate::commands::CARD_MOVE;
use crate::shell::quoted;
use crate::words::read;

/// The words of `card move` after its own.
pub(crate) struct Words<'a> {
    /// The card, by its id or its key.
    card: &'a str,
    /// The role to move it to.
    to: Role,
    /// The value of `--cites`, where it is given.
    cites: Option<&'a str>,
    /// The value of `--expect`, where it is given.
    expect: Option<&'a str>,
    /// The value of `--key`, where it is given.
    key: Option<&'a str>,
}

/// Returns the words of `card move` that `words`, those after its own, give: the card and a role of the published language, then `--cites`, `--expect` and `--key` where they are given, each once with its value; none where they give anything else.
pub(crate) fn words(words: &[OsString]) -> Option<Words<'_>> {
    let given = read(&CARD_MOVE.form, words)?;
    let [card, to] = given.places.as_slice() else {
        return None;
    };
    Some(Words {
        card,
        to: serde_json::from_value(Value::from(*to)).ok()?,
        cites: given.named.get("--cites").copied(),
        expect: given.named.get("--expect").copied(),
        key: given.named.get("--key").copied(),
    })
}

/// Answers `card move` with `words` after its own: what the move wrote, or the refusal whole.
pub(crate) fn answer(program: &Program<'_>, words: &[OsString]) -> Envelope<Read<Committed>> {
    let command = format!("firstorder {}", CARD_MOVE.words);
    let Some(given) = self::words(words) else {
        return unread(
            &command,
            "`card move` takes a card and a role, then `--cites`, `--expect` and `--key` each at most once with its value, and this line gives it something else, or a role that is none.",
            &format!(
                "Give `card move` the card's id or its key and one of the roles `{}`, and `--cites <comment>`, `--expect <revision>` or `--key <key>` where they are wanted.",
                roles().join("`, `")
            ),
        );
    };
    let made = key(given.key, program.keys).and_then(|key| {
        let cites = given.cites.map(str::parse::<CommentId>).transpose();
        let cites = cites.map_err(|refusal: Refusal| {
            Box::new(Stop {
                refusal: Box::new(refusal),
                fix: Some("Give `--cites` the id of a comment on the card, as its card view lists it under `comments`.".to_owned()),
            })
        })?;
        Ok((key, cites, expect(given.expect)?))
    });
    let mut args = Map::from_iter([
        ("card".to_owned(), Value::from(given.card)),
        ("to".to_owned(), Value::from(role(given.to))),
    ]);
    let (key, cites, expect) = match made {
        Ok(made) => made,
        Err(stop) => return answered(&command, Err(stop), args, Vec::new(), again(&given, None)),
    };
    if let Some(expect) = expect {
        args.insert("expect".to_owned(), Value::from(expect.get()));
    }
    args.insert("key".to_owned(), Value::from(key.as_str()));
    let moved = Command::Move(Move {
        to: given.to,
        cites,
    });
    let sent = Client::new(program.transport).send(given.card, &moved, &key, expect);
    let again = again(&given, Some(key.as_str()));
    answered(&command, sent, args, vec![show(given.card)], again)
}

/// Returns `card move` as `given` ran it, under `key`, to be run again.
fn again(given: &Words<'_>, key: Option<&str>) -> NextAction {
    let to = role(given.to);
    let mut line = format!("firstorder {} {} {to}", CARD_MOVE.words, quoted(given.card));
    if let Some(cites) = given.cites {
        line = format!("{line} --cites {}", quoted(cites));
    }
    if let Some(expect) = given.expect {
        line = format!("{line} --expect {}", quoted(expect));
    }
    if let Some(key) = key.or(given.key) {
        line = format!("{line} --key {}", quoted(key));
    }
    NextAction::literal(&line, CARD_MOVE.says)
}
