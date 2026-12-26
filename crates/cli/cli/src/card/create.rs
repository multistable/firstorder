// SPDX-License-Identifier: Apache-2.0
//! `card create`: a new card, made under the run's key, as the server answers it.

use client::{Client, Read};
use serde_json::{Map, Value};
use wire::board::{BoardId, Committed, Create};
use wire::{Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{again, called, key, moving, refusing, show};
use crate::commands::{Command, Effect};
use crate::words::{Flag, Form, Given, Places, Unread};

/// A new card, made on the server.
pub(crate) const CARD_CREATE: Command = Command {
    words: "card create",
    says: "Create a card titled as `--title` says, with the body of `--body` and on the board of `--board` where they are given, under the key of `--key` or a new one that it prints, and give what the create wrote.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Zero,
    examples: &[
        "card create --title Mend",
        "card create --title Mend --body Why --board ABC --key k1",
    ],
    given: "and `--title` with its title",
    form: Form {
        places: Places::These(&[]),
        flags: &[
            Flag::required("--title"),
            Flag::valued("--body"),
            Flag::valued("--board"),
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card create` with what its form read of the words after its own, by one call: what the create wrote, whole, with `card show` of the new card to run first; or the refusal whole. The card's id is made from the run's key, so the same line sent again under the key that it printed is the same command; the line to run again holds its title and its body as placeholders, since they are a card's words.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(title) = given.value("--title") else {
        return misread(&CARD_CREATE, &Unread::Missing("--title"));
    };
    let made = key(given.value("--key"), program.keys).and_then(|key| {
        let board = given.value("--board").map(str::parse::<BoardId>);
        let board = board.transpose().map_err(refusing(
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
        title: title.to_owned(),
        body: given.value("--body").map(ToOwned::to_owned),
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
    let again = again(&CARD_CREATE, given, &["--title", "--body"], &key);
    let next = vec![show(&id), moving(&id)];
    called(&CARD_CREATE, &id, created, args, next, again)
}
