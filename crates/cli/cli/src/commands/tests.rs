// SPDX-License-Identifier: Apache-2.0
//! What an entry of the list says twice: what its command takes, as its form reads a line and as `given` says it in a refusal's fix. Nothing else holds the two to agree, so each entry is held here, as the census holds what a command answers.

use super::{COMMANDS, Command, DESCRIBE, DOCTOR_REPLAY, SERVE};
use crate::card::link::CARD_LINK;
use crate::card::show::CARD_SHOW;
use crate::words::{Need, Places};

/// What `given` says of a command that takes nothing after its words.
const NOTHING: &str = "and nothing after it";

/// Returns each word of `given`, without the marks that quote it or end a clause.
fn said(given: &str) -> Vec<&str> {
    given
        .split_whitespace()
        .map(|word| word.trim_matches(|mark| matches!(mark, '`' | ',' | '.')))
        .collect()
}

/// Returns what `command`'s `given` leaves out of its form, or says against it.
fn unsaid(command: &Command) -> Vec<&'static str> {
    let words = said(command.given);
    let named = |what: &str| words.contains(&what);
    let mut faults = Vec::new();
    if (command.given == NOTHING) != command.form.takes_nothing() {
        faults.push("it says that it takes nothing, or does not say so of a form that does");
    }
    let places = match command.form.places {
        Places::These(places) => places.to_vec(),
        Places::OneOrMore(place) => vec![place],
    };
    if !places
        .iter()
        .all(|place| named(place.what) || named(&format!("{}s", place.what)))
    {
        faults.push("it does not name a word by place by what it names");
    }
    let mut flags = command.form.flags.iter();
    if !flags.all(|flag| flag.need == Need::Optional || named(flag.name)) {
        faults.push("it does not name a flag that a line must give");
    }
    let pair = command.form.either;
    if pair.is_some_and(|either| !(named(either.one) && named(either.other))) {
        faults.push("it does not name each flag of its pair");
    }
    faults
}

/// Each command of the list says what it takes, in the sentence that a refusal gives, as its form reads it: each word by place by what it names, each flag that a line must give and each flag of its pair, or that it takes nothing.
///
/// Scenario: each command of the list is read for its `given` and its form.
///
/// Expected behavior:
/// - no command's `given` leaves anything out of its form, or says against it.
#[test]
fn each_commands_sentence_names_what_its_form_takes() {
    for command in COMMANDS {
        assert_eq!(unsaid(command), [""; 0], "{}", command.words);
    }
}

/// The test refuses a command whose sentence of what it takes leaves out what its form takes, or says against it.
///
/// Scenario: commands of the list are planted, one fault each, with a `given` that names no card for `card show`; no `--policy` for `serve`; no `--address` for `card link`; nothing for `doctor --replay`, which takes a flag; and a word by place for `describe`, which takes nothing.
///
/// Expected behavior:
/// - each is refused for its own fault alone.
#[test]
fn a_planted_sentence_of_what_a_command_takes_is_refused() {
    let planted = [
        (
            Command {
                given: "and one thing",
                ..CARD_SHOW
            },
            "it does not name a word by place by what it names",
        ),
        (
            Command {
                given: "and its folder",
                ..SERVE
            },
            "it does not name a flag that a line must give",
        ),
        (
            Command {
                given: "and one card with `--kind` and `--card`",
                ..CARD_LINK
            },
            "it does not name each flag of its pair",
        ),
        (
            Command {
                given: NOTHING,
                ..DOCTOR_REPLAY
            },
            "it says that it takes nothing, or does not say so of a form that does",
        ),
        (
            Command {
                given: "and one word",
                ..DESCRIBE
            },
            "it says that it takes nothing, or does not say so of a form that does",
        ),
    ];
    for (command, why) in planted {
        assert_eq!(unsaid(&command), [why], "{}", command.given);
    }
}
