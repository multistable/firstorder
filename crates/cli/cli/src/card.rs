// SPDX-License-Identifier: Apache-2.0
//! What the four card commands share: the key that each run makes or is given, the revision of its card that `card move` and `card link` may expect, the answer of a call, whole whether the server did what was asked or refused it, and what each offers to run next.
//!
//! Each leaf knows no server: the program hands it the transport that carries its calls, and the keys that it makes, as values.

pub(crate) mod create;
pub(crate) mod link;
pub(crate) mod moves;
pub(crate) mod show;

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use client::Stop;
use serde_json::{Map, Value};
use wire::board::{CommandKey, Role};
use wire::{Envelope, NextAction, Param, Refusal};

use crate::Refused;
use crate::commands::{CARD_LINK, CARD_MOVE, CARD_SHOW, DESCRIBE};
use crate::shell::quoted;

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
pub(crate) fn expect(given: Option<&str>) -> Result<Option<NonZeroU32>, Box<Refused>> {
    let Some(given) = given else {
        return Ok(None);
    };
    wire::endpoints::revision(given)
        .map(Some)
        .ok_or_else(|| {
            refusing(EXPECT)(Refusal::new(
                wire::Code::Usage,
                &format!("The value of `--expect`, `{given}`, is no revision: a revision is a whole number from 1."),
            ))
        })
}

/// Returns the envelope of `command`, which ran with `args`, as the server answered it: `result`, with `next`; or the refusal whole, with `again`, the same line, first where running it again may mend it, and then `describe`.
pub(crate) fn answered<R>(
    command: &str,
    result: Result<R, Box<Stop>>,
    args: Map<String, Value>,
    next: Vec<NextAction>,
    again: NextAction,
) -> Envelope<R> {
    match result {
        Ok(result) => Envelope::answered(command, result, next).with_args(args),
        Err(stop) => {
            let Stop { refusal, fix } = *stop;
            let next = if refusal.retryable() {
                vec![again, describe()]
            } else {
                vec![describe()]
            };
            Envelope::passed(command, refusal, fix, next).with_args(args)
        }
    }
}

/// Returns the envelope of `command`, which ran with `args`, refused before any call by what the command line read of its words or what a part answered, `refused`: as a refusal of the server's is, with `describe` to run next. The same line is not offered: no refusal made before a call is of the class that a repeat may mend. It is the one place where the command line's refusal becomes the stop that the card commands answer with.
pub(crate) fn unmade<R>(
    command: &str,
    refused: Box<Refused>,
    args: Map<String, Value>,
) -> Envelope<R> {
    let Stop { refusal, fix } = Stop::from(*refused);
    Envelope::passed(command, refusal, fix, vec![describe()]).with_args(args)
}

/// Returns the refusal of `command` whose words do not read, `usage`, with `message` and `fix`, and `describe` to run next.
pub(crate) fn unread<R>(command: &str, message: &str, fix: &str) -> Envelope<R> {
    Envelope::refused(
        command,
        Refusal::new(wire::Code::Usage, message),
        fix,
        vec![describe()],
    )
}

/// Returns `describe`, as a next action.
pub(crate) fn describe() -> NextAction {
    NextAction::literal(&format!("firstorder {}", DESCRIBE.words), DESCRIBE.says)
}

/// Returns `card show` of `card`, as a next action.
pub(crate) fn show(card: &str) -> NextAction {
    NextAction::literal(
        &format!("firstorder {} {}", CARD_SHOW.words, quoted(card)),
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
            &format!("firstorder {} {} <role>", CARD_MOVE.words, quoted(card)),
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
                "firstorder {} {} --kind pull --address <address>",
                CARD_LINK.words,
                quoted(card)
            ),
            CARD_LINK.says,
        )
    }
}

/// Returns each role's name, as the published language writes it, in the order of the board's columns.
pub(crate) fn roles() -> Vec<String> {
    Role::ALL.iter().copied().map(role).collect()
}

/// Returns the name of `role`, as the published language writes it.
pub(crate) fn role(role: Role) -> String {
    match serde_json::to_value(role) {
        Ok(Value::String(name)) => name,
        Ok(_) | Err(_) => format!("{role:?}"),
    }
}
