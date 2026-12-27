// SPDX-License-Identifier: Apache-2.0
//! `card link`: a card tied to another card or to a thing outside the board, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use serde_json::Value;
use wire::board::{CardId, Committed, Link, LinkKind, Target};
use wire::{Effect, Envelope, Level};

use crate::Refused;
use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, Sending, refusing, unread};
use crate::commands::Command;
use crate::words::{Chosen, Either, Flag, Form, Given, Place, Places, Unread};

/// A card linked to another card or to a thing outside the board, on the server.
pub(crate) const CARD_LINK: Command = Command {
    words: "card link",
    says: "Link the card named after these words, by its id or the card's key, to the card of `--card`, or to a pull request or other thing outside, by the address of `--address`, by a link of the kind of `--kind`, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the link wrote.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Zero,
    examples: &[
        "card link ABC-1 --kind pull --address example/widgets#12",
        "card link --kind duplicate --card 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f ABC-1",
    ],
    given: "and one card with `--kind` and `--card` or `--address`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::required("--kind"),
            Flag::valued("--card").read_by(|word| word.parse::<CardId>().is_ok()),
            Flag::valued("--address"),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: Some(LINK_TARGET),
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// What a link points at: another card, by `--card`, or a thing outside the board, by `--address`, of which a line gives one, printed as the link's target.
const LINK_TARGET: Either = Either {
    name: "target",
    one: "--card",
    other: "--address",
};

/// Answers `card link` with what its form read of the words after its own: the card, `--kind`, one of `--card` and `--address`, and `--expect` and `--key` where they are given. It answers what the link wrote, or the refusal whole. The link's id is made from the run's key, so the same line sent again under the key that it printed is the same command.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let &[card] = given.places.as_slice() else {
        return misread(&CARD_LINK, &Unread::Places(given.places.len()));
    };
    let Some(kind) = given.value("--kind") else {
        return misread(&CARD_LINK, &Unread::Missing("--kind"));
    };
    let Some(target) = given.either(LINK_TARGET) else {
        return misread(&CARD_LINK, &Unread::Neither(LINK_TARGET));
    };
    let sending = Sending {
        entry: &CARD_LINK,
        given,
        card,
    };
    sending.sent(program, |key| {
        let (kind, target) = tied(kind, target)?;
        let link = client::link(key);
        Ok(Made {
            command: wire::board::Command::Link(Link { link, kind, target }),
            ids: vec![("link", Value::from(link.to_string()))],
        })
    })
}

/// Returns the kind that `kind`, the value of `--kind`, names, and what the link points at, `target`: another card, by its id, or a thing outside the board, by its address.
///
/// # Errors
///
/// The refusal of a kind that is none, or of a card's id that is none, with what to do about it.
fn tied(kind: &str, target: Chosen<'_>) -> Result<(LinkKind, Target), Box<Refused>> {
    let kind = LinkKind::try_from(kind.to_owned()).map_err(refusing(
        "Give `--kind` a kind of link, as `pull` or `duplicate`.",
    ))?;
    let target = match target {
        Chosen::One(card) => Target::Card(card.parse::<CardId>().map_err(unread(
            "The value of `--card` is no card's id: an id is a UUID.",
            "Give `--card` the id of the card to link to, as its card view gives it under `id`.",
        ))?),
        Chosen::Other(address) => Target::Address(address.to_owned()),
    };
    Ok((kind, target))
}
