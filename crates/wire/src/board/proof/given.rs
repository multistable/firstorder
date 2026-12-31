// SPDX-License-Identifier: Apache-2.0
//! A card's proof: what whoever changed code says that they ran on it, one entry for each repository, and the event and the command that give one.
//!
//! It may grow. What only adds to a run, as how long it took, may come as an optional field, which a program that does not know it reads past. What narrows one, as a part of it that did not run, is a case of [`ProofSaid`] or an end of its own, which such a program refuses of a command and keeps of a line, and never tells as a run that passed.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::landing::{Commit, RepositoryName};
use crate::open::another_field;
use crate::sample::Sample;
use crate::{Grows, Open};

/// The word that names a card's proof, which no check takes as its name, so that a check's state is never read as what ran.
pub const PROOF: &str = "proof";

/// What `proof` takes: what whoever gives it says ran on the card's change, one entry for each repository that it names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Proof {
    /// One entry for each repository, and one at the least.
    pub entries: Vec<ProofEntry>,
}

/// What a proof says of one repository, as `proof` takes it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ProofEntry {
    /// The repository.
    pub repository: RepositoryName,
    /// What is said of it: that something ran, or that nothing did.
    pub said: ProofSaid,
}

/// The payload of `proof.given`: what whoever gave it says ran on the card's change, one entry for each repository that it names. It takes the place of the proof before it, whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ProofGiven {
    /// One entry for each repository that it names, in the order given.
    pub entries: Vec<EntryGiven>,
}

/// What a proof says of one repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EntryGiven {
    /// The repository.
    pub repository: RepositoryName,
    /// What is said of it: that something ran, or that nothing did.
    pub said: Open<ProofSaid>,
}

impl From<ProofEntry> for EntryGiven {
    fn from(ProofEntry { repository, said }: ProofEntry) -> Self {
        Self {
            repository,
            said: Open::Known(said),
        }
    }
}

/// What a proof says of a repository, from a set that may grow, written as one field named for the case.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(transform = crate::open::open_keyed)]
pub enum ProofSaid {
    /// Something ran, on one commit.
    Ran(Ran),
    /// Nothing ran, for a reason.
    NotRun(NotRun),
}

/// What a proof says, that this program cannot read, is a case that it does not know where it is one field whose name is none of those that it knows, or a run of which it knows all but how it ended.
impl Grows for ProofSaid {
    fn another(value: &Value) -> bool {
        ["ran", "not_run"]
            .iter()
            .all(|known| another_field(value, known))
            || ended_otherwise(value)
    }
}

/// Returns whether `value` is a run that this program reads but for how it ended, a text that it does not know.
fn ended_otherwise(value: &Value) -> bool {
    let mut read = value.clone();
    match read.pointer_mut("/ran/ended") {
        Some(ended) if ended.is_string() => *ended = "passed".into(),
        Some(_) | None => return false,
    }
    ProofSaid::deserialize(read).is_ok()
}

/// A run, in one repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Ran {
    /// The commit that it ran on.
    pub commit: Commit,
    /// The command that ran, as it was given.
    pub command: String,
    /// How it ended.
    pub ended: Ended,
}

/// How a run ended, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Ended {
    /// It passed.
    Passed,
    /// It failed.
    Failed,
}

impl Grows for Ended {}

/// Why nothing ran, in one repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NotRun {
    /// Why nothing ran, in words.
    pub reason: String,
    /// The commit on which nothing ran. Absent where there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<Commit>,
}

impl Sample for Proof {
    /// Returns a proof of two repositories, one of which has a run that passed and one of which has none at a commit; a run that failed; and one repository with no run and no commit.
    fn samples() -> Vec<Self> {
        let commit = || Commit::named("4b825dc642cb6eb9a060e54bf8d69288fbee4904");
        let entry = |repository: &str, said| ProofEntry {
            repository: RepositoryName::named(repository),
            said,
        };
        let ran = |ended| {
            ProofSaid::Ran(Ran {
                commit: commit(),
                command: "cargo xtask verify".to_owned(),
                ended,
            })
        };
        let not_run = |reason: &str, commit| {
            ProofSaid::NotRun(NotRun {
                reason: reason.to_owned(),
                commit,
            })
        };
        let site = "multistable/site";
        let firstorder = "multistable/firstorder";
        [
            vec![
                entry(firstorder, ran(Ended::Passed)),
                entry(site, not_run("It changes words alone.", Some(commit()))),
            ],
            vec![entry(firstorder, ran(Ended::Failed))],
            vec![entry(site, not_run("Its change is not made yet.", None))],
        ]
        .into_iter()
        .map(|entries| Self { entries })
        .collect()
    }
}

impl Sample for ProofGiven {
    /// Returns what is written of each sample of what `proof` takes.
    fn samples() -> Vec<Self> {
        Proof::samples()
            .into_iter()
            .map(|Proof { entries }| Self {
                entries: entries.into_iter().map(EntryGiven::from).collect(),
            })
            .collect()
    }
}
