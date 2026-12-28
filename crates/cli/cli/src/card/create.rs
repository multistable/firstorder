// SPDX-License-Identifier: Apache-2.0
//! `card create`: a new card, made under the run's key, as the server answers it.

use client::{Client, Read};
use serde_json::Value;
use wire::board::{BoardId, Committed, Create};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{called, key, moving, refusing, show};
use crate::commands::Command;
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
            Flag::valued("--title").withheld().required(),
            Flag::valued("--body").withheld(),
            Flag::valued("--board"),
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `card create` with what its form read of the words after its own, by one call: what the create wrote, whole, with `card show` of the new card to run first; or the refusal whole. The card's id is made from the run's key, so the same line sent again under the key that it printed is the same command; it prints its board and its key, and the card's id, but neither its title nor its body, which are a card's words. A line whose key or whose board does not read, in that order, is refused before the call.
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
        Err(refused) => return refused.envelope(&CARD_CREATE, CARD_CREATE.args(given), None),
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
    let id = card.to_string();
    let given = given.clone().with("--key", key.as_str());
    let mut args = CARD_CREATE.args(&given);
    args.insert("card".to_owned(), Value::from(id.as_str()));
    let created = Client::new(program.transport).create(&create, &key);
    let next = vec![show(&id), moving(&id)];
    let again = CARD_CREATE.again(&given);
    called(&CARD_CREATE, &id, created, args, next, again)
}
