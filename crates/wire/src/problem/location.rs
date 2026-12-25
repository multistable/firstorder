// SPDX-License-Identifier: Apache-2.0
//! Where a problem is in what its judge refused: the whole of it, a line and a column of its text, or a value in it.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::Serialize;

/// Where a problem is in what its judge refused, from a set that may grow: the whole of it, a line and a column of its text as written, or a value in it. Its case is written as `location`, beside what that case says.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "location", rename_all = "snake_case")]
pub enum Location {
    /// What was judged, as a whole: a file that is missing, that is none of the policy's, or that cannot be read as a file of text; or a write's body that is no JSON object.
    Whole,
    /// A line and a column of the text that was judged, where its reading stopped.
    Text {
        /// The line, from 1.
        line: NonZeroU32,
        /// The column, from 1, in characters.
        column: NonZeroU32,
    },
    /// A value that a check refuses.
    Value {
        /// The value's JSON pointer from the top of what was judged, as RFC 6901 writes one: `/board/1/prefix` is the prefix of a policy file's second board, and `/spec/prefix` that of a write's spec.
        pointer: String,
    },
}

impl Location {
    /// Returns where the value is that `steps` lead to from the top of what is judged, each a key or the index of an entry of a list, as a JSON pointer.
    ///
    /// # Examples
    ///
    /// ```
    /// use firstorder_wire::Location;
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

    /// Returns where it is, for a sentence, or none for the whole of what was judged, and for the value at its top, whose pointer is empty: `line 4, column 10`, or the pointer in backquotes.
    pub(crate) fn said(&self) -> Option<String> {
        match self {
            Self::Whole => None,
            Self::Value { pointer } if pointer.is_empty() => None,
            Self::Text { line, column } => Some(format!("line {line}, column {column}")),
            Self::Value { pointer } => Some(format!("`{pointer}`")),
        }
    }
}
