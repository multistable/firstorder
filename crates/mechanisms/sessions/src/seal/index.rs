// SPDX-License-Identifier: Apache-2.0
//! The index (of a seal): for each segment, in the order of their numbers and then of their digests, where its lines stand in the transcript, or why it was not read.

use serde_json::{Value, json};

use crate::Unread;

/// What the index says of one segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Entry {
    /// It was read: its lines are `count` lines of the transcript from its line `first`, counted from 1, whose first byte is at `offset` of the transcript as it opens.
    Read {
        /// Its number in its session.
        number: u64,
        /// The transcript's line where its lines begin, counted from 1.
        first: u64,
        /// How many lines it holds.
        count: u64,
        /// The byte of the opened transcript where its first line begins.
        offset: u64,
    },
    /// It was not read, and why.
    Unread {
        /// Its number in its session.
        number: u64,
        /// Why.
        why: Unread,
    },
}

/// Returns the index of `entries`: `{"segments": [...]}`, one object for each entry, in order. A read segment is `{"number", "first", "count", "offset"}`; one not read is `{"number", "unread"}`, with `"line"` where a line of it was the reason.
pub(crate) fn written(entries: &[Entry]) -> String {
    let segments: Vec<Value> = entries.iter().map(|entry| written_entry(*entry)).collect();
    json!({ "segments": segments }).to_string()
}

/// Returns one entry as the index writes it.
fn written_entry(entry: Entry) -> Value {
    match entry {
        Entry::Read {
            number,
            first,
            count,
            offset,
        } => json!({ "number": number, "first": first, "count": count, "offset": offset }),
        Entry::Unread { number, why } => match why {
            Unread::Unopened => json!({ "number": number, "unread": "unopened" }),
            Unread::Oversized => json!({ "number": number, "unread": "oversized" }),
            Unread::LineOversized(line) => {
                json!({ "number": number, "unread": "line_oversized", "line": line })
            }
            Unread::NotALine(line) => {
                json!({ "number": number, "unread": "not_a_line", "line": line })
            }
        },
    }
}
