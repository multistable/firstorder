// SPDX-License-Identifier: Apache-2.0
//! The program's one logger: each log line one JSON object on the writer that `main` hands it, standard error, of the program's own targets at `warn` and above, unless `FIRSTORDER_LOG` says which targets and levels, and of a dependency only where it names the dependency's target, since a dependency's lines are its own words. The log lines of what the engine tells are in `engine`.

mod engine;

pub(crate) use engine::told;

use std::ffi::OsString;

use tracing::Subscriber;
use tracing_subscriber::Layer as _;
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt as _;

/// The variable that says which log lines the program writes, in the syntax of `tracing-subscriber`'s filter of targets: a bare level, which is the program's own targets' alone, a `<target>=<level>`, or a list of them, by commas. Empty, it is the default; a bare word that is no level, which the filter would read as a target, is unread.
pub(crate) const VARIABLE: &str = "FIRSTORDER_LOG";

/// The opening of the program's own targets: the module path of each crate of the workspace opens so.
const OURS: &str = "firstorder";

/// Sets up the program's one logger, for the whole program and once, writing to what `writer` makes, and filtered as `given`, the value of [`VARIABLE`] where it is set, says. A value that is no text, or that [`filter`] does not read, leaves the default in force, and is told by one log line that names the variable and not the value, which may be anything.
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

/// Returns the filter that `given` says, and whether it was unread: the one that [`read`] makes of it, else the default, the program's own targets at `warn` and above, and no dependency's. No value, and an empty one or one of spaces alone, is the default, and not unread.
pub(crate) fn filter(given: Option<OsString>) -> (Targets, bool) {
    let default = Targets::new().with_target(OURS, LevelFilter::WARN);
    match given.map(OsString::into_string) {
        None => (default, false),
        Some(Ok(text)) if text.trim().is_empty() => (default, false),
        Some(Ok(text)) => read(&text).map_or((default, true), |kept| (kept, false)),
        Some(Err(_)) => (default, true),
    }
}

/// Returns the filter that the filter of targets reads from `text`, with its bare level, or `warn` where it has none, given to the program's own targets where `text` names no level for them, and to no dependency; or none where a word of `text` with no `=` is no level, where a target that it names is empty or holds a space, or where the filter does not read it.
fn read(text: &str) -> Option<Targets> {
    // The filter reads a bare word that is no level as a target at `trace`, and an empty one as `error`, so a mistyped level would turn the program's own lines off.
    let levels = text
        .split(',')
        .filter(|word| !word.contains('='))
        .all(|word| !word.is_empty() && word.parse::<LevelFilter>().is_ok());
    let parsed: Targets = text.parse().ok().filter(|_| levels)?;
    let unnamed = |target: &str| target.is_empty() || target.contains(char::is_whitespace);
    if parsed.iter().any(|(target, _)| unnamed(target)) {
        return None;
    }
    let ours = parsed.default_level().unwrap_or(LevelFilter::WARN);
    let named = parsed.iter().any(|(target, _)| target == OURS);
    let kept = Targets::new().with_targets(parsed.iter());
    Some(if named {
        kept
    } else {
        kept.with_target(OURS, ours)
    })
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
