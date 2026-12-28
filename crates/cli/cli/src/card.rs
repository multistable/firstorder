// SPDX-License-Identifier: Apache-2.0
//! What the card commands share: the key that each run makes or is given, the one way to send a command to one card, [`Sending::sent`], the answer of a call, whole whether the server did what was asked or refused it, and what each offers to run next.
//!
//! Each leaf's file holds its command's entry first, which the list names, and then what answers it. A leaf knows no server: the program hands it the transport that carries its calls, and the keys that it makes, as values.

pub(crate) mod assign;
pub(crate) mod close;
pub(crate) mod comment;
pub(crate) mod create;
pub(crate) mod edit;
pub(crate) mod edit_comment;
pub(crate) mod hand_back;
pub(crate) mod link;
pub(crate) mod moves;
pub(crate) mod reopen;
pub(crate) mod show;
pub(crate) mod take;
pub(crate) mod withdraw_comment;

use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::str::FromStr;

use client::{Client, Read, Stop};
use serde::Serialize;
use serde_json::{Map, Value};
use wire::board::{CommandKey, CommentId, Committed, Role};
use wire::{Code, Envelope, NextAction, Param, Refusal};

use crate::Refused;
use crate::answers::{Program, misread};
use crate::card::link::CARD_LINK;
use crate::card::moves::CARD_MOVE;
use crate::card::show::CARD_SHOW;
use crate::commands::Command;
use crate::describe::{describe, offered};
use crate::words::{Flag, Given, Unread};

/// The keys that the card commands make, which the host fills from the system's randomness and hands to [`run`](crate::run), as it hands its server.
pub trait Keys {
    /// Returns a new key, which no other command was given.
    ///
    /// # Errors
    ///
    /// Where the system gives no randomness, `bug`, with what to do about it.
    fn fresh(&self) -> Result<CommandKey, Box<Refused>>;
}

/// Returns what gives a refusal of a reader of the command's words, whose sentence holds none of them, as the command line's own, with `fix`.
pub(crate) fn refusing(fix: &'static str) -> impl Fn(Refusal) -> Box<Refused> {
    move |refusal| Refused::of(refusal, fix)
}

/// Returns the id, of a thing of the sort `sort`, as `actor`, that `word`, the value of `flag`, gives: the one reader of an id that a flag gives a card command.
///
/// # Errors
///
/// The refusal of a value that is no id, `bad_ref`, with `fix`. Its sentence names the flag alone, where that of the id's own reader holds the value.
pub(crate) fn id_of<T: FromStr>(
    flag: &str,
    word: &str,
    sort: &str,
    fix: &str,
) -> Result<T, Box<Refused>> {
    let message = format!("The value of `{flag}` is no {sort}'s id: an id is a UUID.");
    word.parse()
        .map_err(|_| Refused::new(Code::BadRef, &message, fix))
}

/// Returns the flag `name`, whose value is the id of a comment on the card of the line, as [`comment_of`] reads it, and which a line may leave out.
pub(crate) const fn naming_a_comment(name: &'static str) -> Flag {
    Flag::valued(name).read_by(|word| word.parse::<CommentId>().is_ok())
}

/// Returns the comment that `word`, the value of `flag`, names by its id: the one reader of a comment that a line names.
///
/// # Errors
///
/// The refusal of a value that is no id, `bad_ref`, whose sentence names the flag alone, with what to do about it, which sends the caller to the card.
pub(crate) fn comment_of(flag: &str, word: &str) -> Result<CommentId, Unsent> {
    let fix = format!(
        "Give `{flag}` the id of a comment on the card, as its card view lists it under `comments`."
    );
    id_of(flag, word, "comment", &fix).map_err(Unsent::Look)
}

/// Returns the name of each of `set`, the values of a set of the published language that lists none itself, in their order.
pub(crate) fn names<T: Serialize>(set: &[T]) -> Vec<String> {
    set.iter().filter_map(name).collect()
}

/// Returns the value of `set` that `word` names, as the published language writes it.
pub(crate) fn named<T: Copy + Serialize>(set: &[T], word: &str) -> Option<T> {
    let mut set = set.iter().copied();
    set.find(|value| name(value).as_deref() == Some(word))
}

/// Returns the name of `value`, as the published language writes it.
fn name<T: Serialize>(value: &T) -> Option<String> {
    match serde_json::to_value(value) {
        Ok(Value::String(name)) => Some(name),
        Ok(_) | Err(_) => None,
    }
}

/// `--expect`, the revision that a command expects its card at, which each command to one card takes.
pub(crate) const EXPECTED: Flag =
    Flag::valued("--expect").read_by(|word| wire::endpoints::revision(word).is_some());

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
/// The refusal of a value of `--expect` that is no revision, `usage`, with what to do about it, which sends the caller to the card.
fn expect(given: Option<&str>) -> Result<Option<NonZeroU32>, Unsent> {
    let Some(given) = given else {
        return Ok(None);
    };
    wire::endpoints::revision(given).map(Some).ok_or_else(|| {
        Unsent::Look(Refused::usage(
            "The value of `--expect` is no revision: a revision is a whole number from 1.",
            EXPECT,
        ))
    })
}

/// Why a command to one card was refused before any call: the refusal of a value of its line, by where its fix sends the caller. A refusal turned into one by `?` is of the line.
pub(crate) enum Unsent {
    /// The fix sends the caller to the card of the line, to read there what the value names, as a comment's id: `card show` of the card is offered, and then `describe`.
    Look(Box<Refused>),
    /// The fix says all that the caller needs, or sends it elsewhere, as to another card: `describe` alone is offered.
    Line(Box<Refused>),
}

impl From<Box<Refused>> for Unsent {
    fn from(refused: Box<Refused>) -> Self {
        Self::Line(refused)
    }
}

/// A command to one card, the first word by place of its line, as its leaf hands it over, but for what the leaf makes once the run has its key, [`Made`]. A leaf says nothing here of its card or of what is printed: the command's form does.
pub(crate) struct Sending<'a> {
    /// The leaf's entry of the list, whose form takes the card first by place, by its id or its key, and `--expect` and `--key`.
    pub(crate) entry: &'a Command,
    /// What the form read of the line.
    pub(crate) given: &'a Given<'a>,
}

/// What a leaf makes of its words once the run has its key.
pub(crate) struct Made {
    /// The command to send.
    pub(crate) command: wire::board::Command,
    /// Each id that the leaf made from the key, under the name that it is printed by; none where the command makes nothing.
    pub(crate) ids: Vec<(&'static str, Value)>,
}

impl Sending<'_> {
    /// Sends by one call the command that `make` makes with the run's key, which `--key` gives or the program makes, to the card of the line at the revision of `--expect`, where the line gives one, and answers what it wrote, or the refusal whole. It prints the arguments of the line as [`Command::args`] gives them, the run's key among them and the revision as its number, and the ids made; and offers `card show` of the card, or, once refused, what [`called`] says, the line as [`Command::again`] writes it, under the run's key, among it. A line whose key, whose own words or whose revision does not read, in that order, is refused before any call, and prints its arguments as [`Command::args`] gives them too, so that no value that its flag's reader does not read is said back, and no key or id that the run would have made; it offers what its [`Unsent`] says.
    pub(crate) fn sent(
        self,
        program: &Program<'_>,
        make: impl FnOnce(&CommandKey) -> Result<Made, Unsent>,
    ) -> Envelope<Read<Committed>> {
        let Self { entry, given } = self;
        let Some(&card) = given.places.first() else {
            return misread(entry, &Unread::Places(given.places.len()));
        };
        let read = key(given.value("--key"), program.keys)
            .map_err(Unsent::Line)
            .and_then(|key| {
                let built = make(&key)?;
                Ok((key, built, expect(given.value("--expect"))?))
            });
        let (key, Made { command, ids }, expect) = match read {
            Ok(read) => read,
            Err(Unsent::Look(refused)) => {
                return refused.offering(entry, entry.args(given), looking(card));
            }
            Err(Unsent::Line(refused)) => return refused.envelope(entry, entry.args(given), None),
        };
        let given = given.clone().with("--key", key.as_str());
        let mut args = entry.args(&given);
        args.extend(ids.into_iter().map(|(name, id)| (name.to_owned(), id)));
        if let Some(expect) = expect {
            args.insert("expect".to_owned(), Value::from(expect.get()));
        }
        let sent = Client::new(program.transport).send(card, &command, &key, expect);
        let next = vec![show(card)];
        called(entry, card, sent, args, next, entry.again(&given))
    }
}

/// The codes of the refusals whose fix sends the caller to the card, to read what it holds or how it stands before it sends anything more: no repeat mends one of them. The server's fix of each names the card view, and no other code's does, which the program's test of what it offers holds.
const LOOKS: &[Code] = &[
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

/// Returns the envelope of `command`, which ran with `args` and called the server for `card`, named by its id or its key, as the server answered it: `result`, with `next`; or the refusal whole, as the server wrote it, with `card show` of the card and then `describe` after it where its code is one of [`LOOKS`], and else with what [`offered`] offers, `again`, the same line, among it. A refusal made before any call is a part's, which [`Refused::envelope`](crate::Refused::envelope) answers, or one of [`Unsent`].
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
                looking(card)
            } else {
                offered(&refusal, Some(again))
            };
            Envelope::passed(&line, refusal, fix, next).with_args(args)
        }
    }
}

/// Returns what a refusal whose fix sends its caller to `card` offers to run next, whether the server refused or the line did not read: `card show` of it, and then `describe`.
fn looking(card: &str) -> Vec<NextAction> {
    vec![show(card), describe()]
}

/// Returns `card show` of `card`, as a next action.
pub(crate) fn show(card: &str) -> NextAction {
    NextAction::literal(&CARD_SHOW.with(&[card]), CARD_SHOW.says)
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
            &format!("{} <role>", CARD_MOVE.with(&[card])),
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
    let line = CARD_LINK.with(&[card, "--kind", "pull", "--address"]);
    NextAction {
        params: Some(BTreeMap::from([("address".to_owned(), address)])),
        ..NextAction::literal(&format!("{line} <address>"), CARD_LINK.says)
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
