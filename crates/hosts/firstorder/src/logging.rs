// SPDX-License-Identifier: Apache-2.0
//! The program's one logger: each log line one JSON object on the writer that `main` hands it, standard error, of the program's own targets at `warn` and above, unless `FIRSTORDER_LOG` says which targets and levels, and of a dependency only where it names one. The log lines of what the engine tells are in `engine`.

mod engine;

pub(crate) use engine::told;

use std::ffi::OsString;

use tracing::Subscriber;
use tracing_subscriber::Layer as _;
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt as _;

/// The variable that says which log lines the program writes, in the syntax of `tracing-subscriber`'s filter of targets: a level, which is every target's, a `<target>=<level>`, or a list of them, by commas.
pub(crate) const VARIABLE: &str = "FIRSTORDER_LOG";

/// The opening of the program's own targets: the module path of each crate of the workspace opens so.
const OURS: &str = "firstorder";

/// Sets up the program's one logger, for the whole program and once, writing to what `writer` makes, and filtered as `given`, the value of [`VARIABLE`] where it is set, says. A value that is no text, or that the filter does not read, leaves the default in force, and is told by one log line that names the variable and not the value, which may be anything.
pub(crate) fn set_up<W>(given: Option<OsString>, writer: W)
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    let (filter, unread) = filter(given);
    // The program sets up its logger here alone, before anything logs, so that no other is ever set and none is refused.
    let _ = tracing::subscriber::set_global_default(subscriber(filter, writer));
    if unread {
        tracing::warn!(
            event = "logging.unread",
            outcome = "default",
            variable = VARIABLE
        );
    }
}

/// Returns the filter that `given` says, and whether it was unread: the one that the filter of targets reads from it, else the default, the program's own targets at `warn` and above, and no dependency's.
pub(crate) fn filter(given: Option<OsString>) -> (Targets, bool) {
    let default = Targets::new().with_target(OURS, LevelFilter::WARN);
    match given.map(OsString::into_string) {
        None => (default, false),
        Some(Ok(text)) => text.parse().map_or((default, true), |read| (read, false)),
        Some(Err(_)) => (default, true),
    }
}

/// Returns the one logger, which writes each log line that `filter` admits to what `writer` makes, as one JSON object with its fields at the top.
pub(crate) fn subscriber<W>(filter: Targets, writer: W) -> impl Subscriber + Send + Sync + 'static
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    let lines = tracing_subscriber::fmt::layer()
        .json()
        .flatten_event(true)
        .with_writer(writer)
        .with_filter(filter);
    tracing_subscriber::registry().with(lines)
}

#[cfg(test)]
mod tests;
