// SPDX-License-Identifier: Apache-2.0
//! The policy as one value, read from its files' texts, and the files that it is read from.
//!
//! The reading refuses what the shape of one file shows to be wrong: a file that is missing or is none of the policy's, and a text that is no TOML of its file's shape. It judges nothing across the entries of a file, nor across files: whether two boards or two people are one, what needs a second file, and what a value means are each the check of the context that owns its words.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::Refusal;
use crate::policy::problems::bad_policy;
use crate::policy::{Boards, Location, People, Problem, Tags};
use crate::sample::Sample;

/// A file of the policy, by its name, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
pub enum PolicyFile {
    /// The boards.
    #[serde(rename = "board.toml")]
    Board,
    /// The people, the working week and the reminders.
    #[serde(rename = "people.toml")]
    People,
    /// The declared tags.
    #[serde(rename = "tags.toml")]
    Tags,
}

impl PolicyFile {
    /// Every file of the policy, in the order in which it is read.
    pub const ALL: [Self; 3] = [Self::Board, Self::People, Self::Tags];

    /// Returns the file's name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Board => "board.toml",
            Self::People => "people.toml",
            Self::Tags => "tags.toml",
        }
    }
}

/// The whole policy, as its files are read: a value of each file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy {
    /// What `board.toml` says.
    pub boards: Boards,
    /// What `people.toml` says.
    pub people: People,
    /// What `tags.toml` says.
    pub tags: Tags,
}

/// What is wrong with the files: one problem at least, the first and the rest.
type Wrong = (Problem, Vec<Problem>);

impl Policy {
    /// Reads the policy from `files`, each file's text under its name.
    ///
    /// # Errors
    ///
    /// Refuses the policy with `bad_policy`, saying each problem, where a file of [`PolicyFile::ALL`] is missing, a name is none of them, or a text is no TOML of its file's shape.
    pub fn read(files: &BTreeMap<String, String>) -> Result<Self, Box<Refusal>> {
        let read = all(
            one(files, PolicyFile::Board),
            one(files, PolicyFile::People),
            one(files, PolicyFile::Tags),
        );
        let names: Vec<String> = PolicyFile::ALL
            .iter()
            .map(|file| format!("`{}`", file.name()))
            .collect();
        let listed = match names.split_last() {
            Some((last, [])) => last.clone(),
            Some((last, before)) => format!("{} and {last}", before.join(", ")),
            None => String::new(),
        };
        let unknown: Vec<Problem> = files
            .keys()
            .filter(|name| PolicyFile::ALL.iter().all(|file| file.name() != *name))
            .map(|name| {
                let message =
                    format!("No file of the policy has this name: its files are {listed}.");
                Problem::new(name, Location::Whole, &message)
            })
            .collect();
        match read {
            Ok((boards, people, tags)) => match unknown.split_first() {
                None => Ok(Self {
                    boards,
                    people,
                    tags,
                }),
                Some((first, rest)) => Err(Box::new(bad_policy(first, rest))),
            },
            Err((first, rest)) => Err(Box::new(bad_policy(&first, &[rest, unknown].concat()))),
        }
    }
}

/// Returns the three files as read, or the problem of each that is wrong, in their order.
fn all<A, B, C>(
    first: Result<A, Problem>,
    second: Result<B, Problem>,
    third: Result<C, Problem>,
) -> Result<(A, B, C), Wrong> {
    match (first, second, third) {
        (Ok(first), Ok(second), Ok(third)) => Ok((first, second, third)),
        (Err(wrong), second, third) => Err((
            wrong,
            [second.err(), third.err()].into_iter().flatten().collect(),
        )),
        (Ok(_), Err(wrong), third) => Err((wrong, third.err().into_iter().collect())),
        (Ok(_), Ok(_), Err(wrong)) => Err((wrong, Vec::new())),
    }
}

/// Returns the file `file` of `files` read as a `T`, or the problem that says what is wrong with it.
fn one<T: DeserializeOwned>(
    files: &BTreeMap<String, String>,
    file: PolicyFile,
) -> Result<T, Problem> {
    let name = file.name();
    let Some(text) = files.get(name) else {
        return Err(Problem::new(
            name,
            Location::Whole,
            "The file is missing, and the policy needs it.",
        ));
    };
    toml::from_str::<T>(text).map_err(|error| {
        let location = error
            .span()
            .and_then(|span| Location::in_text(text, span.start))
            .unwrap_or(Location::Whole);
        Problem::new(name, location, &sentence(error.message()))
    })
}

/// Returns `said` as a sentence: its first letter a capital, and a full stop at its end.
fn sentence(said: &str) -> String {
    let said = said.trim();
    let mut letters = said.chars();
    let opened: String = letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    });
    if opened.ends_with('.') {
        opened
    } else {
        format!("{opened}.")
    }
}

impl Sample for Policy {
    /// Returns the policy whose files are the samples of each.
    fn samples() -> Vec<Self> {
        Boards::samples()
            .into_iter()
            .zip(People::samples())
            .zip(Tags::samples())
            .map(|((boards, people), tags)| Self {
                boards,
                people,
                tags,
            })
            .collect()
    }
}
