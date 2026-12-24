// SPDX-License-Identifier: Apache-2.0
//! The values that stand in for the program's parts when a test runs the commands, each written once, and the program made of them, which a test gives the parts that it asks in place of. The crate hands them up under the feature `testing`, for its own tests and the host's.

use std::ffi::OsString;

use client::{Call, Response, Stop, Transport};
use serde_json::Value;
use wire::board::{CardId, CommandKey, Replayed};
use wire::landing::{ForgeFailure, PullFound, PullRef};
use wire::policy::{Policy, Problem};
use wire::{Code, Refusal, Saying, Served};

use crate::{
    Database, DevRead, DoctorReplay, Judgements, Keys, Program, Reading, Refused, Ruled, Rules,
    Serve, Serving,
};

/// Rules that know no rule.
pub struct NoRules;

impl Rules for NoRules {
    fn answer(&self, _: &str, _: &Value) -> Ruled {
        Ruled::NoSuchRule
    }
}

/// Judgements that refuse nothing. No test of the command line reaches them: a policy is judged only once it is read from a folder, and these tests read no disk.
pub struct NoJudgements;

impl Judgements for NoJudgements {
    fn judge(&self, _: &Policy) -> Vec<Problem> {
        Vec::new()
    }
}

/// A database that `FIRSTORDER_DATABASE` names with the value that it is given, and whose reader finds in every text what `reading` says.
pub struct Addresses {
    /// The value of `FIRSTORDER_DATABASE`, where it is set.
    pub variable: Option<OsString>,
    /// What its reader finds in every text.
    pub reading: Reading,
}

impl Database for Addresses {
    fn variable(&self) -> Option<OsString> {
        self.variable.clone()
    }

    fn read(&self, _: &str) -> Reading {
        self.reading.clone()
    }
}

/// No database named, and every text read as an address.
static UNNAMED: Addresses = Addresses {
    variable: None,
    reading: Reading::Address,
};

/// A server that serves nothing. No test of the command line reaches it: it is reached only once a policy is read from a folder, and these tests read no disk. Reached, it refuses with `bug`.
pub struct NoServer;

impl Serve for NoServer {
    fn serve(
        &self,
        _: Serving,
        _: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<Served, Box<Refused>> {
        Err(Box::new(Refused {
            refusal: Refusal::new(Code::Bug, "No test of the command line serves."),
            fix: "Read the policy in a test of the built program.".to_owned(),
        }))
    }
}

/// A forge that no test of the command line asks but those of `dev read`, which give their own. Reached, it refuses with `bug`.
pub struct NoDevRead;

impl DevRead for NoDevRead {
    fn read(&self, _: &[PullRef]) -> Result<Vec<Result<PullFound, ForgeFailure>>, Box<Refused>> {
        Err(Box::new(Refused {
            refusal: Refusal::new(Code::Bug, "No test of the command line asks a forge."),
            fix: "Ask a stand-in forge of the test of `dev read`.".to_owned(),
        }))
    }
}

/// A server that no test of the command line calls but those of the card commands, which give their own. Called, it refuses with `bug`.
pub struct NoCalls;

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
pub struct OneKey;

impl Keys for OneKey {
    fn fresh(&self) -> Result<CommandKey, Box<Refused>> {
        "k1".parse().map_err(|refusal| {
            Box::new(Refused {
                refusal,
                fix: "Make the stand-in's key one that reads as a key.".to_owned(),
            })
        })
    }
}

/// A replay that no test of the command line reaches but those of `doctor --replay`, which give their own. Reached, it refuses with `bug`.
pub struct NoReplay;

impl DoctorReplay for NoReplay {
    fn replay(&self, _: &str) -> Result<(Replayed, Vec<CardId>), Box<Refused>> {
        Err(Box::new(Refused {
            refusal: Refusal::new(Code::Bug, "No test of the command line replays."),
            fix: "Replay with a stand-in of the test of `doctor --replay`.".to_owned(),
        }))
    }
}

/// Returns the program of version `1.2.3` made of the stand-ins above, with no database named and every text read as an address, and keys that make `k1`. A test gives the parts that it asks in place of these, as `Program { transport: &server, ..program() }`, so that a part that enters `Program` enters here alone.
#[must_use]
pub fn program() -> Program<'static> {
    Program {
        version: "1.2.3",
        rules: &NoRules,
        judgements: &NoJudgements,
        database: &UNNAMED,
        serve: &NoServer,
        dev_read: &NoDevRead,
        doctor_replay: &NoReplay,
        transport: &NoCalls,
        keys: &OneKey,
    }
}
