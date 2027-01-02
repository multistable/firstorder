// SPDX-License-Identifier: Apache-2.0
//! What `doctor` answers: each check that it made, with what it found, and when it looked.

use schemars::JsonSchema;
use serde::Serialize;

use crate::board::ActorId;
use crate::{NextAction, Sample, Time};

/// What `doctor` found: its result where nothing is at fault, and the `details` of its refusal where something is, or where a whole check read nothing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Doctor {
    /// When it looked, by the clock of the machine that ran it.
    pub at: Time,
    /// Each check that it made, in the order in which they are told. One that finds a fault keeps no other from being made, nor from being told.
    pub checks: Vec<DoctorCheck>,
}

/// One check that `doctor` made.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct DoctorCheck {
    /// Its name, which `--check` takes, from a set that may grow.
    pub name: String,
    /// What it found, a line for each thing.
    pub lines: Vec<DoctorLine>,
}

/// One thing that a check found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct DoctorLine {
    /// How it stands.
    pub level: LineLevel,
    /// What the line is about, by its address or its id; the check's own name where neither is known.
    pub about: String,
    /// What was found, in words.
    pub says: String,
    /// The command that mends it. Absent where the program has none that does.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "NextAction")]
    pub next: Option<NextAction>,
}

/// How a thing that was looked at stands, as `doctor` and `dev guards` each say it, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum LineLevel {
    /// It is as it should be.
    Ok,
    /// It works, and somebody should look at it.
    Warn,
    /// It is at fault.
    Fail,
    /// What decides it could not be read, or was not judged, which is no sign that all is well.
    NotKnown,
}

impl Sample for Doctor {
    /// Returns what it finds where nothing is at fault; and where nothing answers, so that nobody knows whom the credential is taken for.
    fn samples() -> Vec<Self> {
        let address = "http://127.0.0.1:7171".to_owned();
        let line = |level, about: &str, says: &str| DoctorLine {
            level,
            about: about.to_owned(),
            says: says.to_owned(),
            next: None,
        };
        let found = |server, credential| Self {
            at: Time::sample(),
            checks: [("server", server), ("credential", credential)]
                .map(|(name, line)| DoctorCheck {
                    name: name.to_owned(),
                    lines: vec![line],
                })
                .to_vec(),
        };
        let well = found(
            line(
                LineLevel::Ok,
                &address,
                "The server answers, and reaches its database.",
            ),
            line(
                LineLevel::Ok,
                &ActorId::numbered(3).to_string(),
                "You call as `Ada`, by a laptop's token, in `Acme`.",
            ),
        );
        let away = found(
            DoctorLine {
                next: Some(NextAction::literal(
                    "firstorder up",
                    "Bring the program up on this machine.",
                )),
                ..line(LineLevel::Fail, &address, "Nothing answers.")
            },
            line(
                LineLevel::NotKnown,
                "credential",
                "Credential could not be read. That is no sign that all is well.",
            ),
        );
        vec![well, away]
    }
}
