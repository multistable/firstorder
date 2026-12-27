// SPDX-License-Identifier: Apache-2.0
//! `card edit`: a card's title, body, type and priority, each changed where the line gives it, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use wire::board::{CardType, Committed, Edit, Priority};
use wire::{Effect, Envelope, Level};

use crate::Refused;
use crate::answers::{Answer, Program, misread};
use crate::card::{EXPECTED, Made, Sending, Unsent, refusing};
use crate::commands::Command;
use crate::words::{Choice, Flag, Form, Given, Place, Places, Unread};

/// A card's own fields changed, on the server. What it changes is not put back whole by a later edit: a card that had no type is given one, and no command takes it away.
pub(crate) const CARD_EDIT: Command = Command {
    words: "card edit",
    says: "Edit the card named after these words, by its id or the card's key: change its title to that of `--title`, its body to that of `--body`, its type to that of `--type` and its priority to that of `--priority`, each where it is given and one at least, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the edit wrote.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Zero,
    examples: &[
        "card edit ABC-1 --priority 1",
        "card edit ABC-1 --title Mend --body Why --type bug",
    ],
    given: "and one card, with one at least of `--title`, `--body`, `--type` and `--priority`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::valued("--title").withheld(),
            Flag::valued("--body").withheld(),
            Flag::valued("--type"),
            Flag::one_of("--priority", PRIORITY),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// The priorities that a card may be given: each that the published language reads.
const PRIORITY: Choice = Choice {
    valid: || priorities().map(written).collect(),
};

/// Returns each priority of the published language, in the order of their numbers.
fn priorities() -> impl Iterator<Item = Priority> {
    (0..=u8::MAX).filter_map(|number| Priority::try_from(number).ok())
}

/// Returns `priority` as a line gives it: its number.
fn written(priority: Priority) -> String {
    priority.get().to_string()
}

/// Answers `card edit` with what its form read of the words after its own, the card, each field to change, and `--expect` and `--key` where they are given: what the edit wrote, or the refusal whole. A line that gives no field to change is refused before any call.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let &[card] = given.places.as_slice() else {
        return misread(&CARD_EDIT, &Unread::Places(given.places.len()));
    };
    let sending = Sending {
        entry: &CARD_EDIT,
        given,
        card,
    };
    sending.sent(program, |_| {
        Ok(Made {
            command: wire::board::Command::Edit(edit(given)?),
            ids: Vec::new(),
        })
    })
}

/// Returns the edit that `given` asks for: each field that it gives, at its new value.
///
/// # Errors
///
/// The refusal of a line that gives no field, of a type that is none, or of a priority that is none, with what to do about it.
fn edit(given: &Given<'_>) -> Result<Edit, Unsent> {
    let card_type = given.value("--type").map(str::parse::<CardType>);
    let priority = given.value("--priority").map(|word| {
        priorities()
            .find(|priority| written(*priority) == word)
            .ok_or_else(|| {
                Refused::usage(
                    "The value of `--priority` is no priority: a priority is from 0 to 4.",
                    "Give `--priority` a whole number from 0 to 4.",
                )
            })
    });
    let edit = Edit {
        title: given.value("--title").map(ToOwned::to_owned),
        body: given.value("--body").map(ToOwned::to_owned),
        r#type: card_type.transpose().map_err(refusing(
            "Give `--type` the name of a type of card, as `bug`, or leave it out.",
        ))?,
        priority: priority.transpose()?,
    };
    let nothing = edit.title.is_none()
        && edit.body.is_none()
        && edit.r#type.is_none()
        && edit.priority.is_none();
    if nothing {
        return Err(Unsent::Line(Refused::usage(
            "The line gives nothing to change.",
            "Give `card edit` one at least of `--title`, `--body`, `--type` and `--priority`, each with its new value.",
        )));
    }
    Ok(edit)
}
