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
mod yaml;

use std::fmt::{self, Display, Formatter};

use landing_domain::workflows::Workflow;
use serde_json::{Map, Value};
use wire::landing::FilePath;

/// The most bytes that a workflow's file may have.
pub const LONGEST: usize = 512 * 1024;

/// The most values that a file may hold: each map, list, key and other value is one. What an alias repeats counts each time, and so does a secret that the workflow gives to every job, once for each.
pub const MOST_VALUES: usize = 100_000;

/// The most bytes of text that a file may hold, counted as [`MOST_VALUES`] counts its values. As many again may be copied for an alias to repeat: a text that does not stand in the file as it reads, such as one with an escape, is copied once for every anchor that it stands inside.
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
    /// It is not one map of YAML that the program reads within its limits: it is no YAML, another kind of value or several documents; it gives a key twice, merges one map into another or has a tag that is not YAML's own; it holds a number that 64 bits do not hold or that is not finite, or a key that is nothing, a list or a map; or it passes [`MOST_VALUES`], [`MOST_TEXT`], [`DEEPEST`] or [`MOST_KEPT`]. Or it holds a letter that ends a line in one version of YAML and not in the other, or a byte-order mark anywhere but at its head.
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
                "The workflow's file is not one map of YAML that the program reads within its limits, or it holds a letter that ends a line in one version of YAML and not in another.",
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
    let fields = yaml::read(text)?;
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
