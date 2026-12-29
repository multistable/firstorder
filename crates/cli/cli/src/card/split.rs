// SPDX-License-Identifier: Apache-2.0
//! `card split`: a card's work shared out among new cards, its pieces, each of an id made from the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use serde_json::{Map, Value};
use wire::board::{Committed, Piece, Split};
use wire::{Effect, Envelope, Level};

use crate::Refused;
use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, Sending, objects};
use crate::commands::Command;
use crate::words::{Flag, Form, Given, Place, Places, Unread};

/// A card split into pieces, on the server. No command takes a piece back into its card.
pub(crate) const CARD_SPLIT: Command = Command {
    words: "card split",
    says: "Split the card named after these words, by its id or the card's key, into new cards: make one for each piece of `--pieces`, a JSON list of objects of a `title`, in their order, each of an id that is made from the command's key and printed under `cards`, and standing where the card stands, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the split wrote. Only an open card is split, and none in a role that waits for a yes. The card stays open beside its pieces, and no command joins them to it again.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &[
        "card split ABC-1 --pieces '[{\"title\":\"Read the export\"},{\"title\":\"Write the export\"}]'",
        "card split ABC-1 --pieces '[{\"title\":\"Read the export\"}]' --expect 3",
    ],
    given: "and one card with `--pieces`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::valued(PIECES).withheld().required(),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// The flag that holds the pieces, whose titles are cards' words, and so withheld.
const PIECES: &str = "--pieces";

/// Answers `card split` with what its form read of the words after its own, the card and `--pieces`, then `--expect` and `--key` where they are given: what the split wrote, or the refusal whole. Each piece's id is made from the run's key and its place in the list, so the same line sent again under the key that it printed is the same command; the ids are printed under `cards`, in the order of the pieces.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let Some(list) = given.value(PIECES) else {
        return misread(&CARD_SPLIT, &Unread::Missing(PIECES));
    };
    let sending = Sending {
        entry: &CARD_SPLIT,
        given,
    };
    sending.sent(program, |key| {
        let pieces: Vec<Piece> = client::pieces(key)
            .zip(titles(list)?)
            .map(|(card, title)| Piece { card, title })
            .collect();
        let cards = pieces.iter().map(|piece| piece.card.to_string()).collect();
        Ok(Made {
            command: wire::board::Command::Split(Split { pieces }),
            ids: vec![("cards", cards)],
        })
    })
}

/// Returns the title of each piece that `list`, the value of `--pieces`, holds, in their order.
///
/// # Errors
///
/// `usage`, with what to do about it, where the value is no list of pieces, or an empty one, or gives a piece more than its title, as an id, which the run makes. It says nothing of the value, which holds cards' words.
fn titles(list: &str) -> Result<Vec<String>, Box<Refused>> {
    let titles: Option<Vec<String>> =
        objects(list).and_then(|pieces| pieces.into_iter().map(title).collect());
    titles.filter(|titles| !titles.is_empty()).ok_or_else(|| {
        Refused::usage(
            "This line gives `--pieces` a value that is no JSON list of the pieces of a split.",
            "Give `card split` `--pieces` a JSON list with an object for each piece, one at least, which holds its `title` and nothing else, as `[{\"title\":\"Read the export\"}]`, in one word of the line: the run makes each piece's id.",
        )
        .told([("argument", Value::from(PIECES))])
    })
}

/// Returns the title of `piece`, where that is a text and all that the piece holds.
fn title(mut piece: Map<String, Value>) -> Option<String> {
    let title = piece.remove("title");
    match title {
        Some(Value::String(title)) if piece.is_empty() => Some(title),
        Some(_) | None => None,
    }
}
