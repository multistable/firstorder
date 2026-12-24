// SPDX-License-Identifier: Apache-2.0
//! `card move`: a card moved to a role, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::{Client, Read};
use serde_json::{Map, Value};
use wire::board::{Command, CommentId, Committed, Move, Role};
use wire::{Envelope, NextAction};

use crate::answers::{Program, misread};
use crate::card::{answered, expect, key, refusing, roles, show, unmade};
use crate::commands::CARD_MOVE;
use crate::shell::quoted;
use crate::words::{Given, Unread};

/// The words of `card move` after its own, as its form read them.
struct Words<'a> {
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

/// Answers `card move` with what its form read of the words after its own, the card and a role of the published language, then `--cites`, `--expect` and `--key` where they are given: what the move wrote, or the refusal whole.
pub(crate) fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let command = CARD_MOVE.line();
    let &[card, to] = given.places.as_slice() else {
        return misread(&CARD_MOVE, &Unread::Places(given.places.len()));
    };
    let Ok(to) = to.parse::<Role>() else {
        let unread = Unread::NotOneOf {
            what: "role",
            valid: roles(),
        };
        return misread(&CARD_MOVE, &unread);
    };
    let given = Words {
        card,
        to,
        cites: given.value("--cites"),
        expect: given.value("--expect"),
        key: given.value("--key"),
    };
    let made = key(given.key, program.keys).and_then(|key| {
        let cites = given.cites.map(str::parse::<CommentId>).transpose();
        let cites = cites.map_err(refusing(
            "Give `--cites` the id of a comment on the card, as its card view lists it under `comments`.",
        ))?;
        Ok((key, cites, expect(given.expect)?))
    });
    let mut args = Map::from_iter([
        ("card".to_owned(), Value::from(given.card)),
        ("to".to_owned(), Value::from(given.to.name())),
    ]);
    let (key, cites, expect) = match made {
        Ok(made) => made,
        Err(refused) => return unmade(&command, refused, args),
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
    let again = again(&given, key.as_str());
    answered(&command, sent, args, vec![show(given.card)], again)
}

/// Returns `card move` as `given` ran it, under `key`, to be run again.
fn again(given: &Words<'_>, key: &str) -> NextAction {
    let to = given.to.name();
    let mut line = format!("{} {} {to}", CARD_MOVE.line(), quoted(given.card));
    if let Some(cites) = given.cites {
        line = format!("{line} --cites {}", quoted(cites));
    }
    if let Some(expect) = given.expect {
        line = format!("{line} --expect {}", quoted(expect));
    }
    line = format!("{line} --key {}", quoted(key));
    NextAction::literal(&line, CARD_MOVE.says)
}
