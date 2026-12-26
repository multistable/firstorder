// SPDX-License-Identifier: Apache-2.0
//! What the card commands share: the key that each run makes or is given, the one way to send a command to one card, [`Sending::sent`], the answer of a call, whole whether the server did what was asked or refused it, and what each offers to run next.
//!
//! Each leaf's file holds its command's entry first, which the list names, and then what answers it. A leaf knows no server: the program hands it the transport that carries its calls, and the keys that it makes, as values.

pub(crate) mod create;
pub(crate) mod link;
pub(crate) mod moves;
pub(crate) mod show;

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use client::{Client, Read, Stop};
use serde_json::{Map, Value};
use wire::board::{CommandKey, Committed, Role};
use wire::{Code, Envelope, NextAction, Param, Refusal};

use crate::Refused;
use crate::answers::Program;
use crate::card::link::CARD_LINK;
use crate::card::moves::CARD_MOVE;
use crate::card::show::CARD_SHOW;
use crate::commands::Command;
use crate::describe::{describe, offered};
use crate::shell::quoted;
use crate::words::Given;

/// The keys that the card commands make, which the host fills from the system's randomness and hands to [`run`](crate::run), as it hands its server.
pub trait Keys {
    /// Returns a new key, which no other command was given.
    ///
    /// # Errors
    ///
    /// Where the system gives no randomness, `bug`, with what to do about it.
    fn fresh(&self) -> Result<CommandKey, Box<Refused>>;
}

/// Returns what gives a refusal of a reader of the command's words as the command line's own, with `fix`.
pub(crate) fn refusing(fix: &'static str) -> impl Fn(Refusal) -> Box<Refused> {
    move |refusal| Refused::of(refusal, fix)
}

/// What to do about a key that `--key` gives and that is no key.
const KEY: &str =
    "Give `--key` a key that an earlier run printed, or leave it out to make a new one.";

/// Returns the key that `given`, the value of `--key`, names; else a new one that `keys` makes.
///
/// # Errors
///
/// The refusal of a value of `--key` that is no key, `bad_key`, with what to do about it.
pub(crate) fn key(given: Option<&str>, keys: &dyn Keys) -> Result<CommandKey, Box<Refused>> {
    match given {
        Some(given) => given.parse().map_err(refusing(KEY)),
        None => keys.fresh(),
    }
}

/// What to do about a value of `--expect` that is no revision.
const EXPECT: &str = "Give `--expect` the revision of the card that you read, a whole number from 1, as its card view shows it under `revision`, or leave it out.";

/// Returns the revision of the card that `given`, the value of `--expect`, names, where it is given, read as the endpoint reads it: [`wire::endpoints::revision`].
///
/// # Errors
///
/// The refusal of a value of `--expect` that is no revision, `usage`, with what to do about it.
fn expect(given: Option<&str>) -> Result<Option<NonZeroU32>, Box<Refused>> {
    let Some(given) = given else {
        return Ok(None);
    };
    wire::endpoints::revision(given)
        .map(Some)
        .ok_or_else(|| {
            Refused::usage(
                &format!("The value of `--expect`, `{given}`, is no revision: a revision is a whole number from 1."),
                EXPECT,
            )
        })
}

/// A command to one card, as its leaf reads its line, but for what the leaf makes once the run has its key, [`Made`].
pub(crate) struct Sending<'a> {
    /// The leaf's entry of the list, whose form takes `--expect` and `--key`.
    pub(crate) entry: &'a Command,
    /// What the form read of the line.
    pub(crate) given: &'a Given<'a>,
    /// The card, by its id or its key.
    pub(crate) card: &'a str,
    /// What the leaf prints of its own words, each under its name, after the card and before what is made; never a card's words.
    pub(crate) args: Vec<(&'static str, Value)>,
    /// The flags whose values are a card's words, which the line to run again holds as placeholders.
    pub(crate) words: &'static [&'static str],
}

/// What a leaf makes of its words once the run has its key.
pub(crate) struct Made {
    /// The command to send.
    pub(crate) command: wire::board::Command,
    /// Each id that the leaf made from the key, under the name that it is printed by; none where the command makes nothing.
    pub(crate) ids: Vec<(&'static str, Value)>,
}

impl Sending<'_> {
    /// Sends by one call the command that `make` makes with the run's key, which `--key` gives or the program makes, to the card at the revision of `--expect`, where the line gives one, and answers what it wrote, or the refusal whole. It prints the card, the leaf's own arguments, the ids made, the revision and the key; and offers `card show` of the card, or, once refused, what [`called`] says, the line as [`again`] writes it among it. A line whose key, whose own words or whose revision does not read, in that order, is refused before any call, and prints the card and the leaf's own arguments alone.
    pub(crate) fn sent(
        self,
        program: &Program<'_>,
        make: impl FnOnce(&CommandKey) -> Result<Made, Box<Refused>>,
    ) -> Envelope<Read<Committed>> {
        let named = |(name, value): (&str, Value)| (name.to_owned(), value);
        let mut args = Map::from_iter([("card".to_owned(), Value::from(self.card))]);
        args.extend(self.args.into_iter().map(named));
        let read = key(self.given.value("--key"), program.keys).and_then(|key| {
            let built = make(&key)?;
            Ok((key, built, expect(self.given.value("--expect"))?))
        });
        let (key, Made { command, ids }, expect) = match read {
            Ok(read) => read,
            Err(refused) => return refused.envelope(self.entry, args, None),
        };
        args.extend(ids.into_iter().map(named));
        if let Some(expect) = expect {
            args.insert("expect".to_owned(), Value::from(expect.get()));
        }
        args.insert("key".to_owned(), Value::from(key.as_str()));
        let sent = Client::new(program.transport).send(self.card, &command, &key, expect);
        let again = again(self.entry, self.given, self.words, &key);
        let next = vec![show(self.card)];
        called(self.entry, self.card, sent, args, next, again)
    }
}

/// Returns the line of `command` that gave `given`, to be run again under `key`: its words by place, then each flag that it gave, in the order of the command's form, as they were typed, each one word of a shell, and `--key` last. A flag of `words`, whose value is a card's words, has a placeholder in the value's place, which the caller fills with what it gave, since no line that the program writes holds a card's words.
pub(crate) fn again(
    command: &Command,
    given: &Given<'_>,
    words: &[&str],
    key: &CommandKey,
) -> NextAction {
    let mut line = command.line();
    let mut params = BTreeMap::new();
    for place in &given.places {
        line = format!("{line} {}", quoted(place));
    }
    for flag in command.form.flags.iter().map(|flag| flag.name) {
        if flag == "--key" {
            continue;
        }
        if given.alone.contains(flag) {
            line = format!("{line} {flag}");
        }
        let Some(value) = given.value(flag) else {
            continue;
        };
        if words.contains(&flag) {
            let name = flag.trim_start_matches('-');
            line = format!("{line} {flag} <{name}>");
            let param = Param {
                description: Some(format!("The {name} that was given before.")),
                ..Param::default()
            };
            params.insert(name.to_owned(), param);
        } else {
            line = format!("{line} {flag} {}", quoted(value));
        }
    }
    line = format!("{line} --key {}", quoted(key.as_str()));
    NextAction {
        params: (!params.is_empty()).then_some(params),
        ..NextAction::literal(&line, command.says)
    }
}

/// The codes of the refusals whose fix sends the caller to the card, to read what it holds or how it stands before it sends anything more: no repeat mends one of them.
const LOOKS: [Code; 10] = [
    Code::Stale,
    Code::Duplicate,
    Code::NoComment,
    Code::NoAsk,
    Code::NoLink,
    Code::NoTag,
    Code::NotOnCard,
    Code::AlreadySettled,
    Code::BeforeAcceptance,
    Code::NoSuchMove,
];

/// Returns the envelope of `command`, which ran with `args` and called the server for `card`, named by its id or its key, as the server answered it: `result`, with `next`; or the refusal whole, as the server wrote it, with `card show` of the card and then `describe` after it where its code is one of [`LOOKS`], and else with what [`offered`] offers, `again`, the same line, among it. A refusal made before any call is a part's, which [`Refused::envelope`](crate::Refused::envelope) answers.
pub(crate) fn called<R>(
    command: &Command,
    card: &str,
    result: Result<R, Box<Stop>>,
    args: Map<String, Value>,
    next: Vec<NextAction>,
    again: NextAction,
) -> Envelope<R> {
    let line = command.line();
    match result {
        Ok(result) => Envelope::answered(&line, result, next).with_args(args),
        Err(stop) => {
            let Stop { refusal, fix } = *stop;
            let next = if LOOKS.iter().any(|code| refusal.code() == *code) {
                vec![show(card), describe()]
            } else {
                offered(&refusal, Some(again))
            };
            Envelope::passed(&line, refusal, fix, next).with_args(args)
        }
    }
}

/// Returns `card show` of `card`, as a next action.
pub(crate) fn show(card: &str) -> NextAction {
    NextAction::literal(
        &format!("{} {}", CARD_SHOW.line(), quoted(card)),
        CARD_SHOW.says,
    )
}

/// Returns `card move` of `card` to a role that its caller chooses among the roles, as a next action.
pub(crate) fn moving(card: &str) -> NextAction {
    let role = Param {
        choices: Some(roles()),
        description: Some("The role to move the card to.".to_owned()),
        ..Param::default()
    };
    NextAction {
        params: Some(BTreeMap::from([("role".to_owned(), role)])),
        ..NextAction::literal(
            &format!("{} {} <role>", CARD_MOVE.line(), quoted(card)),
            CARD_MOVE.says,
        )
    }
}

/// Returns `card link` of `card` to a pull request, by its address, as a next action.
pub(crate) fn linking(card: &str) -> NextAction {
    let address = Param {
        description: Some("The pull request's address, written `owner/name#number`.".to_owned()),
        ..Param::default()
    };
    NextAction {
        params: Some(BTreeMap::from([("address".to_owned(), address)])),
        ..NextAction::literal(
            &format!(
                "{} {} --kind pull --address <address>",
                CARD_LINK.line(),
                quoted(card)
            ),
            CARD_LINK.says,
        )
    }
}

/// Returns each role's name, as the published language writes it, in the order of the board's columns.
pub(crate) fn roles() -> Vec<String> {
    Role::ALL
        .iter()
        .map(|role| role.name().to_owned())
        .collect()
}

#[cfg(test)]
mod tests;
