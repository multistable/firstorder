// SPDX-License-Identifier: Apache-2.0
//! Reads what each tool prints of a fault: the one place that knows the tools' own forms. A line that is of no fault is passed over.

mod cargo;

use serde::Deserialize;
use serde_json::Value;

use crate::tool::Printed;

/// What is wrong with a generated file that its generator would write otherwise.
const STALE: &str = "the file is not what its generator writes now";

/// The form of what a check prints.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Report {
    /// Cargo's: the compilers' messages as JSON, cargo's own lints, and the tests that fail.
    Cargo,
    /// A line for each file that its tool would write otherwise: its path, whole or from `at`, or the repository's own `stale <path>: <what to do>`.
    Files,
}

/// What a tool says of one fault.
pub(crate) struct Told {
    /// The rule, after the name of the tool, such as `clippy/unwrap_used`; none where the check has one rule.
    pub(crate) rule: Option<String>,
    /// The file, as the tool names it, and the line.
    pub(crate) place: Option<(String, u32)>,
    /// What is wrong.
    pub(crate) message: String,
    /// What to do, where the tool says it.
    pub(crate) fix: Option<String>,
}

impl Report {
    /// Returns each fault that the tool named, in its order.
    pub(crate) fn read(self, printed: &Printed) -> Vec<Told> {
        let stdout = printed.stdout.as_str();
        match self {
            Self::Cargo => cargo::read(stdout, &printed.stderr),
            Self::Files => stdout.lines().filter_map(file).collect(),
        }
    }
}

impl Told {
    /// Returns a fault.
    fn new(
        rule: Option<String>,
        at: Option<(&str, u32)>,
        message: &str,
        fix: Option<&str>,
    ) -> Self {
        let place = at.map(|(path, line)| (path.to_owned(), line));
        let (message, fix) = (message.to_owned(), fix.map(str::to_owned));
        Self {
            rule,
            place,
            message,
            fix,
        }
    }

    /// Returns the fault of a test that failed, with the first three lines of `why`.
    fn test<'a>(name: &str, at: Option<(&str, u32)>, why: impl Iterator<Item = &'a str>) -> Self {
        let why = why.take(3).collect::<Vec<_>>().join(" ");
        Self::new(None, at, &format!("the test `{name}` failed: {why}"), None)
    }
}

/// Reads `<path>:<line>`, and passes over what follows it.
fn place(text: &str) -> Option<(&str, u32)> {
    let mut parts = text.split(':');
    Some((parts.next()?.trim(), parts.next()?.parse().ok()?))
}

/// Reads a line's number.
fn number(value: &Value) -> Option<u32> {
    value.as_u64()?.try_into().ok()
}

/// Reads a file that its tool would write otherwise. A path that is not whole is told from a tool's other words by its having no space.
fn file(line: &str) -> Option<Told> {
    let Some(stale) = line.strip_prefix("stale ") else {
        let path = |line: &&str| line.starts_with('/') || !line.is_empty() && !line.contains(' ');
        let path = Some(line).filter(path)?;
        let message = "the file is not laid out as its tool lays it out";
        return Some(Told::new(None, Some((path, 1)), message, None));
    };
    let (path, fix) = stale.split_once(": ")?;
    Some(Told::new(None, Some((path, 1)), STALE, Some(fix)))
}
