// SPDX-License-Identifier: Apache-2.0
//! The values that stand in for the program's when a test runs the commands, each written once.

use std::ffi::OsString;

use client::{Call, Response, Stop, Transport};
use firstorder_cli::{
    DevRead, DoctorReplay, Judgements, Keys, Reading, Ruled, Rules, Serve, Serving, Unasked,
    Unserved,
};
use serde_json::Value;
use wire::board::{CardId, CommandKey, Replayed};
use wire::landing::{ForgeFailure, PullFound, PullRef};
use wire::policy::{Policy, Problem};
use wire::{Code, Outcome, Raised, Refusal, Saying, Served};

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

/// A server that serves nothing, with the value of `FIRSTORDER_DATABASE` that it is given, and whose reader finds in every text what `reading` says. No test of the command line reaches its `serve`: it is reached only once a policy is read from a folder, and these tests read no disk. Reached, it refuses with `bug`.
pub(crate) struct NoServer {
    /// The value of `FIRSTORDER_DATABASE`, where it is set.
    pub(crate) variable: Option<OsString>,
    /// What its reader finds in every text.
    pub(crate) reading: Reading,
}

impl Serve for NoServer {
    fn variable(&self) -> Option<OsString> {
        self.variable.clone()
    }

    fn read(&self, _: &str) -> Reading {
        self.reading.clone()
    }

    fn serve(
        &self,
        _: Serving,
        _: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<Served, Box<Unserved>> {
        Err(Box::new(Unserved {
            refusal: Refusal::new(Code::Bug, "No test of the command line serves."),
            fix: "Read the policy in a test of the built program.".to_owned(),
        }))
    }
}

/// A forge that no test of the command line asks but those of `dev read`, which give their own. Reached, it refuses with `bug`.
pub(crate) struct NoDevRead;

impl DevRead for NoDevRead {
    fn read(&self, _: &[PullRef]) -> Result<Vec<Result<PullFound, ForgeFailure>>, Box<Unasked>> {
        Err(Box::new(Unasked {
            refusal: Refusal::new(Code::Bug, "No test of the command line asks a forge."),
            fix: "Ask a stand-in forge of the test of `dev read`.".to_owned(),
        }))
    }
}

/// A server that no test of the command line calls but those of the card commands, which give their own. Called, it refuses with `bug`.
pub(crate) struct NoCalls;

impl Transport for NoCalls {
    fn call(&self, _: &Call<'_>) -> Result<Response, Box<Stop>> {
        Err(Box::new(Stop {
            refusal: Box::new(Refusal::new(
                Code::Bug,
                "No test of the command line calls a server.",
            )),
            fix: Some("Call a stand-in server of the tests of the card commands.".to_owned()),
        }))
    }
}

/// Keys that make `k1` each time.
pub(crate) struct OneKey;

impl Keys for OneKey {
    fn fresh(&self) -> Result<CommandKey, Box<Stop>> {
        Ok("k1".parse().unwrap())
    }
}

/// A replay that no test of the command line reaches but those of `doctor --replay`, which give their own. Reached, it refuses with `bug`.
pub(crate) struct NoReplay;

impl DoctorReplay for NoReplay {
    fn replay(&self, _: &str) -> Result<(Replayed, Vec<CardId>), Box<Unserved>> {
        Err(Box::new(Unserved {
            refusal: Refusal::new(Code::Bug, "No test of the command line replays."),
            fix: "Replay with a stand-in of the test of `doctor --replay`.".to_owned(),
        }))
    }
}
