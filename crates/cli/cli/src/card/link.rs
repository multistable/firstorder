// SPDX-License-Identifier: Apache-2.0
//! `card link`: a card tied to another card or to a thing outside the board, under the run's key, expecting the card's revision where it is given, as the server answers it.

use std::ffi::OsString;

use client::{Client, Read, Stop};
use serde_json::{Map, Value};
use wire::board::{CardId, Command, Committed, Link, LinkKind, Target};
use wire::{Envelope, NextAction, Refusal};

use crate::answers::Program;
use crate::card::{answered, expect, key, show, unread};
use crate::commands::CARD_LINK;
use crate::shell::quoted;
use crate::words::read;

/// What a link points at, as the words give it.
enum Pointed<'a> {
    /// Another card, by its id: the value of `--card`.
    Card(&'a str),
    /// A thing outside the board, by its address: the value of `--address`.
    Address(&'a str),
}

/// The words of `card link` after its own.
pub(crate) struct Words<'a> {
    /// The card, by its id or its key.
    card: &'a str,
    /// The value of `--kind`.
    kind: &'a str,
    /// What the link points at.
    target: Pointed<'a>,
    /// The value of `--expect`, where it is given.
    expect: Option<&'a str>,
    /// The value of `--key`, where it is given.
    key: Option<&'a str>,
}

/// Returns the words of `card link` that `words`, those after its own, give: the card, then `--kind` and either `--card` or `--address`, and `--expect` and `--key` where they are given, each once with its value; none where they give anything else.
pub(crate) fn words(words: &[OsString]) -> Option<Words<'_>> {
    let given = read(&CARD_LINK.form, words)?;
    let [card] = given.places.as_slice() else {
        return None;
    };
    let target = match (given.named.get("--card"), given.named.get("--address")) {
        (Some(card), None) => Pointed::Card(card),
        (None, Some(address)) => Pointed::Address(address),
        (Some(_), Some(_)) | (None, None) => return None,
    };
    Some(Words {
        card,
        kind: given.named.get("--kind").copied()?,
        target,
        expect: given.named.get("--expect").copied(),
        key: given.named.get("--key").copied(),
    })
}

/// Answers `card link` with `words` after its own: what the link wrote, or the refusal whole. The link's id is made from the run's key, so the same line sent again under the key that it printed is the same command.
pub(crate) fn answer(program: &Program<'_>, words: &[OsString]) -> Envelope<Read<Committed>> {
    let command = format!("firstorder {}", CARD_LINK.words);
    let Some(given) = self::words(words) else {
        return unread(
            &command,
            "`card link` takes a card, then `--kind` and its kind, either `--card` and a card's id or `--address` and an address, and `--expect` and `--key` each at most once with its value, and this line gives it something else.",
            "Give `card link` the card's id or its key, `--kind <kind>`, `--card <card>` or `--address <address>`, and `--expect <revision>` or `--key <key>` where they are wanted.",
        );
    };
    let mut args = Map::from_iter([
        ("card".to_owned(), Value::from(given.card)),
        ("kind".to_owned(), Value::from(given.kind)),
    ]);
    let made = key(given.key, program.keys)
        .and_then(|key| Ok((key, link(&given)?, expect(given.expect)?)));
    let (key, (kind, target), expect) = match made {
        Ok(made) => made,
        Err(stop) => return answered(&command, Err(stop), args, Vec::new(), again(&given, None)),
    };
    let id = client::link(&key);
    args.insert("link".to_owned(), Value::from(id.to_string()));
    if let Some(expect) = expect {
        args.insert("expect".to_owned(), Value::from(expect.get()));
    }
    args.insert("key".to_owned(), Value::from(key.as_str()));
    let linked = Command::Link(Link {
        link: id,
        kind,
        target,
    });
    let sent = Client::new(program.transport).send(given.card, &linked, &key, expect);
    let again = again(&given, Some(key.as_str()));
    answered(&command, sent, args, vec![show(given.card)], again)
}

/// Returns the kind and the target that `given` names.
///
/// # Errors
///
/// The refusal of a kind that is none, or of a card's id that is none, with what to do about it.
fn link(given: &Words<'_>) -> Result<(LinkKind, Target), Box<Stop>> {
    let kind = LinkKind::try_from(given.kind.to_owned()).map_err(stop(
        "Give `--kind` a kind of link, as `pull` or `duplicate`.",
    ))?;
    let target = match given.target {
        Pointed::Card(card) => Target::Card(card.parse::<CardId>().map_err(stop(
            "Give `--card` the id of the card to link to, as its card view gives it under `id`.",
        ))?),
        Pointed::Address(address) => Target::Address(address.to_owned()),
    };
    Ok((kind, target))
}

/// Returns `card link` as `given` ran it, under `key`, to be run again.
fn again(given: &Words<'_>, key: Option<&str>) -> NextAction {
    let target = match given.target {
        Pointed::Card(card) => format!("--card {}", quoted(card)),
        Pointed::Address(address) => format!("--address {}", quoted(address)),
    };
    let mut line = format!(
        "firstorder {} {} --kind {} {target}",
        CARD_LINK.words,
        quoted(given.card),
        quoted(given.kind)
    );
    if let Some(expect) = given.expect {
        line = format!("{line} --expect {}", quoted(expect));
    }
    if let Some(key) = key.or(given.key) {
        line = format!("{line} --key {}", quoted(key));
    }
    NextAction::literal(&line, CARD_LINK.says)
}

/// Returns what turns a refusal of the command line's own into its stop, with `fix`.
fn stop(fix: &'static str) -> impl Fn(Refusal) -> Box<Stop> {
    move |refusal| {
        Box::new(Stop {
            refusal: Box::new(refusal),
            fix: Some(fix.to_owned()),
        })
    }
}
