// SPDX-License-Identifier: Apache-2.0
//! What is wrong with a policy, place by place: the file, where in it, and a sentence; and the refusal `bad_policy` that says them.
//!
//! The reading of the files says a place for each file that is missing or is none of the policy's, and for each that holds no TOML of its file's shape. A context's check of its part says a place for each value that it refuses, by the value's JSON pointer, since it reads the file's type and never its text.

use std::num::NonZeroUsize;

use serde_json::{Map, Value};

use crate::{Code, Refusal};

/// One thing wrong with a policy: the file, where in it, and what is wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The file, by its name.
    pub file: String,
    /// Where in the file.
    pub at: Where,
    /// What is wrong, in a sentence.
    pub message: String,
}

/// Where in a policy file something is wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Where {
    /// The file as a whole: it is missing, or it is none of the policy's.
    Whole,
    /// A line and a column of the file's text, each from 1, where its reading as TOML of its shape stopped.
    Text {
        /// The line.
        line: NonZeroUsize,
        /// The column, in characters.
        column: NonZeroUsize,
    },
    /// A value, by its JSON pointer from the top of the file, as RFC 6901 writes one: `/board/1/prefix` is the prefix of the file's second board.
    Value(String),
}

impl Where {
    /// Returns the place of the value that `steps` lead to from the top of the file, each a key or the index of an entry of a list, as a JSON pointer.
    ///
    /// # Examples
    ///
    /// ```
    /// use firstorder_wire::policy::Where;
    ///
    /// assert_eq!(
    ///     Where::value(&["tag", "channel/night", "route", "lead"]),
    ///     Where::Value("/tag/channel~1night/route/lead".to_owned()),
    /// );
    /// ```
    #[must_use]
    pub fn value(steps: &[&str]) -> Self {
        Self::Value(steps.iter().fold(String::new(), |mut pointer, step| {
            pointer.push('/');
            pointer.push_str(&step.replace('~', "~0").replace('/', "~1"));
            pointer
        }))
    }

    /// Returns where the byte `at` of `text` stands, as its line and its column; none where `at` is past the text or inside a character.
    pub(crate) fn in_text(text: &str, at: usize) -> Option<Self> {
        let before = text.get(..at)?;
        let line_start = before
            .rfind('\n')
            .map_or(0, |newline| newline.saturating_add(1));
        let line = before.matches('\n').count().checked_add(1)?;
        let column = before.get(line_start..)?.chars().count().checked_add(1)?;
        Some(Self::Text {
            line: NonZeroUsize::new(line)?,
            column: NonZeroUsize::new(column)?,
        })
    }
}

impl Place {
    /// Returns the place that `message` says is wrong in `file`, at `at`.
    #[must_use]
    pub fn new(file: &str, at: Where, message: &str) -> Self {
        Self {
            file: file.to_owned(),
            at,
            message: message.to_owned(),
        }
    }

    /// Returns the place as `details` writes it: its `file`; its `line` and `column`, or its `pointer`, or neither for the file as a whole; and its `message`.
    fn written(&self) -> Value {
        let mut written = Map::new();
        written.insert("file".to_owned(), self.file.clone().into());
        match &self.at {
            Where::Whole => {}
            Where::Text { line, column } => {
                written.insert("line".to_owned(), line.get().into());
                written.insert("column".to_owned(), column.get().into());
            }
            Where::Value(pointer) => {
                written.insert("pointer".to_owned(), pointer.clone().into());
            }
        }
        written.insert("message".to_owned(), self.message.clone().into());
        Value::Object(written)
    }

    /// Returns the place for a person: the file, where in it, and what is wrong.
    fn said(&self) -> String {
        let at = match &self.at {
            Where::Whole => String::new(),
            Where::Text { line, column } => format!(", line {line}, column {column}"),
            Where::Value(pointer) => format!(", `{pointer}`"),
        };
        format!("at `{}`{at}: {}", self.file, self.message)
    }
}

/// Returns the refusal `bad_policy` that says each of `places`, in their order, or none where there is none.
///
/// Its message says the first place, for a person, and its `details` hold every one as `places`, for a program.
#[must_use]
pub fn refusal(places: &[Place]) -> Option<Refusal> {
    places
        .split_first()
        .map(|(first, rest)| bad_policy(first, rest))
}

/// Returns the refusal `bad_policy` that says `first` and then each of `rest`.
pub(crate) fn bad_policy(first: &Place, rest: &[Place]) -> Refusal {
    let message = match rest.len() {
        0 => format!("The policy does not hold {}", first.said()),
        more => format!(
            "The policy does not hold in {} places, each in `details`; the first is {}",
            more.saturating_add(1),
            first.said()
        ),
    };
    let mut details = Map::new();
    details.insert(
        "places".to_owned(),
        std::iter::once(first)
            .chain(rest)
            .map(Place::written)
            .collect(),
    );
    Refusal::new(Code::BadPolicy, &message).with_details(details)
}
