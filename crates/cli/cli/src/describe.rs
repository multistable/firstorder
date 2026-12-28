// SPDX-License-Identifier: Apache-2.0
//! `describe`: what the program is, and the parts that it is made of, or one command whole, which `--help` after the command's words answers too; and `describe` as the next action that a refusal offers last, after the line run again where that may mend it, or `card show` where a card command's refusal sends its caller to the card, or `org list` where `org create` does not know whether it made the organisation, but for a policy's problems, which offer `policy check` of its folder alone.

use wire::{
    CommandEither, CommandFlag, CommandPlace, CommandWhole, Description, Envelope, NextAction,
    Refusal,
};

use crate::answers::{PROGRAM, group_of, holds, nearest};
use crate::commands::{COMMANDS, Command, DESCRIBE};
use crate::words::{Given, Place, Places, Takes, Unread, Values};

/// Answers `describe`: the program of `version`, described, with `command` whole where one is asked about, and then the listing of its group of `list`, where it has one, to run next. It is the one answer of `describe` with a command's words and of `--help` after them, so that the two are the same line.
pub(crate) fn answer(
    version: &'static str,
    list: &[Command],
    command: Option<&Command>,
) -> Envelope<Description> {
    let program = Description::of(version);
    let Some(command) = command else {
        return Envelope::answered(&DESCRIBE.line(), program, Vec::new());
    };
    let described = Description {
        command: Some(whole(command)),
        ..program
    };
    let given = Given {
        places: command.words.split(' ').collect(),
        ..Given::default()
    };
    let next = group_of(list, command).into_iter().collect();
    Envelope::answered(&DESCRIBE.line(), described, next).with_args(DESCRIBE.args(&given))
}

/// Returns the command of the program's list that `words`, those after `describe`, name; none where there are none.
///
/// # Errors
///
/// Words that are a group's, or that name nothing, with the closest commands.
pub(crate) fn asked(words: &[&str]) -> Result<Option<Command>, Unread> {
    if words.is_empty() {
        return Ok(None);
    }
    let line = words.join(" ");
    let named = COMMANDS.iter().find(|command| command.words == line);
    match named {
        Some(command) => Ok(Some(*command)),
        None if holds(COMMANDS, words) => Err(Unread::Group(line)),
        None => Err(Unread::NoSuchCommand(nearest(COMMANDS, words))),
    }
}

/// Returns `command`, whole, as its entry says it and its form reads its words.
fn whole(command: &Command) -> CommandWhole {
    let form = &command.form;
    let place = |place: &Place, required, repeated| {
        let (valid, written) = held(place.values);
        CommandPlace {
            name: place.name.to_owned(),
            what: (place.what != place.name).then(|| place.what.to_owned()),
            required,
            repeated,
            valid,
            written,
        }
    };
    let flags = form.flags.iter().map(|flag| {
        let (takes_value, (valid, written)) = match flag.takes {
            Takes::Nothing => (false, (None, None)),
            Takes::Value(values) => (true, held(values)),
        };
        CommandFlag {
            name: flag.name.to_owned(),
            takes_value,
            required: flag.is_required(),
            valid,
            written,
        }
    });
    CommandWhole {
        words: command.words.to_owned(),
        says: command.says.to_owned(),
        given: command.given.to_owned(),
        places: match form.places {
            Places::These(places) => places.iter().map(|one| place(one, true, false)).collect(),
            Places::OneOrMore(one) => vec![place(&one, true, true)],
            Places::Command(one, _) => vec![place(&one, false, true)],
        },
        flags: flags.collect(),
        either: form.either.map(|either| CommandEither {
            name: either.name.to_owned(),
            one: either.one.to_owned(),
            other: either.other.to_owned(),
        }),
        effect: command.effect,
        reversible: command.reversible,
        external: command.external,
        level: command.level,
        examples: command
            .examples
            .iter()
            .map(|example| format!("{PROGRAM} {example}"))
            .collect(),
    }
}

/// Returns what `values` are held to: each value of their choice, and how they must be written; none of what they are not held to.
fn held(values: Values) -> (Option<Vec<String>>, Option<String>) {
    match values {
        Values::OneOf(choice) => (Some((choice.valid)()), None),
        Values::Written(written) => (None, Some(written.as_written.to_owned())),
        Values::Any | Values::Withheld | Values::Read(_) | Values::Path => (None, None),
    }
}

/// Returns `describe`, as a next action: the one way that a command offers it.
pub(crate) fn describe() -> NextAction {
    NextAction::literal(&DESCRIBE.line(), DESCRIBE.says)
}

/// Returns what a command refused with `refusal` offers to run next: `again`, the line run again, first where there is one and running it again may mend the refusal, and then `describe`. A part's refusal is offered by it, and a server's, but for one that sends its caller to the card, whether the server's or a card command's of its own line, which `looking` in `card.rs` offers.
pub(crate) fn offered(refusal: &Refusal, again: Option<NextAction>) -> Vec<NextAction> {
    match again {
        Some(again) if refusal.retryable() => vec![again, describe()],
        Some(_) | None => vec![describe()],
    }
}

#[cfg(test)]
mod tests;
