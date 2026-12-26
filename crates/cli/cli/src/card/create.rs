// SPDX-License-Identifier: Apache-2.0
//! `card create`: a new card, made under the run's key, as the server answers it.

use std::collections::BTreeMap;

use client::{Client, Read};
use serde_json::{Map, Value};
use wire::board::{BoardId, Committed, Create};
use wire::{Envelope, NextAction, Param};

use crate::answers::{Program, misread};
use crate::card::{called, key, moving, refusing, show};
use crate::commands::CARD_CREATE;
use crate::shell::quoted;
use crate::words::{Given, Unread};

/// The words of `card create` after its own, as its form read them.
struct Words<'a> {
    /// The value of `--title`.
    title: &'a str,
    /// The value of `--body`, where it is given.
    body: Option<&'a str>,
    /// The value of `--board`, where it is given.
    board: Option<&'a str>,
    /// The value of `--key`, where it is given.
    key: Option<&'a str>,
}

/// Answers `card create` with what its form read of the words after its own, by one call: what the create wrote, whole, with `card show` of the new card to run first; or the refusal whole. The card's id is made from the run's key, so the same line sent again under the key that it printed is the same command.
pub(crate) fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(title) = given.value("--title") else {
        return misread(&CARD_CREATE, &Unread::Missing("--title"));
    };
    let given = Words {
        title,
        body: given.value("--body"),
        board: given.value("--board"),
        key: given.value("--key"),
    };
    let made = key(given.key, program.keys).and_then(|key| {
        let board = given.board.map(str::parse::<BoardId>).transpose();
        let board = board.map_err(refusing(
            "Give `--board` a board's id, or leave it out where the install has one board.",
        ))?;
        Ok((key, board))
    });
    let (key, board) = match made {
        Ok(made) => made,
        Err(refused) => return refused.envelope(&CARD_CREATE, Map::new(), None),
    };
    let card = client::card(&key);
    let create = Create {
        id: card,
        title: given.title.to_owned(),
        body: given.body.map(ToOwned::to_owned),
        r#type: None,
        priority: None,
        tags: Vec::new(),
        board,
        from: None,
        take: None,
        channel: None,
    };
    let args = Map::from_iter([
        ("card".to_owned(), Value::from(card.to_string())),
        ("key".to_owned(), Value::from(key.as_str())),
    ]);
    let id = card.to_string();
    let created = Client::new(program.transport).create(&create, &key);
    let again = again(&given, key.as_str());
    called(
        &CARD_CREATE,
        created,
        args,
        vec![show(&id), moving(&id)],
        again,
    )
}

/// Returns `card create` as `given` ran it, under `key`, to be run again: its title and its body as placeholders that the caller fills with what it gave, since no line that the program writes holds a card's words.
fn again(given: &Words<'_>, key: &str) -> NextAction {
    let words = |name: &str| Param {
        description: Some(format!("The {name} that was given before.")),
        ..Param::default()
    };
    let mut line = format!("{} --title <title>", CARD_CREATE.line());
    let mut params = BTreeMap::from([("title".to_owned(), words("title"))]);
    if given.body.is_some() {
        line = format!("{line} --body <body>");
        params.insert("body".to_owned(), words("body"));
    }
    if let Some(board) = given.board {
        line = format!("{line} --board {}", quoted(board));
    }
    line = format!("{line} --key {}", quoted(key));
    NextAction {
        params: Some(params),
        ..NextAction::literal(&line, CARD_CREATE.says)
    }
}
