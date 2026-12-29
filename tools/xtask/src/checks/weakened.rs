// SPDX-License-Identifier: Apache-2.0
//! The tests that a change removes, loosens or skips, which is a finding until a commit of it says why in a `Test-Change` trailer.
//!
//! The files of both sides are copied, and ast-grep reads them: each test by its name and its file, its assertions by the matcher that TEST-017 reads (`tools/xtask/patterns/asserts.yml`), and its attributes and those of a module around it, but their docs: one that changes can skip it or let it pass. A test is judged first against the tests of its name in its own file, where the file holds as many of them as it did. What is left on each side is matched by name across files, so that one which moves to another file is the same test. A new test whose name a test of another file holds is a new test, and no finding, where each file that held a test of its name holds as many of them as it did. Where one of them moves to another file in the same change, or its file is renamed, the new test is counted with the moved one, and the check finds the moved one changed. A planted fault is a test of its own, by its file. The rule is from <https://github.com/multistable/munus> at e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb, by The munus Authors.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

use crate::checks::change::Change;
use crate::checks::tree;
use crate::finding::{Failure, Finding};
use crate::pins;
use crate::tool::{self, Scratch, unheld};

/// The trailer that says why a test is weakened.
pub(crate) const TRAILER: &str = "Test-Change";

/// The files that hold tests: every Rust file but the planted faults.
const TESTS: [&str; 2] = ["*.rs", ":!tools/xtask/planted"];

/// The planted faults, each of which is a test.
const PLANTED: &str = "tools/xtask/planted";

/// What each rule below may name: a test, a line that is neither code nor a comment, and an attribute but a doc.
const UTILS: &str = r"
utils:
  test:
    kind: function_item
    follows: { kind: attribute_item, regex: '^#\[(\w+::)*\w*test\b', stopBy: { matches: other } }
  other: { not: { any: [{ kind: line_comment }, { kind: attribute_item }] } }
  attribute: { kind: attribute_item, not: { regex: '^#\[doc\b' } }
  inner: { kind: inner_attribute_item, not: { regex: '^#!\[(doc\b|cfg\(test\)\])' } }
";

/// What ast-grep reads, each rule beside [`UTILS`]: each test, each assertion in a function, each attribute of a test but its doc, each test in a module that holds an attribute but its doc and `#[cfg(test)]`, and each in a file or module that opens with one.
const RULES: [&str; 5] = [
    r"
id: test
rule: { matches: test, has: { field: name, pattern: $NAME } }
",
    r"
id: assert
rule:
  matches: asserts
  inside: { stopBy: end, kind: function_item, has: { field: name, pattern: $NAME } }
",
    r"
id: attribute
rule:
  matches: attribute
  precedes: { stopBy: { matches: other }, matches: test, has: { field: name, pattern: $NAME } }
",
    r"
id: module
rule:
  matches: test
  has: { field: name, pattern: $NAME }
  inside:
    stopBy: end
    kind: mod_item
    follows: { all: [{ matches: attribute }, { not: { regex: '^#\[cfg\(test\)\]$' } }], stopBy: { matches: other } }
",
    r"
id: inner
rule:
  matches: test
  has: { field: name, pattern: $NAME }
  inside:
    stopBy: end
    any:
      - { kind: source_file, has: { matches: inner } }
      - { kind: mod_item, has: { field: body, has: { matches: inner } } }
",
];

/// The tests of one name on one side: in one file, or those that no file matched, in every file together.
#[derive(Default)]
struct Tests {
    /// The file of the last one, and its line there.
    at: (String, u32),
    /// How many there are.
    count: usize,
    /// How many assertions they hold.
    asserts: usize,
    /// The attributes of each, but their docs.
    attributes: Vec<String>,
    /// How many stand in a module that holds an attribute.
    moduled: usize,
}

impl Tests {
    /// Counts `other`'s tests with these, the last of `other`'s being the last.
    fn join(&mut self, other: Self) {
        self.at = other.at;
        self.count += other.count;
        self.asserts += other.asserts;
        self.attributes.extend(other.attributes);
        self.moduled += other.moduled;
    }
}

/// The tests of each name in each file of one side, keyed by the name and then the file.
type Read = BTreeMap<(String, String), Tests>;

/// Returns a finding for each test that the change weakens and does not account for.
pub(crate) fn check(root: &Path) -> Result<Vec<Finding>, Failure> {
    tool::end_with_this()?;
    let change = Change::of(root)?;
    let files = change.files(&TESTS)?;
    let mut sides = [Vec::new(), Vec::new()];
    for file in &files {
        let [before, now] = &mut sides;
        before.push(change.before(file)?.unwrap_or_default());
        // A file that is gone holds no test now.
        now.push(tree::text(root, file)?.unwrap_or_default());
    }
    let [before, now] = sides;
    let was = read(root, "before", &files, &before)?;
    let is = read(root, "now", &files, &now)?;
    let mut findings = Vec::new();
    let mut found = |what: String, path: String, line: u32, id: String| -> Result<(), Failure> {
        if !change.says(TRAILER, &id)? {
            findings.push(Finding {
                path,
                line,
                rule: "TEST-016".to_owned(),
                message: format!("{what}, and no commit of the change says why."),
                fix: format!("Keep the test as it was, or end a commit's message with `{TRAILER}: {id} <reason>`."),
            });
        }
        Ok(())
    };
    for (name, was, is) in paired(was, is) {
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
        } else if is.attributes != was.attributes || is.moduled > was.moduled {
            let what = format!(
                "The change alters the attributes of the test `{name}`, or of its module, which can skip it or let it pass"
            );
            (what, is.at)
        } else {
            continue;
        };
        found(what, path.clone(), line, format!("{path}::{name}"))?;
    }
    for file in change.files(&[PLANTED])? {
        let gone = tree::there(&root.join(&file), &file)?.is_none();
        if gone && change.before(&file)?.is_some() {
            found(
                format!("The change removes the planted fault `{file}`"),
                file.clone(),
                1,
                file,
            )?;
        }
    }
    Ok(findings)
}

/// Returns each name with its tests before and now, to be compared: in its own file, where the file holds as many tests of the name as it did; and then, by name across files, what is left on each side.
///
/// A name that only the side now has left is a new test, and is not returned.
fn paired(was: Read, mut is: Read) -> Vec<(String, Tests, Tests)> {
    let mut pairs = Vec::new();
    let mut left: BTreeMap<String, (Tests, Tests)> = BTreeMap::new();
    for (key, was) in was {
        let is = is.remove(&key);
        let (name, _) = key;
        match is {
            Some(is) if is.count == was.count => pairs.push((name, was, is)),
            is => {
                let (before, now) = left.entry(name).or_default();
                before.join(was);
                if let Some(is) = is {
                    now.join(is);
                }
            }
        }
    }
    for ((name, _), is) in is {
        if let Some((_, now)) = left.get_mut(&name) {
            now.join(is);
        }
    }
    pairs.extend(left.into_iter().map(|(name, (was, is))| (name, was, is)));
    pairs
}

/// Returns the tests of `sources`, which are the files `files` on the side `side`, by their names and files.
fn read(root: &Path, side: &str, files: &[String], sources: &[String]) -> Result<Read, Failure> {
    let fails = |what: String| Failure::new("ast-grep", &what, pins::INSTALL);
    let uncopied = |error: io::Error| unheld("a copy of the files that hold tests", &error);
    let scratch = Scratch::new(root, &format!("weakened-{side}")).map_err(uncopied)?;
    let folder = scratch.path();
    for (place, text) in sources.iter().enumerate() {
        fs::write(folder.join(format!("{place}.rs")), text).map_err(uncopied)?;
    }
    let ended = Command::new("ast-grep")
        .args(["scan", "--json=stream", "--inline-rules"])
        .arg(
            RULES
                .map(|rule| format!("language: rust\nseverity: hint\n{rule}{UTILS}"))
                .join("---\n"),
        )
        .arg(folder)
        .env("PATH", pins::path(root, &[])?)
        .current_dir(root)
        .output();
    drop(scratch);
    let ended = ended.map_err(|error| fails(error.to_string()))?;
    // Each rule is a hint, so any exit but 0 is a failure, said or not.
    if !ended.status.success() {
        let said = String::from_utf8_lossy(&ended.stderr).into_owned();
        return Err(fails(format!("it ended with {}: {said}", ended.status)));
    }
    let mut all = Read::new();
    for line in String::from_utf8_lossy(&ended.stdout).lines() {
        let said: Value = serde_json::from_str(line)
            .map_err(|_| fails(String::from_utf8_lossy(&ended.stderr).into_owned()))?;
        let text = |pointer: &str| {
            said.pointer(pointer)
                .and_then(Value::as_str)
                .unwrap_or_default()
        };
        let place: usize = Path::new(text("/file"))
            .file_stem()
            .and_then(|stem| stem.to_str()?.parse().ok())
            .unwrap_or_default();
        let line = said
            .pointer("/range/start/line")
            .and_then(Value::as_u64)
            .unwrap_or_default();
        let file = files.get(place).cloned().unwrap_or_default();
        let name = text("/metaVariables/single/NAME/text").to_owned();
        let tests = all.entry((name, file.clone())).or_default();
        match text("/ruleId") {
            "test" => {
                tests.at = (file, u32::try_from(line + 1).unwrap_or(u32::MAX));
                tests.count += 1;
            }
            "assert" => tests.asserts += 1,
            "attribute" => tests.attributes.push(text("/text").to_owned()),
            _ => tests.moduled += 1,
        }
    }
    // A function that is no test holds no assertion that counts.
    all.retain(|_, tests| tests.count > 0);
    Ok(all)
}
