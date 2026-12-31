// SPDX-License-Identifier: Apache-2.0
//! The log lines that the board's crates write while a test asks them something, kept in the test's memory.

use serde_json::Value;
use tracing::Level;

use crate::captured::Captured;

/// The opening of the targets of the board's own crates: their lines, and no dependency's.
const OURS: &str = "firstorder_board_";

/// The log lines of this test's thread, kept from when it was made, at every level.
pub(crate) struct Logged(Captured);

impl Logged {
    /// Begins to keep the log lines of this thread, each one JSON object with its fields at the top, as the program's logger writes it.
    pub(crate) fn begin() -> Self {
        Self(Captured::by(|kept| {
            tracing_subscriber::fmt()
                .json()
                .flatten_event(true)
                .with_max_level(Level::TRACE)
                .with_writer(kept)
                .finish()
        }))
    }

    /// Returns each line that the board's crates wrote so far, in order, without its time and its target.
    pub(crate) fn lines(&self) -> Vec<Value> {
        self.0
            .lines()
            .iter()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .filter(|line| line["target"].as_str().unwrap().starts_with(OURS))
            .map(|mut line| {
                let fields = line.as_object_mut().unwrap();
                fields.remove("timestamp").unwrap();
                fields.remove("target").unwrap();
                line
            })
            .collect()
    }
}
