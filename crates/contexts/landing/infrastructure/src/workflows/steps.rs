// SPDX-License-Identifier: Apache-2.0
//! The steps of a job, read for the code that they check out. What they read of secrets is found with the rest of the job's text.

use landing_domain::workflows::Checkout;
use serde_json::{Map, Value};

use super::{Unreadable, each_of, expressions};

/// The action that checks a repository's code out: its owner, and its name there.
const CHECKOUT: [&str; 2] = ["actions", "checkout"];

/// The inputs of the checkout that say which code it takes, in capitals, since GitHub hands an input to its action so.
const CODE: [&str; 2] = ["REF", "REPOSITORY"];

/// The keys that a step may have, whichever kind of step it is.
const KEYS: [&str; 16] = [
    "name",
    "id",
    "if",
    "run",
    "working-directory",
    "shell",
    "uses",
    "with",
    "env",
    "continue-on-error",
    "timeout-minutes",
    "background",
    "wait",
    "wait-all",
    "cancel",
    "parallel",
];

/// What is said of steps that are not of a form that the program reads.
const MISSHAPEN: Unreadable = Unreadable::Misshapen("jobs.<job>.steps");

/// Returns what the steps that `said` lists check out, those that one of them lists to run at once among them.
///
/// # Errors
///
/// [`Unreadable::Misshapen`] where it is no list of steps, or where one is of a form that the program does not read.
pub(super) fn checkout(said: &Value) -> Result<Checkout, Unreadable> {
    let mut found = Checkout::NotPull;
    for said in said.as_array().ok_or(MISSHAPEN)? {
        found = weightier(found, step(said)?);
    }
    Ok(found)
}

/// Returns what the step of which the workflow says `said` checks out.
fn step(said: &Value) -> Result<Checkout, Unreadable> {
    let fields = said
        .as_object()
        .filter(|fields| each_of(fields, &KEYS))
        .ok_or(MISSHAPEN)?;
    let at_once = fields
        .get("parallel")
        .map_or(Ok(Checkout::NotPull), checkout)?;
    let action = match fields.get("uses") {
        None => None,
        Some(action) => Some(action.as_str().ok_or(MISSHAPEN)?),
    };
    let inputs = match fields.get("with") {
        None => None,
        Some(inputs) => Some(inputs.as_object().ok_or(MISSHAPEN)?),
    };
    match inputs {
        Some(inputs) if action.is_some_and(checks_out) => Ok(weightier(at_once, named(inputs)?)),
        Some(_) | None => Ok(at_once),
    }
}

/// Returns whether `action` names the checkout, as GitHub's runner reads an action's name: one `@` stands before its version, and of what stands before that, parted by `/` or by `\`, the first two parts that are not empty name the action, in any case of their letters. Whatever follows them is a folder in it.
fn checks_out(action: &str) -> bool {
    let Some((name, version)) = action.split_once('@') else {
        return false;
    };
    let mut parts = name.split(['/', '\\']).filter(|part| !part.is_empty());
    !version.contains('@')
        && CHECKOUT.iter().all(|own| {
            parts
                .next()
                .is_some_and(|part| part.eq_ignore_ascii_case(own))
        })
}

/// Returns whose code a checkout takes whose inputs are `inputs`. One of a name that an expression gives may be any input.
fn named(inputs: &Map<String, Value>) -> Result<Checkout, Unreadable> {
    let mut found = Checkout::NotPull;
    for (name, value) in inputs {
        let one = if expressions::holds_one(name) {
            Checkout::WorkedOut
        } else if CODE.contains(&name.to_uppercase().as_str()) {
            match value {
                Value::String(text) => expressions::checkout(text),
                Value::Null | Value::Bool(_) | Value::Number(_) => Checkout::NotPull,
                Value::Array(_) | Value::Object(_) => return Err(MISSHAPEN),
            }
        } else {
            Checkout::NotPull
        };
        found = weightier(found, one);
    }
    Ok(found)
}

/// Returns which of `one` and `other` a job is said to check out where it does both: a pull request's code before code that is worked out, and that before any other.
const fn weightier(one: Checkout, other: Checkout) -> Checkout {
    match one {
        Checkout::Pull => Checkout::Pull,
        Checkout::WorkedOut => match other {
            Checkout::Pull => Checkout::Pull,
            Checkout::WorkedOut | Checkout::NotPull => Checkout::WorkedOut,
        },
        Checkout::NotPull => other,
    }
}
