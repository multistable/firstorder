// SPDX-License-Identifier: Apache-2.0
//! The program's one logger: each log line one JSON object on the writer that `main` hands it, standard error, of the program's own targets at `warn` and above, unless `FIRSTORDER_LOG` says which targets and levels, and of a dependency only where it names the dependency's target, since a dependency's lines are its own words. Each span that the same filter admits is written as one line too, when it closes. The log lines of what the engine tells are in `engine`.

mod engine;

pub(crate) use engine::told;

use std::ffi::OsString;

use cli::LOG_VARIABLE;
use tracing::Subscriber;
use tracing_subscriber::Layer as _;
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::layer::SubscriberExt as _;

/// The opening of the program's own targets: the program's package's name, with which the name of each crate of the workspace, and so its module path, opens.
const OURS: &str = env!("CARGO_PKG_NAME");

/// Sets up the program's one logger, for the whole program and once, writing to what `writer` makes, and filtered as `given`, the value of [`LOG_VARIABLE`] where it is set, says. A value that is no text, or that [`filter`] does not read, leaves the default in force, and is told by one log line that names the variable and not the value, which may be anything.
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
            variable = LOG_VARIABLE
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

/// Returns the one logger, which writes each log line that `filter` admits to what `writer` makes, as one JSON object with its fields at the top; and each span that `filter` admits as one such line when it closes, at the span's level: `message` is `close`, the span's name and the fields that it recorded stand under `span`, and how long it lived is `time.busy`, while it was entered, and `time.idle`, the rest. The two times are text with a unit, as `6.14ms`, and not numbers: a call's duration as a number is for an export of telemetry to carry, which the program does not have yet.
pub(crate) fn subscriber<W>(filter: Targets, writer: W) -> impl Subscriber + Send + Sync + 'static
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    let lines = tracing_subscriber::fmt::layer()
        .json()
        .flatten_event(true)
        .with_span_events(FmtSpan::CLOSE)
        .with_writer(writer)
        .with_filter(filter);
    tracing_subscriber::registry().with(lines)
}

#[cfg(test)]
mod tests;
