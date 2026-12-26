// SPDX-License-Identifier: Apache-2.0
//! The judged rules, which a model is asked as advice: what `explain` says of one, the rule files that `gen` writes from it, and its cases. No test here asks a model.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::Deserialize;
use toml::{Table, Value};

use crate::guides::guides;
use crate::tree::Tree;

/// The rule file of TEST-028, from the root.
const FILE: &str = ".perch/rules/TEST-028.yaml";

/// What a model that is asked a case's rule should say of the case.
#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Expect {
    /// It breaks the rule.
    Reported,
    /// It keeps the rule.
    Holds,
}

/// One case, as `cases.toml` states it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    /// Its file, from the rule's folder, with `::` and the unit's name after it where the unit is no whole file.
    unit: String,
    /// Its label.
    expect: Expect,
    /// Where its text is from.
    from: String,
    /// Why it is labelled so.
    why: String,
}

/// The cases of one rule.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cases {
    /// Each case.
    case: Vec<Case>,
}

/// Returns the list of rules as the repository holds it.
fn list() -> Table {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join("rules.toml")).unwrap();
    toml::from_str(&text).unwrap()
}

/// Returns the folder of the cases that a scope's `where` takes, or none where `files` is not in the one form that is read here: `{<folder>/**/*.rs,<folder of cases>/*.rs}`.
fn folder_of_cases(files: &str) -> Option<&str> {
    let both = files.strip_prefix('{')?.strip_suffix("/*.rs}")?;
    let (code, cases) = both.split_once("/**/*.rs,")?;
    let plain = |folder: &str| !folder.is_empty() && !folder.contains(['*', '?', '{', '}', ',']);
    (plain(code) && plain(cases)).then_some(cases)
}

/// Returns what is wrong with the cases of the judged rule `id`, each as a sentence, where `read` gives the text of a file by its path from the root.
fn faults(id: &str, entry: &Value, read: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let folder = format!("tools/semantic/{id}");
    if entry["case"].as_str() != Some(&folder) {
        return vec![format!("the rule's `case` is not `{folder}`")];
    }
    let listed = read(&format!("{folder}/cases.toml")).unwrap_or_default();
    let listed: Cases = match toml::from_str(&listed) {
        Ok(cases) => cases,
        Err(error) => return vec![format!("`cases.toml` does not read: {}", error.message())],
    };
    let mut faults = Vec::new();
    let mut scopes = Vec::new();
    for scope in entry["judged"].as_array().unwrap() {
        let files = scope["where"].as_str().unwrap();
        match folder_of_cases(files) {
            Some(cases) => scopes.push((cases, Vec::new())),
            None => faults.push(format!("`{files}` is a `where` in another form")),
        }
    }
    for case in &listed.case {
        let unit = &case.unit;
        let (file, named) = unit
            .split_once("::")
            .map_or((unit.as_str(), None), |(file, named)| (file, Some(named)));
        let path = format!("{folder}/{file}");
        match (read(&path), named) {
            (None, _) => faults.push(format!("`{unit}` has no file")),
            (Some(text), Some(named)) => {
                let named = named.rsplit("::").next().unwrap_or(named);
                let opens = ["(", "<"].map(|then| format!("fn {named}{then}"));
                if !opens.iter().any(|open| text.contains(open)) {
                    faults.push(format!("`{unit}` names no function of its file"));
                }
            }
            (Some(_), None) => {}
        }
        if case.from.is_empty() || case.why.is_empty() {
            faults.push(format!("`{unit}` does not say where it is from, or why"));
        }
        let above = path.rsplit_once('/').map(|(above, _)| above);
        let scope = scopes.iter_mut().find(|(cases, _)| Some(*cases) == above);
        match scope {
            Some((_, labels)) => labels.push(case.expect),
            None => faults.push(format!("`{unit}` is under no scope's `where`")),
        }
    }
    for (cases, labels) in scopes {
        for label in [Expect::Reported, Expect::Holds] {
            if !labels.contains(&label) {
                faults.push(format!("no case under `{cases}` is labelled {label:?}"));
            }
        }
    }
    faults
}

/// Each judged rule has cases that a model can be asked, of both labels, for each of its scopes.
///
/// Scenario: each judged rule of this repository's list, of which there is one at least, is read with its folder under `tools/semantic/`.
///
/// Expected behavior:
/// - none has a fault: its `cases.toml` reads, each case's file is there and holds the function that it names, each says where it is from and why it is labelled so, each lies under a scope's `where`, and each scope has a case that should be reported and one that holds.
#[test]
fn each_judged_rule_has_cases_of_both_labels_for_each_scope() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let judged: Vec<(String, Value)> = list()
        .into_iter()
        .filter(|(_, entry)| entry.get("judged").is_some())
        .collect();

    assert!(!judged.is_empty(), "no rule of the list is judged");
    for (id, entry) in &judged {
        let found = faults(id, entry, |path| fs::read_to_string(root.join(path)).ok());
        assert_eq!(found, Vec::<String>::new(), "{id}");
    }
}

/// Each way in which a judged rule's cases can be wrong is found, and found alone.
///
/// Scenario: a rule with one scope and two cases, one of each label, which has no fault; then the same with one thing changed at a time: the rule's `case` names another folder; `cases.toml` holds a label that is none; the scope's `where` is a glob alone; a case's file is gone; a case names a function that its file does not hold; a case does not say why; a case lies in a folder below; and the only case that should be reported is labelled as one that holds, and the other way round.
///
/// Expected behavior:
/// - the first has no fault;
/// - each other has its own fault. Where the `where` is in another form, no case lies under one, and where a case lies elsewhere, its label counts for no scope: each such fault is said beside the first.
#[test]
fn a_planted_fault_of_a_judged_rule_s_cases_is_found() {
    let entry = "case = \"tools/semantic/ONE-001\"\n[[judged]]\neach = \"method\"\nwhere = \"{crates/**/*.rs,tools/semantic/ONE-001/*.rs}\"\n";
    let cases = "[[case]]\nunit = \"a-1.rs::A::of\"\nexpect = \"reported\"\nfrom = \"a.rs:1 at 1\"\nwhy = \"It is.\"\n[[case]]\nunit = \"a-2.rs\"\nexpect = \"holds\"\nfrom = \"a.rs:2 at 1\"\nwhy = \"So.\"\n";
    let found = |entry: &str, cases: &str| {
        let files = BTreeMap::from([
            ("tools/semantic/ONE-001/cases.toml", cases),
            ("tools/semantic/ONE-001/a-1.rs", "    fn of<T>() {}\n"),
            ("tools/semantic/ONE-001/a-2.rs", "fn b() {}\n"),
            ("tools/semantic/ONE-001/c/a-2.rs", "fn b() {}\n"),
        ]);
        let entry: Value = Value::Table(toml::from_str(entry).unwrap());
        faults("ONE-001", &entry, |path| {
            files.get(path).map(|text| (*text).to_owned())
        })
    };
    let planted = |from: &str, to: &str| {
        let [there, here] = [entry, cases].map(|text| text.replace(from, to));
        assert_ne!((&*there, &*here), (entry, cases), "{from}");
        found(&there, &here)
    };

    assert_eq!(found(entry, cases), Vec::<String>::new());
    assert_eq!(
        planted("case = \"tools/semantic/ONE-001", "case = \"tools"),
        ["the rule's `case` is not `tools/semantic/ONE-001`"]
    );
    assert_eq!(
        planted("\"holds\"", "\"kept\""),
        ["`cases.toml` does not read: unknown variant `kept`, expected `reported` or `holds`"]
    );
    assert_eq!(
        planted(
            "{crates/**/*.rs,tools/semantic/ONE-001/*.rs}",
            "tools/semantic/ONE-001/*.rs"
        ),
        [
            "`tools/semantic/ONE-001/*.rs` is a `where` in another form",
            "`a-1.rs::A::of` is under no scope's `where`",
            "`a-2.rs` is under no scope's `where`",
        ]
    );
    assert_eq!(planted("a-2.rs", "a-3.rs"), ["`a-3.rs` has no file"]);
    assert_eq!(
        planted("::A::of", "::A::off"),
        ["`a-1.rs::A::off` names no function of its file"]
    );
    assert_eq!(
        planted("\"So.\"", "\"\""),
        ["`a-2.rs` does not say where it is from, or why"]
    );
    let none = |label: &str| format!("no case under `tools/semantic/ONE-001` is labelled {label}");
    assert_eq!(
        planted("a-2.rs", "c/a-2.rs"),
        [
            "`c/a-2.rs` is under no scope's `where`".to_owned(),
            none("Holds")
        ]
    );
    assert_eq!(planted("\"reported\"", "\"holds\""), [none("Reported")]);
    assert_eq!(planted("\"holds\"", "\"reported\""), [none("Holds")]);
}

/// `explain` says of a judged rule what a model is asked it of, and where its cases are, in place of a fault that it refuses.
///
/// Scenario: TEST-028, whose sentence is read from the list.
///
/// Expected behavior:
/// - it exits 0, and prints the rule as a finding at its rule file: its sentence word for word, why, its scope, its cases, what it does not see and what to do.
#[test]
fn a_judged_rule_is_explained_by_its_scopes_and_its_cases() {
    let list = list();
    let text = |key: &str| list["TEST-028"][key].as_str().unwrap().to_owned();
    let rule = text("rule");
    let expected = format!(
        "[TEST-028] {FILE}:1: {}, {}. It is for a model to judge, as advice that gates nothing, of each test of `{{crates/**/*.rs,tools/semantic/TEST-028/*.rs}}`, with its calls. Its cases: `tools/semantic/TEST-028`. It does not see: {} — fix: {}\n",
        rule.trim_end_matches('.'),
        text("because"),
        text("unseen"),
        text("fix")
    );

    let said = Tree::new("explain-judged", "").xtask("explain TEST-028");

    assert_eq!((said.exit, said.out), (Some(0), expected), "{}", said.err);
}

/// A rule file that is not what its judged rule writes is stale, and `gen` writes it again.
///
/// Scenario: in a repository whose guides keep every rule, where a `cargo` that does nothing stands for the program that writes the schemas, `gen` runs; then one thing is changed at a time: the rule file is taken away, its gate is turned on, a link to an equal copy stands in its place, and a file that no judged rule writes stands beside it. After each, `gen --check` runs, then `gen`, then `gen --check`. At the last, a folder stands beside it.
///
/// Expected behavior:
/// - `gen` writes the rule file, with the rule's sentence in it, and then nothing is stale;
/// - each change is one finding of `gen`, at the file's place, and the check exits 1; `gen` then writes the file as it was or removes the stray one, leaves the copy that the link pointed at as it was, and nothing is stale;
/// - the folder is a finding too; `gen` exits 2, naming it, and leaves it.
#[test]
fn a_rule_file_that_its_judged_rule_does_not_write_is_stale() {
    let tree = guides("judged-gen", &[]);
    tree.run("ln -s /usr/bin/true cargo");
    let stale = |place: &str| {
        let said = tree.xtask("gen --check");
        let places: Vec<&str> = said
            .out
            .lines()
            .map(|line| line.split(": ").next().unwrap())
            .collect();
        assert_eq!((said.exit, places), (Some(1), vec![place]), "{}", said.err);
    };
    let fresh = |what: &str| {
        let wrote = tree.xtask("gen");
        assert_eq!(wrote.exit, Some(0), "{what}: {}", wrote.err);
        let said = tree.xtask("gen --check");
        assert_eq!(
            (said.exit, said.out.as_str()),
            (Some(0), ""),
            "{what}: {}",
            said.err
        );
    };
    let here = format!("[gen] {FILE}:1");

    stale(&here);
    fresh("missing");
    let written = tree.read(FILE);
    let sentence = list()["TEST-028"]["rule"]
        .as_str()
        .unwrap()
        .replace('"', "\\\"");
    assert!(
        written.contains(&format!("\"ensure\": \"{sentence}\"\n")),
        "{written}"
    );

    let gated = written.replace("\"gate\": false", "\"gate\": true");
    assert_ne!(gated, written);
    tree.write(FILE, &gated);
    stale(&here);
    fresh("gated");
    assert_eq!(tree.read(FILE), written);

    tree.write("copy.yaml", &written);
    tree.run(&format!("ln -sf ../../copy.yaml {FILE}"));
    stale(&here);
    fresh("linked");
    assert_eq!(tree.run(&format!("test -L {FILE}")).exit, Some(1));
    assert_eq!(
        (tree.read(FILE), tree.read("copy.yaml")),
        (written.clone(), written)
    );

    tree.write(".perch/rules/mine.yaml", "[]\n");
    stale("[gen] .perch/rules/mine.yaml:1");
    fresh("stray");
    assert_eq!(tree.run("test -e .perch/rules/mine.yaml").exit, Some(1));

    tree.run("mkdir .perch/rules/mine");
    stale("[gen] .perch/rules/mine:1");
    let left = tree.xtask("gen");
    assert_eq!(left.exit, Some(2), "{}", left.err);
    assert!(
        left.err.contains("`gen` leaves `.perch/rules/mine`, "),
        "{}",
        left.err
    );
    assert_eq!(tree.run("test -d .perch/rules/mine").exit, Some(0));
}
