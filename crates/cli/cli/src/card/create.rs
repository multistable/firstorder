// SPDX-License-Identifier: Apache-2.0
//! `card create`: a new card, made under the run's key, as the server answers it.

use client::{Client, Read};
use serde_json::Value;
use wire::board::{BoardId, Committed, Create};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{called, key, moving, of_the_turn, refusing, show};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places, Unread, Values};

/// A new card, made on the server.
pub(crate) const CARD_CREATE: Command = Command {
    words: "card create",
    says: "Create a card of the title given after these words, with the body of `--body` and on the board of `--board` where they are given, under the key of `--key` or a new one that it prints, and give what the create wrote. Without `--board` the card goes to the one board that you see, and where you see none, or several, the create is refused, and says how many. A title that opens with `--` is read as a flag, and refused: create the card with another, and give it that one by `card edit --title`.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Zero,
    examples: &[
        "card create Mend",
        "card create Mend --body Why --board ABC --key k1",
    ],
    given: "and one title, between quotes where it holds a space",
    form: Form {
        places: Places::These(&[TITLE]),
        flags: &[
            Flag::valued("--body").withheld(),
            Flag::valued("--board"),
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// The new card's title, the one word that `card create` takes by place: a card's words, and so withheld.
const TITLE: Place = Place {
    values: Values::Withheld,
    dashed: Some(
        "give a title that opens with `--` by `card edit --title`, once the card is created with another",
    ),
    ..Place::any("title")
};

/// Answers `card create` with what its form read of the words after its own, by one call: what the create wrote, whole, with `card show` of the new card to run first, or of the turn's own where a turn made it, which reads and moves no other; or the refusal whole. The card's id is made from the run's key, so the same line sent again under the key that it printed is the same command; it prints its board and its key, and the card's id, but neither its title nor its body, which are a card's words. A line whose key or whose board does not read, in that order, is refused before the call.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let &[title] = given.places.as_slice() else {
        return misread(&CARD_CREATE, &Unread::Places(given.places.len()));
    };
    let made = key(given.value("--key"), program.keys).and_then(|key| {
        let board = given.value("--board").map(str::parse::<BoardId>);
        let board = board.transpose().map_err(refusing(
            "Give `--board` a board's id, or leave it out where you see one board alone.",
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
    let next = match of_the_turn(program) {
        Some(own) => vec![show(&own)],
        None => vec![show(&id), moving(&id)],
    };
    let again = CARD_CREATE.again(&given);
    called(program, &CARD_CREATE, &id, created, args, next, again)
}
