// SPDX-License-Identifier: Apache-2.0
//! The log lines that access's crates write while a test asks them something, kept in the test's memory.

use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use serde_json::Value;
use tracing::Level;
use tracing::subscriber::{DefaultGuard, set_default};

/// The opening of the targets of access's own crates: their lines, and no dependency's.
const OURS: &str = "firstorder_access_";

/// What a logger wrote.
#[derive(Clone, Default)]
struct Kept(Arc<Mutex<Vec<u8>>>);

impl Write for Kept {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The log lines of this test's thread, kept from when it was made, at every level.
pub(crate) struct Logged {
    /// What was written.
    kept: Kept,
    /// While it stands, the thread's log lines are kept.
    _guard: DefaultGuard,
}

impl Logged {
    /// Begins to keep the log lines of this thread, each one JSON object with its fields at the top, as the program's logger writes it.
    pub(crate) fn begin() -> Self {
        let kept = Kept::default();
        let writer = kept.clone();
        let logger = tracing_subscriber::fmt()
            .json()
            .flatten_event(true)
            .with_max_level(Level::TRACE)
            .with_writer(move || writer.clone())
            .finish();
        Self {
            kept,
            _guard: set_default(logger),
        }
    }

    /// Returns each line that access's crates wrote so far, in order, without its time and its target.
    pub(crate) fn lines(&self) -> Vec<Value> {
        let written = String::from_utf8(self.kept.0.lock().unwrap().clone()).unwrap();
        written
            .lines()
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
