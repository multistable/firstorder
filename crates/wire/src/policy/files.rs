// SPDX-License-Identifier: Apache-2.0
//! The policy as one value, read from its files' texts, and the files that it is read from.
//!
//! The reading refuses what the shape of one file shows to be wrong: a file that is missing or is none of the policy's, and a text that is no TOML of its file's shape. The first three files are required; every file after them may be absent, and its absence says what its own type's default says, so that a file that the policy comes to hold refuses no folder for want of it. Of the entries of a file it judges one thing together, that no person's address is listed twice, so that whoever is handed a policy finds each person in it once. All else across the entries of a file, or across files, is the check of the context that owns its words: whether two boards are one, what needs a second file, and what a value means.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::object::SettingsSpec;
use crate::policy::problems::bad_policy;
use crate::policy::{Boards, Kinds, Limits, People, Repositories, Tags};
use crate::sample::Sample;
use crate::{Location, Problem, Refusal};

/// A file of the policy, by its name, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
pub enum PolicyFile {
    /// The boards.
    #[serde(rename = "board.toml")]
    Board,
    /// The people.
    #[serde(rename = "people.toml")]
    People,
    /// The declared tags.
    #[serde(rename = "tags.toml")]
    Tags,
    /// The repositories that a change may touch, in their order. It may be absent, and then names none.
    #[serde(rename = "repositories.toml")]
    Repositories,
    /// The policy's limits, which no program obeys yet. It may be absent, and then each limit is its default.
    #[serde(rename = "limits.toml")]
    Limits,
    /// The organisation's settings, which no program obeys yet. It may be absent, and so may each setting, and then the program's own value holds.
    #[serde(rename = "settings.toml")]
    Settings,
    /// What each kind of session may read. It may be absent, and so may each kind, and then the program's own value holds.
    #[serde(rename = "kinds.toml")]
    Kinds,
}

impl PolicyFile {
    /// Every file of the policy, in the order in which it is read.
    pub const ALL: &[Self] = &[
        Self::Board,
        Self::People,
        Self::Tags,
        Self::Repositories,
        Self::Limits,
        Self::Settings,
        Self::Kinds,
    ];

    /// Returns the file's name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Board => "board.toml",
            Self::People => "people.toml",
            Self::Tags => "tags.toml",
            Self::Repositories => "repositories.toml",
            Self::Limits => "limits.toml",
            Self::Settings => "settings.toml",
            Self::Kinds => "kinds.toml",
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
    /// What `limits.toml` says; each limit its default where the file is absent.
    pub limits: Limits,
    /// What `settings.toml` says, and none of what it leaves out: nothing where the file is absent.
    pub settings: SettingsSpec,
    /// What `kinds.toml` says; of each kind, the program's own where the file is absent.
    pub kinds: Kinds,
}

/// What is wrong with the files: one problem at least, the first and the rest.
type Wrong = (Problem, Vec<Problem>);

impl Policy {
    /// Reads the policy from `files`, each file's text under its name.
    ///
    /// # Errors
    ///
    /// Refuses the policy with `bad_policy`, saying each problem, where one of the three required files of [`PolicyFile::ALL`] is missing, a name is none of them, a text is no TOML of its file's shape, or `people.toml` lists one address twice, in any case of its letters `A` to `Z`.
    pub fn read(files: &BTreeMap<String, String>) -> Result<Self, Box<Refusal>> {
        let read = one(files, PolicyFile::Board).map_err(|wrong| (wrong, Vec::new()));
        let people = one(files, PolicyFile::People).and_then(People::each_once);
        let read = and(read, people);
        let read = and(read, one(files, PolicyFile::Tags));
        let read = and(read, maybe(files, PolicyFile::Repositories));
        let read = and(read, maybe(files, PolicyFile::Limits));
        let read = and(read, maybe(files, PolicyFile::Settings));
        let read = and(read, maybe(files, PolicyFile::Kinds));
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
            Ok(((((((boards, people), tags), repositories), limits), settings), kinds)) => {
                match unknown.split_first() {
                    None => Ok(Self {
                        boards,
                        people,
                        tags,
                        repositories,
                        limits,
                        settings,
                        kinds,
                    }),
                    Some((first, rest)) => Err(Box::new(bad_policy(first, rest))),
                }
            }
            Err((first, rest)) => Err(Box::new(bad_policy(&first, &[rest, unknown].concat()))),
        }
    }
}

/// Returns what was read of the files `before` beside the file after them, `next`, or the problem of each that is wrong, in their order.
fn and<A, B>(before: Result<A, Wrong>, next: Result<B, Problem>) -> Result<(A, B), Wrong> {
    match (before, next) {
        (Ok(before), Ok(next)) => Ok((before, next)),
        (Ok(_), Err(wrong)) => Err((wrong, Vec::new())),
        (Err(wrong), Ok(_)) => Err(wrong),
        (Err((first, mut rest)), Err(wrong)) => {
            rest.push(wrong);
            Err((first, rest))
        }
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
    toml::from_str::<T>(text).map_err(|error| Problem {
        file: Some(name.to_owned()),
        ..Problem::of_toml(text, &error)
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

impl Sample for Policy {
    /// Returns the policy whose files are the samples of each.
    fn samples() -> Vec<Self> {
        Boards::samples()
            .into_iter()
            .zip(People::samples())
            .zip(Tags::samples())
            .zip(Repositories::samples())
            .zip(Limits::samples())
            .zip(SettingsSpec::samples())
            .zip(Kinds::samples())
            .map(
                |((((((boards, people), tags), repositories), limits), settings), kinds)| Self {
                    boards,
                    people,
                    tags,
                    repositories,
                    limits,
                    settings,
                    kinds,
                },
            )
            .collect()
    }
}
