// SPDX-License-Identifier: Apache-2.0
//! The problems of a policy, each one thing wrong with it: the file, what of the file it is said of, and a sentence; and the refusal `bad_policy` that says them.
//!
//! The reading of the files says a problem for each file that is missing or is none of the policy's, and for each that holds no TOML of its file's shape. A context's check of its part says a problem for each value that it refuses, by the value's JSON pointer, since it reads the file's type and never its text.
//!
//! A refusal's `details` are any object to every other code, so the contract of `policy check` states those of `bad_policy` as [`Problems`], and ties them to the code.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::Serialize;

use crate::sample::Sample;
use crate::{Code, Refusal};

/// A problem of a policy: one thing wrong with it, as the file, what of the file it is said of, and what is wrong.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Problem {
    /// The file, by its name: a policy file, or a name beside them that is none.
    pub file: String,
    /// What of the file the problem is said of, as `location` says.
    #[serde(flatten)]
    pub location: Location,
    /// What is wrong, in a sentence.
    pub message: String,
}

/// What of its file a problem is said of, from a set that may grow: the file as a whole, a line and a column of the file as written, or a value in it. Its case is written as `location`, beside what that case says.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "location", rename_all = "snake_case")]
pub enum Location {
    /// The file as a whole: it is missing, it is none of the policy's, or it cannot be read as a file of text.
    Whole,
    /// A line and a column of the file's text, where its reading as TOML of its shape stopped.
    Text {
        /// The line, from 1.
        line: NonZeroU32,
        /// The column, from 1, in characters.
        column: NonZeroU32,
    },
    /// A value that a check refuses.
    Value {
        /// The value's JSON pointer from the top of the file, as RFC 6901 writes one: `/board/1/prefix` is the prefix of the file's second board.
        pointer: String,
    },
}

/// The `details` of a refusal whose code is `bad_policy`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Problems {
    /// The policy's problems, at least one, in the order in which they were found: the reading's in the order of the policy files, `board.toml`, `people.toml`, `tags.toml`, `repositories.toml`, and then each name that is no policy file, in the byte order of the names; a context's check's in the order that it gives them.
    #[schemars(length(min = 1))]
    pub problems: Vec<Problem>,
}

impl Location {
    /// Returns where the value is that `steps` lead to from the top of the file, each a key or the index of an entry of a list, as a JSON pointer.
    ///
    /// # Examples
    ///
    /// ```
    /// use firstorder_wire::policy::Location;
    ///
    /// assert_eq!(
    ///     Location::value(&["tag", "a~b/c", "route", "lead"]),
    ///     Location::Value { pointer: "/tag/a~0b~1c/route/lead".to_owned() },
    /// );
    /// ```
    #[must_use]
    pub fn value(steps: &[&str]) -> Self {
        let pointer = steps.iter().fold(String::new(), |mut pointer, step| {
            pointer.push('/');
            pointer.push_str(&step.replace('~', "~0").replace('/', "~1"));
            pointer
        });
        Self::Value { pointer }
    }

    /// Returns where the byte `byte` of `text` stands, as its line and its column; none where `byte` is past the text or inside a character, or the line or the column is past what a whole number of 32 bits holds.
    ///
    /// A byte-order mark that opens the text is no column, since an editor shows none.
    pub(crate) fn in_text(text: &str, byte: usize) -> Option<Self> {
        let before = text.get(..byte)?;
        let line_start = before
            .rfind('\n')
            .map_or(0, |newline| newline.saturating_add(1));
        let line = before.matches('\n').count().checked_add(1)?;
        let shown = before.get(line_start..)?;
        let shown = shown
            .strip_prefix('\u{feff}')
            .filter(|_| line_start == 0)
            .unwrap_or(shown);
        let column = shown.chars().count().checked_add(1)?;
        Some(Self::Text {
            line: NonZeroU32::new(u32::try_from(line).ok()?)?,
            column: NonZeroU32::new(u32::try_from(column).ok()?)?,
        })
    }
}

impl Problem {
    /// Returns the problem that `message` says, in `file`, at `location`.
    #[must_use]
    pub fn new(file: &str, location: Location, message: &str) -> Self {
        Self {
            file: file.to_owned(),
            location,
            message: message.to_owned(),
        }
    }

    /// Returns the problem for a person: the file, what of it the problem is said of, and what is wrong.
    fn said(&self) -> String {
        let location = match &self.location {
            Location::Whole => String::new(),
            Location::Text { line, column } => format!(", line {line}, column {column}"),
            Location::Value { pointer } => format!(", `{pointer}`"),
        };
        format!("at `{}`{location}: {}", self.file, self.message)
    }
}

/// Returns the refusal `bad_policy` that says each of `problems`, in their order, or none where there is none.
///
/// Its message says the first problem, for a person, and its `details` are [`Problems`], for a program.
#[must_use]
pub fn refusal(problems: &[Problem]) -> Option<Refusal> {
    problems
        .split_first()
        .map(|(first, rest)| bad_policy(first, rest))
}

/// Returns the refusal `bad_policy` that says `first` and then each of `rest`.
pub(crate) fn bad_policy(first: &Problem, rest: &[Problem]) -> Refusal {
    let message = match rest.len() {
        0 => format!("The policy has a problem {}", first.said()),
        more => format!(
            "The policy has {} problems, each in `details`; the first is {}",
            more.saturating_add(1),
            first.said()
        ),
    };
    let problems = Problems {
        problems: std::iter::once(first).chain(rest).cloned().collect(),
    };
    // A shape of texts and whole numbers is always written as an object, so the default is never taken.
    let details = serde_json::to_value(problems)
        .ok()
        .and_then(|written| written.as_object().cloned())
        .unwrap_or_default();
    Refusal::new(Code::BadPolicy, &message).with_details(details)
}

impl Sample for Problems {
    /// Returns the problems of one policy, one in each case of location.
    fn samples() -> Vec<Self> {
        let problem = |file: &str, location, message: &str| Problem::new(file, location, message);
        vec![Self {
            problems: vec![
                problem(
                    "kinds.toml",
                    Location::Whole,
                    "No file of the policy has this name: its files are `board.toml`, `people.toml`, `tags.toml` and `repositories.toml`.",
                ),
                problem(
                    "board.toml",
                    Location::Text {
                        line: NonZeroU32::MIN.saturating_add(3),
                        column: NonZeroU32::MIN.saturating_add(9),
                    },
                    "A board's prefix is one or more capitals from A to Z.",
                ),
                problem(
                    "tags.toml",
                    Location::value(&["tag", "channel:night", "route", "lead"]),
                    "No person has this email address.",
                ),
            ],
        }]
    }
}
