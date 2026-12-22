// SPDX-License-Identifier: Apache-2.0
//! `card create`: a new card, made under the run's key, and then read, as the server answers it.

use std::collections::BTreeMap;
use std::ffi::OsString;

use client::{Client, Read, Stop};
use serde_json::{Map, Value};
use wire::board::{BoardId, CardView, Create};
use wire::{Envelope, NextAction, Param, Refusal};

use crate::answers::Program;
use crate::card::{answered, key, moving, show, unread};
use crate::commands::CARD_CREATE;
use crate::shell::quoted;
use crate::words::read;

/// The words of `card create` after its own.
pub(crate) struct Words<'a> {
    /// The value of `--title`.
    title: &'a str,
    /// The value of `--body`, where it is given.
    body: Option<&'a str>,
    /// The value of `--board`, where it is given.
    board: Option<&'a str>,
    /// The value of `--key`, where it is given.
    key: Option<&'a str>,
}

/// Returns the words of `card create` that `words`, those after its own, give: `--title` and its title, and `--body`, `--board` and `--key` where they are given, each once with its value; none where they give anything else.
pub(crate) fn words(words: &[OsString]) -> Option<Words<'_>> {
    let named = read(&CARD_CREATE.form, words)?.named;
    Some(Words {
        title: named.get("--title").copied()?,
        body: named.get("--body").copied(),
        board: named.get("--board").copied(),
        key: named.get("--key").copied(),
    })
}

/// Answers `card create` with `words` after its own: the new card, read once it is made, whole; or the refusal whole. The card's id is made from the run's key, so the same line sent again under the key that it printed is the same command.
pub(crate) fn answer(program: &Program<'_>, words: &[OsString]) -> Envelope<Read<CardView>> {
    let command = format!("firstorder {}", CARD_CREATE.words);
    let Some(given) = self::words(words) else {
        return unread(
            &command,
            "`card create` takes `--title` and its title, and `--body`, `--board` and `--key` each at most once with its value, and this line gives it something else.",
            "Give `card create` `--title <title>`, and `--body <body>`, `--board <board>` or `--key <key>` where they are wanted.",
        );
    };
    let made = key(given.key, program.keys).and_then(|key| {
        let board = given.board.map(str::parse::<BoardId>).transpose();
        let board = board.map_err(|refusal: Refusal| {
            Box::new(Stop {
                refusal: Box::new(refusal),
                fix: Some(
                    "Give `--board` a board's id, or leave it out where the install has one board."
                        .to_owned(),
                ),
            })
        })?;
        Ok((key, board))
    });
    let (key, board) = match made {
        Ok(made) => made,
        Err(stop) => {
            return answered(
                &command,
                Err(stop),
                Map::new(),
                Vec::new(),
                again(&given, None),
            );
        }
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
    };
    let args = Map::from_iter([
        ("card".to_owned(), Value::from(card.to_string())),
        ("key".to_owned(), Value::from(key.as_str())),
    ]);
    let id = card.to_string();
    let client = Client::new(program.transport);
    if let Err(stop) = client.create(&create, &key) {
        let again = again(&given, Some(key.as_str()));
        return answered(&command, Err(stop), args, Vec::new(), again);
    }
    let next = vec![show(&id), moving(&id)];
    answered(&command, client.card(&id), args, next, show(&id))
}

/// Returns `card create` as `given` ran it, under `key`, to be run again: its title and its body as placeholders that the caller fills with what it gave, since no line that the program writes holds a card's words.
fn again(given: &Words<'_>, key: Option<&str>) -> NextAction {
    let words = |name: &str| Param {
        description: Some(format!("The {name} that was given before.")),
        ..Param::default()
    };
    let mut line = format!("firstorder {} --title <title>", CARD_CREATE.words);
    let mut params = BTreeMap::from([("title".to_owned(), words("title"))]);
    if given.body.is_some() {
        line = format!("{line} --body <body>");
        params.insert("body".to_owned(), words("body"));
    }
    if let Some(board) = given.board {
        line = format!("{line} --board {}", quoted(board));
    }
    if let Some(key) = key.or(given.key) {
        line = format!("{line} --key {}", quoted(key));
    }
    NextAction {
        params: Some(params),
        ..NextAction::literal(&line, CARD_CREATE.says)
    }
}
