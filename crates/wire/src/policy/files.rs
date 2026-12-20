// SPDX-License-Identifier: Apache-2.0
//! The policy as one value, read from its files' texts, and the files that it is read from.
//!
//! The reading refuses what one file shows to be wrong on its own: a file that is missing or is none of the policy's, a text that is no TOML of its file's shape, and a name that a file gives twice where it names one thing. What needs a second file, or the meaning of a value, is the check of the context that judges it.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::Refusal;
use crate::policy::places::bad_policy;
use crate::policy::{Board, Boards, Identity, People, Person, Place, Tags, Where};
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

/// What is wrong with a file: one place at least, the first and the rest.
type Wrong = (Place, Vec<Place>);

impl Policy {
    /// Reads the policy from `files`, each file's text under its name.
    ///
    /// # Errors
    ///
    /// Refuses the policy with `bad_policy`, saying each place, where a file of [`PolicyFile::ALL`] is missing, a name is none of them, a text is no TOML of its file's shape, two boards have one id or one prefix, or two people have one email address or one identity in one outside place.
    pub fn read(files: &BTreeMap<String, String>) -> Result<Self, Box<Refusal>> {
        let read = all(
            one(files, PolicyFile::Board, boards_named_twice),
            one(files, PolicyFile::People, people_named_twice),
            one(files, PolicyFile::Tags, |_: &Tags| Vec::new()),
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
        let unknown: Vec<Place> = files
            .keys()
            .filter(|name| PolicyFile::ALL.iter().all(|file| file.name() != *name))
            .map(|name| {
                let message =
                    format!("No file of the policy has this name: its files are {listed}.");
                Place::new(name, Where::Whole, &message)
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

/// Returns the three files as read, or what is wrong with each that is wrong, in their order.
fn all<A, B, C>(
    first: Result<A, Wrong>,
    second: Result<B, Wrong>,
    third: Result<C, Wrong>,
) -> Result<(A, B, C), Wrong> {
    let rest = |wrong: Wrong, later: [Option<Wrong>; 2]| {
        let (first, mut rest) = wrong;
        for (place, more) in later.into_iter().flatten() {
            rest.push(place);
            rest.extend(more);
        }
        (first, rest)
    };
    match (first, second, third) {
        (Ok(first), Ok(second), Ok(third)) => Ok((first, second, third)),
        (Err(wrong), second, third) => Err(rest(wrong, [second.err(), third.err()])),
        (Ok(_), Err(wrong), third) => Err(rest(wrong, [third.err(), None])),
        (Ok(_), Ok(_), Err(wrong)) => Err(wrong),
    }
}

/// Returns the file `file` of `files` read as a `T`, where it reads and `named_twice` finds nothing in it, or what is wrong with it.
fn one<T: DeserializeOwned>(
    files: &BTreeMap<String, String>,
    file: PolicyFile,
    named_twice: fn(&T) -> Vec<Place>,
) -> Result<T, Wrong> {
    let name = file.name();
    let Some(text) = files.get(name) else {
        let missing = Place::new(
            name,
            Where::Whole,
            "The file is missing, and the policy needs it.",
        );
        return Err((missing, Vec::new()));
    };
    match toml::from_str::<T>(text) {
        Ok(read) => {
            let mut twice = named_twice(&read).into_iter();
            match twice.next() {
                None => Ok(read),
                Some(first) => Err((first, twice.collect())),
            }
        }
        Err(error) => {
            let at = error
                .span()
                .and_then(|span| Where::in_text(text, span.start))
                .unwrap_or(Where::Whole);
            Err((Place::new(name, at, &sentence(error.message())), Vec::new()))
        }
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

/// Returns the index of each entry of `names` whose name an earlier entry has, with the name.
fn seconds<'a>(names: impl IntoIterator<Item = (usize, &'a str)>) -> Vec<(usize, &'a str)> {
    let mut seen = BTreeSet::new();
    names
        .into_iter()
        .filter(|(_, name)| !seen.insert(*name))
        .collect()
}

/// Returns the places that `lists` hold, each list a key's, in the order of the entries that they name and, within one entry, of the lists.
fn in_order(lists: Vec<Vec<(usize, Place)>>) -> Vec<Place> {
    let mut places: Vec<(usize, Place)> = lists.into_iter().flatten().collect();
    places.sort_by_key(|(index, _)| *index);
    places.into_iter().map(|(_, place)| place).collect()
}

/// Returns a place for each board whose id or prefix an earlier board has.
fn boards_named_twice(boards: &Boards) -> Vec<Place> {
    let named = |key: &str, name: fn(&Board) -> &str, why: &str| {
        let listed = boards.board.iter().map(name).enumerate();
        seconds(listed)
            .into_iter()
            .map(|(index, text)| {
                let at = Where::value(&["board", &index.to_string(), key]);
                let message = format!("Two boards have the {key} `{text}`, and {why}.");
                (index, Place::new(PolicyFile::Board.name(), at, &message))
            })
            .collect()
    };
    in_order(vec![
        named(
            "id",
            |board| board.id.as_str(),
            "a card names its board by its id",
        ),
        named(
            "prefix",
            |board| board.prefix.as_str(),
            "a card's key opens with its board's prefix",
        ),
    ])
}

/// Returns a place for each person whose email address an earlier person has, or whose identity in an outside place an earlier person has there.
fn people_named_twice(people: &People) -> Vec<Place> {
    let named = |key: &str, what: &str, name: fn(&Person) -> Option<&str>| {
        let listed = people
            .person
            .iter()
            .enumerate()
            .filter_map(|(index, person)| Some((index, name(person)?)));
        seconds(listed)
            .into_iter()
            .map(|(index, text)| {
                let at = Where::value(&["person", &index.to_string(), key]);
                let message = format!("Two people have {what} `{text}`, which names one person.");
                (index, Place::new(PolicyFile::People.name(), at, &message))
            })
            .collect()
    };
    in_order(vec![
        named("email", "the email address", |person| {
            Some(person.email.as_str())
        }),
        named("github", "the login on GitHub", |person| {
            person.github.as_ref().map(Identity::as_str)
        }),
        named("slack", "the member id in Slack", |person| {
            person.slack.as_ref().map(Identity::as_str)
        }),
        named("linear", "the user id in Linear", |person| {
            person.linear.as_ref().map(Identity::as_str)
        }),
    ])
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
