// SPDX-License-Identifier: Apache-2.0
//! `card link`: a card tied to another card or to a thing outside the board, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::{Client, Read};
use serde_json::{Map, Value};
use wire::board::{CardId, Command, Committed, Link, LinkKind, Target};
use wire::{Envelope, NextAction};

use crate::Refused;
use crate::answers::{Program, misread};
use crate::card::{answered, expect, key, refusing, show, unmade};
use crate::commands::{CARD_LINK, LINK_TARGET};
use crate::shell::quoted;
use crate::words::{Chosen, Given, Unread};

/// What a link points at, as the words give it.
enum Pointed<'a> {
    /// Another card, by its id: the value of `--card`.
    Card(&'a str),
    /// A thing outside the board, by its address: the value of `--address`.
    Address(&'a str),
}

/// The words of `card link` after its own, as its form read them.
struct Words<'a> {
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

/// Answers `card link` with what its form read of the words after its own: the card, `--kind`, one of `--card` and `--address`, and `--expect` and `--key` where they are given. It answers what the link wrote, or the refusal whole. The link's id is made from the run's key, so the same line sent again under the key that it printed is the same command.
pub(crate) fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let command = CARD_LINK.line();
    let &[card] = given.places.as_slice() else {
        return misread(&CARD_LINK, &Unread::Places(given.places.len()));
    };
    let Some(kind) = given.value("--kind") else {
        return misread(&CARD_LINK, &Unread::Missing("--kind"));
    };
    let target = match given.either(LINK_TARGET) {
        Some(Chosen::One(card)) => Pointed::Card(card),
        Some(Chosen::Other(address)) => Pointed::Address(address),
        None => return misread(&CARD_LINK, &Unread::Neither(LINK_TARGET)),
    };
    let given = Words {
        card,
        kind,
        target,
        expect: given.value("--expect"),
        key: given.value("--key"),
    };
    let mut args = Map::from_iter([
        ("card".to_owned(), Value::from(given.card)),
        ("kind".to_owned(), Value::from(given.kind)),
    ]);
    let made = key(given.key, program.keys)
        .and_then(|key| Ok((key, link(&given)?, expect(given.expect)?)));
    let (key, (kind, target), expect) = match made {
        Ok(made) => made,
        Err(refused) => return unmade(&command, refused, args),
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
    let again = again(&given, key.as_str());
    answered(&command, sent, args, vec![show(given.card)], again)
}

/// Returns the kind and the target that `given` names.
///
/// # Errors
///
/// The refusal of a kind that is none, or of a card's id that is none, with what to do about it.
fn link(given: &Words<'_>) -> Result<(LinkKind, Target), Box<Refused>> {
    let kind = LinkKind::try_from(given.kind.to_owned()).map_err(refusing(
        "Give `--kind` a kind of link, as `pull` or `duplicate`.",
    ))?;
    let target = match given.target {
        Pointed::Card(card) => Target::Card(card.parse::<CardId>().map_err(refusing(
            "Give `--card` the id of the card to link to, as its card view gives it under `id`.",
        ))?),
        Pointed::Address(address) => Target::Address(address.to_owned()),
    };
    Ok((kind, target))
}

/// Returns `card link` as `given` ran it, under `key`, to be run again.
fn again(given: &Words<'_>, key: &str) -> NextAction {
    let target = match given.target {
        Pointed::Card(card) => format!("--card {}", quoted(card)),
        Pointed::Address(address) => format!("--address {}", quoted(address)),
    };
    let mut line = format!(
        "{} {} --kind {} {target}",
        CARD_LINK.line(),
        quoted(given.card),
        quoted(given.kind)
    );
    if let Some(expect) = given.expect {
        line = format!("{line} --expect {}", quoted(expect));
    }
    line = format!("{line} --key {}", quoted(key));
    NextAction::literal(&line, CARD_LINK.says)
}
