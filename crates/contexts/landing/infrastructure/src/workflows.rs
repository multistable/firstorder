// SPDX-License-Identifier: Apache-2.0
//! A repository's workflow, read from its file on GitHub into landing's own value, as laws 33 to 35 of landing's page state.
//!
//! GitHub's words stop here: what starts a workflow, what its token may do, what it asks of the cache and what its jobs are given become the values that landing's domain judges. What the program does not know is never taken for a good answer: a start, a word or a key that it does not know, down to a step's own keys, leaves the whole file unread.
//!
//! Whoever wrote the file may have written it to do harm. Its length is judged before it is read, and the reader stops at bounds of its own, so that no file keeps the program busy or fills its memory.

mod expressions;
mod jobs;
mod starts;
mod steps;

use std::collections::BTreeSet;
use std::fmt::{self, Display, Formatter};

use landing_domain::workflows::Workflow;
use serde_json::{Map, Value};
use serde_saphyr::options::{MergeKeyPolicy, Options};
use wire::landing::FilePath;

/// The most bytes that a workflow's file may have.
pub const LONGEST: usize = 512 * 1024;

/// The most values that a file may hold: each map, list, key and other value is one. What an alias repeats counts each time, and so does a secret that the workflow gives to every job, once for each.
pub const MOST_VALUES: usize = 100_000;

/// The most bytes of text that a file may hold, counted as [`MOST_VALUES`] counts its values.
pub const MOST_TEXT: usize = 8 * 1024 * 1024;

/// The most maps and lists that may stand one inside another, the file's own map the first of them. What goes down into a value by calling itself, here and in the reader of YAML, goes no deeper.
pub const DEEPEST: usize = 64;

/// The most beginnings and ends of values that may stand inside a file's anchors, each counted once for every anchor that it stands inside: as many copies are kept, for an alias to repeat.
pub const MOST_KEPT: usize = 300_000;

/// The keys that a workflow may have at its top.
const KEYS: [&str; 9] = [
    "name",
    "run-name",
    "on",
    "permissions",
    "env",
    "defaults",
    "concurrency",
    "cache-mode",
    "jobs",
];

/// Why a workflow's file did not read. No case holds anything of the file, so that it may be logged whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unreadable {
    /// It is longer than [`LONGEST`].
    TooLong,
    /// It is not one map of YAML that the program reads within its limits: it is no YAML, another kind of value or several documents; it gives a key twice, merges one map into another or has a tag that is not YAML's own; or it passes [`MOST_VALUES`], [`MOST_TEXT`], [`DEEPEST`] or [`MOST_KEPT`].
    NoMap,
    /// It has a key at its top that the program does not know.
    UnknownKey,
    /// Something starts it that the program does not know.
    UnknownStart,
    /// It leaves out what belongs at this place.
    Missing(&'static str),
    /// What stands at this place is not of a form that the program reads: it is another kind of value, or it holds a word or a key that the program does not know.
    Misshapen(&'static str),
}

impl Display for Unreadable {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLong => write!(formatter, "The workflow's file is longer than {LONGEST} bytes."),
            Self::NoMap => formatter.write_str(
                "The workflow's file is not one map of YAML that the program reads within its limits.",
            ),
            Self::UnknownKey => {
                formatter.write_str("The workflow has a key at its top that the program does not know.")
            }
            Self::UnknownStart => {
                formatter.write_str("Something that the program does not know starts the workflow.")
            }
            Self::Missing(place) => write!(formatter, "The workflow's `{place}` is missing."),
            Self::Misshapen(place) => write!(
                formatter,
                "The workflow's `{place}` is not of a form that the program reads."
            ),
        }
    }
}

/// Returns the workflow whose file is at `path` and holds `text`. One that does not read is the domain's `WorkflowRead::Unread`, and is never left out.
///
/// # Errors
///
/// [`Unreadable`], which says why and quotes nothing.
pub fn read(path: FilePath, text: &[u8]) -> Result<Workflow, Unreadable> {
    if text.len() > LONGEST {
        return Err(Unreadable::TooLong);
    }
    let fields: Map<String, Value> =
        serde_saphyr::from_slice_with_options(text, options()).map_err(|_| Unreadable::NoMap)?;
    if gives_twice(&fields) {
        return Err(Unreadable::NoMap);
    }
    if !each_of(&fields, &KEYS) {
        return Err(Unreadable::UnknownKey);
    }
    Ok(Workflow {
        path,
        starts: starts::read(fields.get("on").ok_or(Unreadable::Missing("on"))?)?,
        token: jobs::token(fields.get("permissions"), "permissions")?,
        cache: jobs::cache(fields.get("cache-mode"), "cache-mode")?,
        jobs: jobs::read(
            fields.get("jobs").ok_or(Unreadable::Missing("jobs"))?,
            &fields.get("env").map_or_default(expressions::secrets),
        )?,
    })
}

/// Returns whether each key of `fields` is one of `keys`.
fn each_of(fields: &Map<String, Value>, keys: &[&str]) -> bool {
    fields.keys().all(|key| keys.contains(&key.as_str()))
}

/// Returns whether `fields`, or a map anywhere in it, gives one key twice in two cases of its letters. GitHub refuses that as it refuses the same letters twice, which the reader of YAML has refused already.
fn gives_twice(fields: &Map<String, Value>) -> bool {
    let keys: BTreeSet<String> = fields.keys().map(|key| key.to_lowercase()).collect();
    keys.len() < fields.len() || fields.values().any(holds_twice)
}

/// Returns whether a map anywhere in `said` gives one key twice, as [`gives_twice`] says.
fn holds_twice(said: &Value) -> bool {
    match said {
        Value::Object(fields) => gives_twice(fields),
        Value::Array(several) => several.iter().any(holds_twice),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => false,
    }
}

/// Returns how the YAML is read: within the bounds above, with no map merged into another, no tag but YAML's own, and no word such as `on` or `yes` taken for a truth value. Its errors, which nothing passes on, quote no text either.
///
/// The bounds above are the ones that a file meets. A file within [`MOST_VALUES`] has no more aliases and anchors than values, and at most three events for each: its beginning, its end and an alias that names it. The reader's own guess at too many aliases for each anchor is off, since what they repeat is counted.
fn options() -> Options {
    let most_events = 3 * MOST_VALUES + 4;
    serde_saphyr::options! {
        budget: serde_saphyr::budget! {
            max_nodes: MOST_VALUES,
            max_total_scalar_bytes: MOST_TEXT,
            max_depth: DEEPEST,
            max_recorded_anchor_events: MOST_KEPT,
            max_recorded_anchor_bytes: MOST_TEXT,
            max_events: most_events,
            max_aliases: MOST_VALUES,
            max_anchors: MOST_VALUES,
            enforce_alias_anchor_ratio: false,
        },
        alias_limits: serde_saphyr::alias_limits! {
            max_total_replayed_events: most_events,
        },
        merge_keys: MergeKeyPolicy::Error,
        strict_booleans: true,
        reject_unsupported_tags: true,
        with_snippet: false,
    }
}
