// SPDX-License-Identifier: Apache-2.0
//! What a test's thread logs, read back as JSON: the one logger that each test of this crate that reads log lines begins.

use serde_json::Value;
use tracing::Level;
use tracing_subscriber::fmt::format::FmtSpan;

/// What a logger writes, kept in a test's memory: one file, which every test that reads log lines reaches.
#[path = "../../shared/captured.rs"]
mod captured;

pub(crate) use captured::Captured;

/// Begins to keep what this test's thread logs, the driver's lines among it, at every level: each log line, and each span once as it opens and once as it closes, one line of JSON each, without the times.
pub(crate) fn logging() -> Captured {
    Captured::by(|kept| {
        tracing_subscriber::fmt()
            .json()
            .flatten_event(true)
            .without_time()
            .with_max_level(Level::TRACE)
            .with_span_events(FmtSpan::NEW | FmtSpan::CLOSE)
            .with_span_list(false)
            .with_writer(kept)
            .finish()
    })
}

/// Returns the lines that `logged` holds of the targets that begin with `target`, in order.
pub(crate) fn lines_of(logged: &Captured, target: &str) -> Vec<Value> {
    logged
        .lines()
        .iter()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|line| line["target"].as_str().unwrap().starts_with(target))
        .collect()
}
