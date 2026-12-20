// SPDX-License-Identifier: Apache-2.0
//! The values that stand in for the program's when a test runs the commands, each written once.

use std::cell::Cell;

use firstorder_cli::{Judgements, Ruled, Rules};
use serde_json::Value;
use wire::policy::{Policy, Problem};
use wire::{Outcome, Raised};

/// Rules that know no rule.
pub(crate) struct NoRules;

impl Rules for NoRules {
    fn answer(&self, _: &str, _: &Value) -> Ruled {
        Ruled::NoSuchRule
    }
}

/// Rules that stand in for the program's: `echo` answers its case's `value`, `refuses` raises, and no other rule exists.
pub(crate) struct EchoRules;

impl Rules for EchoRules {
    fn answer(&self, rule: &str, case: &Value) -> Ruled {
        match rule {
            "echo" => case.get("value").map_or_else(
                || Ruled::Unreadable("gives no value.".to_owned()),
                |value| Ruled::Outcome(Outcome::Ok(value.clone())),
            ),
            "refuses" => Ruled::Outcome(Outcome::Raised(Raised {
                error: "Refused".to_owned(),
                message: "no".to_owned(),
            })),
            _ => Ruled::NoSuchRule,
        }
    }
}

/// Judgements that refuse nothing, and keep how many policies they were asked to judge.
#[derive(Default)]
pub(crate) struct NoJudgements {
    /// How many policies they were asked to judge.
    pub(crate) asked: Cell<usize>,
}

impl Judgements for NoJudgements {
    fn judge(&self, _: &Policy) -> Vec<Problem> {
        self.asked.set(self.asked.get().saturating_add(1));
        Vec::new()
    }
}
