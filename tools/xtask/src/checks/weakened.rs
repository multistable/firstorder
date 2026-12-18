// SPDX-License-Identifier: Apache-2.0
//! The tests that a change removes, loosens or skips, which is a finding until a commit of it says why in a `Test-Change` trailer.
//!
//! The files of both sides are copied, and ast-grep reads them: each test by its name, its assertions by the matcher that TEST-017 reads (`tools/xtask/patterns/asserts.yml`), and whether a `cfg` stands on it or on a module around it. One that moves to another file is the same test. A planted fault is a test of its own, by its file. The rule is from <https://github.com/multistable/munus> at e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb, by The munus Authors.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

use crate::checks::change::Change;
use crate::finding::{Failure, Finding};
use crate::pins;

/// The trailer that says why a test is weakened.
const TRAILER: &str = "Test-Change";

/// The files that hold tests: every Rust file but the planted faults.
const TESTS: [&str; 2] = ["*.rs", ":!tools/xtask/planted"];

/// The planted faults, each of which is a test.
const PLANTED: &str = "tools/xtask/planted";

/// What each rule below may name: a test, a line that is neither code nor a comment, and a `cfg`.
const UTILS: &str = r"
utils:
  test:
    kind: function_item
    follows: { kind: attribute_item, regex: '^#\[(\w+::)*\w*test\b', stopBy: { matches: other } }
  other: { not: { any: [{ kind: line_comment }, { kind: attribute_item }] } }
  cfg: { kind: attribute_item, regex: '^#\[cfg(_attr)?\(' }
";

/// What ast-grep reads, each rule beside [`UTILS`]: each test, each assertion in a function, each test that asserts by panicking, and each test under a `cfg`.
const RULES: [&str; 4] = [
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
id: panics
rule:
  matches: test
  has: { field: name, pattern: $NAME }
  follows: { kind: attribute_item, regex: '^#\[should_panic\b', stopBy: { matches: other } }
",
    r"
id: gated
rule:
  matches: test
  has: { field: name, pattern: $NAME }
  any:
    - follows: { matches: cfg, stopBy: { matches: other } }
    - inside:
        stopBy: end
        kind: mod_item
        follows: { all: [{ matches: cfg }, { not: { regex: '^#\[cfg\(test\)\]$' } }], stopBy: { matches: other } }
",
];

/// The tests of one name, on one side.
#[derive(Default)]
struct Tests {
    /// The file of the last one, and its line there.
    at: (String, u32),
    /// How many there are.
    count: usize,
    /// How many assertions they hold.
    asserts: usize,
    /// How many stand under a `cfg`.
    gated: usize,
}

/// Returns a finding for each test that the change weakens and does not account for.
pub(crate) fn check(root: &Path) -> Result<Vec<Finding>, Failure> {
    let change = Change::of(root)?;
    let files = change.files(&TESTS)?;
    let mut sides = [Vec::new(), Vec::new()];
    for file in &files {
        let [before, now] = &mut sides;
        before.push(change.before(file)?.unwrap_or_default());
        now.push(fs::read_to_string(root.join(file)).unwrap_or_default());
    }
    let [before, now] = sides;
    let mut now = read(root, "now", &files, &now)?;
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
    for (name, was) in read(root, "before", &files, &before)? {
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
        } else if is.gated > was.gated {
            (
                format!("The change puts the test `{name}` under a `cfg`, which can skip it"),
                is.at,
            )
        } else {
            continue;
        };
        found(what, path.clone(), line, format!("{path}::{name}"))?;
    }
    for file in change.files(&[PLANTED])? {
        if !root.join(&file).exists() && change.before(&file)?.is_some() {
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

/// Returns the tests of `sources`, which are the files `files` on the side `side`, by their names.
fn read(
    root: &Path,
    side: &str,
    files: &[String],
    sources: &[String],
) -> Result<BTreeMap<String, Tests>, Failure> {
    let fails = |what: String| {
        Failure::new(
            "ast-grep",
            &what,
            "run `cargo xtask doctor --install`, and see that the files can be written",
        )
    };
    let folder = root.join(format!(
        "target/xtask/weakened-{}/{side}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).map_err(|error| fails(error.to_string()))?;
    for (place, text) in sources.iter().enumerate() {
        fs::write(folder.join(format!("{place}.rs")), text)
            .map_err(|error| fails(error.to_string()))?;
    }
    let ended = Command::new("ast-grep")
        .args(["scan", "--json=stream", "--inline-rules"])
        .arg(
            RULES
                .map(|rule| format!("language: rust\n{rule}{UTILS}"))
                .join("---\n"),
        )
        .arg(&folder)
        .env("PATH", pins::path(root)?)
        .current_dir(root)
        .output();
    let _ = fs::remove_dir_all(folder.parent().unwrap_or(&folder));
    let ended = ended.map_err(|error| fails(error.to_string()))?;
    // It exits 1 where it matches, since the rules are errors; it says nothing on standard error then.
    if !ended.stderr.is_empty() && ended.stdout.is_empty() {
        return Err(fails(String::from_utf8_lossy(&ended.stderr).into_owned()));
    }
    let mut all: BTreeMap<String, Tests> = BTreeMap::new();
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
        let tests = all
            .entry(text("/metaVariables/single/NAME/text").to_owned())
            .or_default();
        match text("/ruleId") {
            "test" => {
                tests.at = (
                    files.get(place).cloned().unwrap_or_default(),
                    u32::try_from(line + 1).unwrap_or(u32::MAX),
                );
                tests.count += 1;
            }
            "assert" | "panics" => tests.asserts += 1,
            _ => tests.gated += 1,
        }
    }
    // A function that is no test holds no assertion that counts.
    all.retain(|_, tests| tests.count > 0);
    Ok(all)
}
