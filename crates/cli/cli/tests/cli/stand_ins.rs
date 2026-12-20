// SPDX-License-Identifier: Apache-2.0
//! The values that stand in for the program's when a test runs the commands, each written once.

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

/// Judgements that refuse nothing. No test of the command line reaches them: a policy is judged only once it is read from a folder, and these tests read no disk.
pub(crate) struct NoJudgements;

impl Judgements for NoJudgements {
    fn judge(&self, _: &Policy) -> Vec<Problem> {
        Vec::new()
    }
}
