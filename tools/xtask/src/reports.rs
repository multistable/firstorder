// SPDX-License-Identifier: Apache-2.0
//! Reads what each tool prints of a fault: the one place that knows the tools' own forms. A line that is of no fault is passed over.

mod ast_grep;
mod cargo;
mod deny;
mod github;
mod helm;
mod kubeconform;
pub(crate) mod terraform;
pub(crate) mod tflint;
mod zizmor;

use std::path::Path;
use std::process::Output;

use serde::Deserialize;
use serde_json::Value;

use crate::finding::{Failure, Finding};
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
    /// A line for each file that its tool would write otherwise: its path, whole or from the root, where the file is there; or a generator's `stale <path>: <what to do>`.
    Files,
    /// GitHub's workflow commands of an error, as oxlint and vitest print them.
    Github,
    /// What `helm lint` prints of each chart that it holds to its rules.
    Helm,
    /// Kubeconform's JSON, of the manifests that their schemas refuse.
    Kubeconform,
    /// This tool's own: a finding on each line, as JSON.
    Own,
    /// pnpm's, of an install: a lock that does not hold what the package's manifest asks, a fault of the tree.
    Pnpm,
    /// The TypeScript compiler's, a fault on each line.
    Tsc,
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
            Self::Github => github::read(stdout),
            Self::Helm => helm::read(stdout),
            Self::Kubeconform => kubeconform::read(stdout),
            Self::Own => stdout.lines().filter_map(own).collect(),
            Self::Pnpm => pnpm(&printed.stderr).into_iter().collect(),
            Self::Tsc => stdout.lines().filter_map(tsc).collect(),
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

/// Returns what `read` takes of the report of `program`, which a check of this tool ran with `words`, as it `ended`; or its failure, where it ended badly and named nothing that can be read.
pub(crate) fn of(
    read: impl FnOnce(&Printed) -> Vec<Told>,
    (program, words): (&str, &[&str]),
    ended: &Output,
) -> Result<Vec<Told>, Failure> {
    let said = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    let (stdout, stderr) = (said(&ended.stdout), said(&ended.stderr));
    let last = stdout
        .lines()
        .chain(stderr.lines())
        .rfind(|line| !line.trim().is_empty());
    let what = format!(
        "`{program} {}` ended with {}, and named no fault that can be read. Its last line: {}",
        words.join(" "),
        ended.status,
        last.unwrap_or_default()
    );
    let printed = Printed {
        stdout,
        stderr,
        unread: Failure::new(
            program,
            &what,
            "run it as the finding says, and correct what stops it",
        ),
        code: ended.status.code(),
    };
    let told = read(&printed);
    if told.is_empty() && !ended.status.success() {
        return Err(printed.unread);
    }
    Ok(told)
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

/// Reads a file that its tool would write otherwise: a line that is the path of one, whole or from `root`, or a generator's `stale <path>: <what to do>`, whose file may not be there yet. A tool's other words are none.
fn file(root: &Path, line: &str) -> Option<Told> {
    if let Some((path, fix)) = line
        .strip_prefix("stale ")
        .and_then(|said| said.split_once(": "))
    {
        let message = "the file is not what its generator writes now";
        return Some(Told::new(None, Some((path, 1)), message, Some(fix)));
    }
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

/// Reads an error of the TypeScript compiler, `<path>(<line>,<column>): error TS<code>: <what>`. One of its settings names no file.
fn tsc(line: &str) -> Option<Told> {
    let (before, after) = line.split_once("error TS")?;
    let (code, message) = after.split_once(": ")?;
    let at = before
        .rsplit_once('(')
        .and_then(|(path, rest)| Some((path, rest.split(',').next()?.parse().ok()?)));
    Some(Told::new(Some(format!("tsc/TS{code}")), at, message, None))
}

/// Reads pnpm's refusal to install from a lock that does not hold what the manifest asks, at the lock, which pnpm names from its package, with each package that differs. pnpm's other errors are none: the install could not judge.
fn pnpm(stderr: &str) -> Option<Told> {
    stderr.contains("ERR_PNPM_OUTDATED_LOCKFILE").then(|| {
        let differs = stderr
            .lines()
            .filter_map(|line| line.trim().strip_prefix("- "));
        let differs: Vec<&str> = differs.collect();
        let message = format!(
            "The lock does not hold what `package.json` asks: {}",
            differs.join("; ")
        );
        Told::new(None, Some(("pnpm-lock.yaml", 1)), &message, None)
    })
}
