// SPDX-License-Identifier: Apache-2.0
//! What `dev guards` answers: what guards each repository that it was asked of, a line for each thing, and when it looked.

use schemars::JsonSchema;
use serde::Serialize;

use crate::landing::RepositoryName;
use crate::{LineLevel, Sample, Time};

/// What guards each repository that was asked of: the result where one of them was read at least, and the `details` of the refusal where none was.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Guards {
    /// When it looked, by the clock of the machine that ran it.
    pub at: Time,
    /// Each repository, in the order asked. One that was not read keeps no other from being told.
    pub repositories: Vec<RepositoryGuards>,
}

/// What guards one repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct RepositoryGuards {
    /// The repository, as it was asked of.
    pub repository: RepositoryName,
    /// What was found, a line for each thing, one at least: those of its default branch, and then those of its workflows.
    pub lines: Vec<GuardLine>,
}

/// One thing that was found of a repository's guards.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct GuardLine {
    /// How it stands.
    pub level: LineLevel,
    /// What was found, in words.
    pub says: String,
    /// What to change where something is to be changed, or what to look at by hand where it could not be read, in words. Absent where there is neither.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "String")]
    pub mend: Option<String>,
}

impl Sample for Guards {
    /// Returns what is found of two repositories, one that an agent can push to, of whose workflows nothing was read, and one that is well.
    fn samples() -> Vec<Self> {
        let line = |level, says: &str, mend: Option<&str>| GuardLine {
            level,
            says: says.to_owned(),
            mend: mend.map(str::to_owned),
        };
        let of = |repository: &str, lines| RepositoryGuards {
            repository: RepositoryName::named(repository),
            lines,
        };
        vec![Self {
            at: Time::sample(),
            repositories: vec![
                of(
                    "acme/core",
                    vec![
                        line(
                            LineLevel::Warn,
                            "No rule of `main` asks for a pull request.",
                            Some("In a ruleset of `main`, ask for a pull request."),
                        ),
                        line(
                            LineLevel::NotKnown,
                            "The workflows of `acme/core` are not known.",
                            Some("Look at them by hand."),
                        ),
                    ],
                ),
                of(
                    "acme/site",
                    vec![line(
                        LineLevel::Ok,
                        "`main` of `acme/site` takes changes by pull request alone.",
                        None,
                    )],
                ),
            ],
        }]
    }
}
