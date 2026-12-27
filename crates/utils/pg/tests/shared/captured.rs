// SPDX-License-Identifier: Apache-2.0
//! What a logger writes while a test runs, kept in the test's memory: written once here, and reached by its path by each test that reads log lines, this crate's own, the use cases' of access and the program's.
//!
//! It stands with the lowest of the crates whose tests read log lines: the tests of a crate of `utils` import no other crate of the workspace, and a change of a file here owes the tests of every crate that imports this one, so of each that reaches it today. Beside this crate's own, only the tests of a crate that depends on it, straight or through another, may reach this file, since a change of it owes the tests of those crates and of no other.

use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use tracing::Subscriber;
use tracing::subscriber::{DefaultGuard, set_default};
use tracing_subscriber::fmt::MakeWriter;

/// What a logger wrote, each clone a hold of the same: the writer that a test gives its logger.
#[derive(Clone, Default)]
pub(crate) struct Kept(Arc<Mutex<Vec<u8>>>);

impl Write for Kept {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl MakeWriter<'_> for Kept {
    type Writer = Self;

    fn make_writer(&self) -> Self {
        self.clone()
    }
}

/// The lines that this test's thread logs, kept from when it was made, by a logger of the test's own.
pub(crate) struct Captured {
    /// What was written.
    kept: Kept,
    /// While it stands, the thread logs through the test's logger.
    _guard: DefaultGuard,
}

impl Captured {
    /// Begins to keep what this thread logs through the logger that `logger` makes on the writer that it is given: which lines are written, and how, is that logger's to say.
    pub(crate) fn by<S>(logger: impl FnOnce(Kept) -> S) -> Self
    where
        S: Subscriber + Send + Sync + 'static,
    {
        let kept = Kept::default();
        let logger = logger(kept.clone());
        Self {
            kept,
            _guard: set_default(logger),
        }
    }

    /// Returns each line that was written so far, in order.
    pub(crate) fn lines(&self) -> Vec<String> {
        let written = String::from_utf8(self.kept.0.lock().unwrap().clone()).unwrap();
        written.lines().map(str::to_owned).collect()
    }
}
