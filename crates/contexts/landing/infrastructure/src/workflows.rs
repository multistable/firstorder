// SPDX-License-Identifier: Apache-2.0
//! A repository's workflow, read from its file on GitHub into landing's own value, as law 22 of landing's page states.
//!
//! GitHub's words stop here: what starts a workflow, what its token may do, what it asks of the cache and what its jobs are given become the values that landing's domain judges. What the program does not know is never taken for a good answer: it is passed over only inside a job, where every text is searched for secrets all the same.
//!
//! Whoever wrote the file may have written it to do harm. Its length is judged before it is read, and the reader stops at budgets of its own, so that no file keeps the program busy or fills its memory.

mod expressions;
mod jobs;
mod starts;

use std::fmt::{self, Display, Formatter};

use landing_domain::workflows::Workflow;
use serde_json::{Map, Value};
use serde_saphyr::options::{MergeKeyPolicy, Options};
use wire::landing::FilePath;

/// The most bytes that a workflow's file may have.
pub const LONGEST: usize = 512 * 1024;

/// The most values that a file may hold, those that its aliases repeat among them.
const MOST_VALUES: usize = 100_000;

/// The most bytes of text that a file may hold, those that its aliases repeat among them.
const MOST_TEXT: usize = 8 * 1024 * 1024;

/// The keys that a workflow may have beside its jobs' own.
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
    /// It is not one map of YAML: it is no YAML, another kind of value or several documents, it gives a key twice or merges one map into another, or it holds more than the reader's budgets allow.
    NoMap,
    /// It has a key at its top that the program does not know.
    UnknownKey,
    /// Something starts it that the program does not know.
    UnknownStart,
    /// It leaves out what belongs at this place.
    Missing(&'static str),
    /// What stands at this place is not of a form that the program reads.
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
    if fields.keys().any(|key| !KEYS.contains(&key.as_str())) {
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

/// Returns how the YAML is read: with budgets far below the reader's own, no map merged into another, no tag that the program does not know, and no word such as `on` or `yes` taken for a truth value. Its errors, which nothing passes on, quote no text either.
fn options() -> Options {
    serde_saphyr::options! {
        budget: serde_saphyr::budget! {
            max_events: 2 * MOST_VALUES,
            max_nodes: MOST_VALUES,
            max_total_scalar_bytes: MOST_TEXT,
            max_recorded_anchor_events: MOST_VALUES,
            max_recorded_anchor_bytes: MOST_TEXT,
        },
        alias_limits: serde_saphyr::alias_limits! {
            max_total_replayed_events: MOST_VALUES,
        },
        merge_keys: MergeKeyPolicy::Error,
        strict_booleans: true,
        reject_unsupported_tags: true,
        with_snippet: false,
    }
}
