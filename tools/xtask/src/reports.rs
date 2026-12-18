// SPDX-License-Identifier: Apache-2.0
//! Reads what each tool prints of a fault: the one place that knows the tools' own forms. A line that is of no fault is passed over.

mod ast_grep;
mod cargo;
mod deny;
mod zizmor;

use std::path::Path;

use serde::Deserialize;
use serde_json::Value;

use crate::finding::Finding;
use crate::tool::Printed;

/// The form of what a check prints.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Report {
    /// Ast-grep's JSON, a match on each line.
    AstGrep,
    /// Cargo's: the compilers' messages as JSON, cargo's own lints, and the tests that fail, as cargo and nextest say them.
    Cargo,
    /// Cargo-deny's JSON.
    CargoDeny,
    /// A line for each file that its tool would write otherwise: its path, whole or from the root. The file is there, or the line is none.
    Files,
    /// This tool's own: a finding on each line, as JSON.
    Own,
    /// Zizmor's JSON: one array of its findings.
    Zizmor,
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
    /// Returns each fault that the tool, run from `root`, named, in its order.
    pub(crate) fn read(self, root: &Path, printed: &Printed) -> Vec<Told> {
        let stdout = printed.stdout.as_str();
        match self {
            Self::Cargo => cargo::read(stdout, &printed.stderr),
            Self::AstGrep => ast_grep::read(stdout),
            Self::CargoDeny => deny::read(root, &printed.stderr),
            Self::Files => stdout.lines().filter_map(|line| file(root, line)).collect(),
            Self::Own => stdout.lines().filter_map(own).collect(),
            Self::Zizmor => zizmor::read(stdout),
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

/// Reads a file that its tool would write otherwise: a line that is the path of one, whole or from `root`. A tool's other words are none.
fn file(root: &Path, line: &str) -> Option<Told> {
    let message = "the file is not laid out as its tool lays it out";
    let is_file = !line.is_empty() && root.join(line).is_file();
    is_file.then(|| Told::new(None, Some((line, 1)), message, None))
}

/// Reads a finding that a command of this tool printed as JSON.
fn own(line: &str) -> Option<Told> {
    let said: Finding = serde_json::from_str(line).ok()?;
    let at = Some((said.path.as_str(), said.line));
    Some(Told::new(
        Some(said.rule),
        at,
        &said.message,
        Some(&said.fix),
    ))
}
