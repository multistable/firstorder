// SPDX-License-Identifier: Apache-2.0
//! The tests that a change removes or loosens, which is a finding until a commit of it says why in a `Test-Change` trailer.
//!
//! A test is read from the text as rustfmt lays it out: its mark, its name, and its lines up to the brace that closes it. One that moves to another file is the same test. What it asserts is counted, and not judged. The rule is from <https://github.com/multistable/munus> at e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb, by The munus Authors.

use std::collections::BTreeMap;
use std::path::Path;

use crate::checks::change::Change;
use crate::finding::{Failure, Finding};

/// The trailer that says why a test is weakened.
const TRAILER: &str = "Test-Change";

/// The files that hold tests: every Rust file but the planted faults.
const TESTS: [&str; 2] = ["*.rs", ":!tools/xtask/planted"];

/// What opens an assertion.
const ASSERTS: [&str; 4] = ["assert!(", "assert_eq!(", "assert_ne!(", "assert_matches!("];

/// The tests of one name.
#[derive(Default)]
struct Tests {
    /// The file of the last one, and its line there.
    at: (String, u32),
    /// How many there are.
    count: usize,
    /// How many assertions they hold.
    asserts: usize,
}

/// Returns a finding for each test that the change weakens and does not account for.
pub(crate) fn check(root: &Path) -> Result<Vec<Finding>, Failure> {
    let change = Change::of(root)?;
    let (mut before, mut now) = (BTreeMap::new(), BTreeMap::new());
    for file in change.files(&TESTS)? {
        read(
            &file,
            &change.before(&file)?.unwrap_or_default(),
            &mut before,
        );
        let text = std::fs::read_to_string(root.join(&file)).unwrap_or_default();
        read(&file, &text, &mut now);
    }
    let mut findings = Vec::new();
    for (name, was) in before {
        let is = now.remove(&name).unwrap_or_default();
        let (what, (path, line)) = if is.count < was.count {
            (
                format!("The change removes the test `{name}`"),
                (was.at.0, 1),
            )
        } else if is.asserts < was.asserts {
            let what = format!(
                "The test `{name}` holds {} assertions, and held {}",
                is.asserts, was.asserts
            );
            (what, is.at)
        } else {
            continue;
        };
        let id = format!("{path}::{name}");
        if !change.says(TRAILER, &id)? {
            findings.push(Finding {
                path,
                line,
                rule: "TEST-016".to_owned(),
                message: format!("{what}, and no commit of the change says why."),
                fix: format!("Keep the test as it was, or end a commit's message with `{TRAILER}: {id} <reason>`."),
            });
        }
    }
    Ok(findings)
}

/// Adds the tests of `text`, which is the file `path`, to `all`.
fn read(path: &str, text: &str, all: &mut BTreeMap<String, Tests>) {
    let mut lines = (1..).zip(text.lines());
    while let Some((_, line)) = lines.next() {
        let mark = line.trim_start();
        let is_test =
            mark.starts_with("#[test]") || mark.starts_with("#[") && mark.contains("::test");
        if !is_test {
            continue;
        }
        let mut panics = 0;
        let head = lines.by_ref().find_map(|(number, line)| {
            panics += usize::from(line.trim_start().starts_with("#[should_panic"));
            let (before, after) = line.split_once("fn ")?;
            let name = after.split(['(', '<']).next()?;
            let indent = before.len() - before.trim_start().len();
            Some((number, name, " ".repeat(indent) + "}", line.ends_with('}')))
        });
        let Some((number, name, close, whole)) = head else {
            return;
        };
        let body = lines.by_ref().map(|(_, line)| line);
        let body = body.take_while(|line| !whole && *line != close);
        let asserts: usize = if whole { 0 } else { body.map(asserted).sum() };
        let tests = all.entry(name.to_owned()).or_default();
        tests.at = (path.to_owned(), number);
        tests.count += 1;
        tests.asserts += asserts + panics;
    }
}

/// Returns how many assertions a line opens.
fn asserted(line: &str) -> usize {
    if line.trim_start().starts_with("//") {
        return 0;
    }
    ASSERTS
        .iter()
        .map(|opens| line.matches(opens).count())
        .sum()
}
