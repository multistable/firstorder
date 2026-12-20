// SPDX-License-Identifier: Apache-2.0
//! The policy as one value, read from its files' texts, and the files that it is read from.
//!
//! The reading refuses what the shape of one file shows to be wrong: a file that is missing or is none of the policy's, and a text that is no TOML of its file's shape. The first three files are required; every file after them may be absent, and its absence says what its own type's default says, so that a folder that an older program took is taken still. It judges nothing across the entries of a file, nor across files: whether two boards or two people are one, what needs a second file, and what a value means are each the check of the context that owns its words.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::Refusal;
use crate::policy::problems::bad_policy;
use crate::policy::{Boards, Location, People, Problem, Repositories, Tags};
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
    /// The repositories that a change may touch, in their order. It may be absent, and then names none.
    #[serde(rename = "repositories.toml")]
    Repositories,
}

impl PolicyFile {
    /// Every file of the policy, in the order in which it is read.
    pub const ALL: [Self; 4] = [Self::Board, Self::People, Self::Tags, Self::Repositories];

    /// Returns the file's name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Board => "board.toml",
            Self::People => "people.toml",
            Self::Tags => "tags.toml",
            Self::Repositories => "repositories.toml",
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
    /// What `repositories.toml` says; no repository where the file is absent.
    pub repositories: Repositories,
}

/// What is wrong with the files: one problem at least, the first and the rest.
type Wrong = (Problem, Vec<Problem>);

impl Policy {
    /// Reads the policy from `files`, each file's text under its name.
    ///
    /// # Errors
    ///
    /// Refuses the policy with `bad_policy`, saying each problem, where one of the three required files of [`PolicyFile::ALL`] is missing, a name is none of them, or a text is no TOML of its file's shape.
    pub fn read(files: &BTreeMap<String, String>) -> Result<Self, Box<Refusal>> {
        let read = all(
            one(files, PolicyFile::Board),
            one(files, PolicyFile::People),
            one(files, PolicyFile::Tags),
            maybe(files, PolicyFile::Repositories),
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
            Ok((boards, people, tags, repositories)) => match unknown.split_first() {
                None => Ok(Self {
                    boards,
                    people,
                    tags,
                    repositories,
                }),
                Some((first, rest)) => Err(Box::new(bad_policy(first, rest))),
            },
            Err((first, rest)) => Err(Box::new(bad_policy(&first, &[rest, unknown].concat()))),
        }
    }
}

/// Returns the four files as read, or the problem of each that is wrong, in their order.
fn all<A, B, C, D>(
    first: Result<A, Problem>,
    second: Result<B, Problem>,
    third: Result<C, Problem>,
    fourth: Result<D, Problem>,
) -> Result<(A, B, C, D), Wrong> {
    match (first, second, third, fourth) {
        (Ok(first), Ok(second), Ok(third), Ok(fourth)) => Ok((first, second, third, fourth)),
        (Err(wrong), second, third, fourth) => Err((
            wrong,
            [second.err(), third.err(), fourth.err()]
                .into_iter()
                .flatten()
                .collect(),
        )),
        (Ok(_), Err(wrong), third, fourth) => Err((
            wrong,
            [third.err(), fourth.err()].into_iter().flatten().collect(),
        )),
        (Ok(_), Ok(_), Err(wrong), fourth) => Err((wrong, fourth.err().into_iter().collect())),
        (Ok(_), Ok(_), Ok(_), Err(wrong)) => Err((wrong, Vec::new())),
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

/// Returns the file `file` of `files` read as a `T`, as [`one`] does; or `T`'s default where `files` holds no such file, since such a file may be absent.
fn maybe<T: DeserializeOwned + Default>(
    files: &BTreeMap<String, String>,
    file: PolicyFile,
) -> Result<T, Problem> {
    if files.contains_key(file.name()) {
        one(files, file)
    } else {
        Ok(T::default())
    }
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
            .zip(Repositories::samples())
            .map(|(((boards, people), tags), repositories)| Self {
                boards,
                people,
                tags,
                repositories,
            })
            .collect()
    }
}
