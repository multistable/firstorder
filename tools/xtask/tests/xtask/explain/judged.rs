// SPDX-License-Identifier: Apache-2.0
//! The judged rules, which a model is asked as advice: what `explain` says of one, the rule files that `gen` writes from it, and its cases. No test here asks a model.

use std::collections::{BTreeMap, BTreeSet};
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
pub(super) struct Case {
    /// Its file, from the rule's folder, with `::` and the unit's name after it where the unit is no whole file.
    pub(super) unit: String,
    /// Its label.
    expect: Expect,
    /// Where its text is from.
    from: String,
    /// The page that it is judged by, at the commit at which it was labelled, where its scope shows the model one.
    pub(super) page: Option<String>,
    /// Why it is labelled so.
    why: String,
}

/// The cases of one rule.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Cases {
    /// Each case.
    pub(super) case: Vec<Case>,
}

/// Returns the list of rules as the repository holds it.
pub(super) fn list() -> Table {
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

/// Returns what is wrong with the `page` that a case states, where its scope shows the model the page `context`, or none.
fn fault_of_page(context: Option<&str>, page: Option<&str>) -> Option<String> {
    match (context, page) {
        (None, None) => None,
        (None, Some(_)) => Some("states a `page`, and its scope shows none".to_owned()),
        (Some(context), page) => {
            let commit = page.and_then(|page| page.strip_prefix(context)?.strip_prefix(" at "));
            let named = commit.is_some_and(|commit| !commit.is_empty());
            (!named).then(|| format!("does not state its `page`, `{context} at <commit>`"))
        }
    }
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
        let context = scope.get("context").and_then(Value::as_str);
        match folder_of_cases(files) {
            Some(cases) => scopes.push((cases, context, Vec::new())),
            None => faults.push(format!("`{files}` is a `where` in another form")),
        }
        if let Some(page) = context.filter(|page| read(page).is_none()) {
            faults.push(format!("the page `{page}` of a scope is not there"));
        }
    }
    let mut units = BTreeSet::new();
    for case in &listed.case {
        let unit = &case.unit;
        if !units.insert(unit) {
            faults.push(format!("`{unit}` is listed twice"));
        }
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
        let scope = scopes.iter_mut().find(|(cases, ..)| Some(*cases) == above);
        match scope {
            Some((_, context, labels)) => {
                labels.push(case.expect);
                let fault = fault_of_page(*context, case.page.as_deref());
                faults.extend(fault.map(|fault| format!("`{unit}` {fault}")));
            }
            None => faults.push(format!("`{unit}` is under no scope's `where`")),
        }
    }
    for (cases, _, labels) in scopes {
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
/// - none has a fault: its `cases.toml` reads, each case's file is there and holds the function that it names, none is listed twice, each says where it is from and why it is labelled so, each lies under a scope's `where`, and states the page that its scope shows the model, at a commit, where it shows one, which is there, and no page where it shows none; and each scope has a case that should be reported and one that holds.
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
/// Scenario: a rule with one scope and two cases, one of each label, which has no fault; then the same with one thing changed at a time: the rule's `case` names another folder; `cases.toml` holds a label that is none; the scope's `where` is a glob alone; a case's file is gone; a case names a function that its file does not hold; a case does not say why; a case is listed twice; a case states a page, which its scope does not show; a case lies in a folder below; and the only case that should be reported is labelled as one that holds, and the other way round.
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
    let again = cases.to_owned() + cases.split_inclusive("\"It is.\"\n").next().unwrap();
    assert_eq!(found(entry, &again), ["`a-1.rs::A::of` is listed twice"]);
    assert_eq!(
        planted("\"So.\"", "\"So.\"\npage = \"a.md at 1\""),
        ["`a-2.rs` states a `page`, and its scope shows none"]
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

/// A case whose scope shows the model a page states that page, at the commit at which it was labelled, since a page that changes may turn a label.
///
/// Scenario: a rule with two scopes, `a` and `b`, each with a page and a case of each label, each stating its scope's page at a commit; then the same with one thing changed at a time: a case of `b` states no page, states the page of `a`, states its page with no commit, or states it with an empty one; and the page of `b` is one that is not there, which its cases state too.
///
/// Expected behavior:
/// - the first has no fault;
/// - each other has one, which names the case, and the page that it should state; or the page that is not there.
#[test]
fn a_case_states_the_page_that_its_scope_shows() {
    let scope = |name: &str| {
        format!(
            "[[judged]]\neach = \"file\"\nwhere = \"{{crates/{name}/**/*.rs,tools/semantic/ONE-001/{name}/*.rs}}\"\ncontext = \"docs/{name}.md\"\n"
        )
    };
    let case = |name: &str, unit: &str, expect: &str| {
        format!(
            "[[case]]\nunit = \"{name}/{unit}.rs\"\nexpect = \"{expect}\"\nfrom = \"a.rs at 1\"\npage = \"docs/{name}.md at 1\"\nwhy = \"So.\"\n"
        )
    };
    let entry = format!(
        "case = \"tools/semantic/ONE-001\"\n{}{}",
        scope("a"),
        scope("b")
    );
    let cases = [
        case("a", "1", "reported"),
        case("a", "2", "holds"),
        case("b", "1", "reported"),
        case("b", "2", "holds"),
    ];
    let found = |entry: &str, cases: &str| {
        let entry = Value::Table(toml::from_str(entry).unwrap());
        faults("ONE-001", &entry, |path| match path {
            "tools/semantic/ONE-001/cases.toml" => Some(cases.to_owned()),
            "docs/c.md" => None,
            _ => Some(String::new()),
        })
    };
    let planted = |to: &str| {
        let last = cases[3].replace("page = \"docs/b.md at 1\"\n", to);
        assert_ne!(last, cases[3]);
        found(&entry, &(cases[..3].concat() + &last))
    };
    let lacks = ["`b/2.rs` does not state its `page`, `docs/b.md at <commit>`"];

    assert_eq!(found(&entry, &cases.concat()), Vec::<String>::new());
    assert_eq!(planted(""), lacks);
    assert_eq!(planted("page = \"docs/a.md at 1\"\n"), lacks);
    assert_eq!(planted("page = \"docs/b.md\"\n"), lacks);
    assert_eq!(planted("page = \"docs/b.md at \"\n"), lacks);
    let [there, here] = [entry.clone(), cases.concat()].map(|text| text.replace("b.md", "c.md"));
    assert_eq!(
        found(&there, &here),
        ["the page `docs/c.md` of a scope is not there"]
    );
}

/// Returns those of `paths`, each from the root, that a tool holds the rule `id` by, or that plant a fault of it for one: a file of `tools/xtask/rules/` by its name, and a file below `tools/xtask/planted/` in a folder of its name.
fn held_still<'a>(id: &str, paths: &'a [String]) -> Vec<&'a str> {
    let holds = |path: &str| {
        let rule = path.strip_prefix("tools/xtask/rules/");
        let planted = path.strip_prefix("tools/xtask/planted/");
        rule.is_some_and(|name| name.split('.').next() == Some(id))
            || planted.is_some_and(|below| below.split('/').rev().skip(1).any(|part| part == id))
    };
    let paths = paths.iter().map(String::as_str);
    paths.filter(|path| holds(path)).collect()
}

/// Returns each file below `folder`, by its path from `root`.
pub(super) fn below(root: &Path, folder: &str) -> Vec<String> {
    let mut files = Vec::new();
    for entry in fs::read_dir(root.join(folder)).unwrap() {
        let entry = entry.unwrap();
        let path = format!("{folder}/{}", entry.file_name().to_str().unwrap());
        if entry.file_type().unwrap().is_dir() {
            files.extend(below(root, &path));
        } else {
            files.push(path);
        }
    }
    files
}

/// A judged rule is a model's to judge alone: no rule file of a tool's holds it still, and no fault of it is planted for one, so that what the list says of who holds a rule is so.
///
/// Scenario: each judged rule of this repository's list, beside each file of `tools/xtask/rules/` and `tools/xtask/planted/`; then the rule ONE-001, beside planted paths: two rule files of its own, a fault in its folder and one deeper in its folder; and the rule file of ONE-0012, one of another rule whose name holds the id later, a planted file of the id's name in no such folder, and the rule's folder of cases.
///
/// Expected behavior:
/// - no rule of the list is held still by any;
/// - the first four hold ONE-001 still, and none of the others does.
#[test]
fn no_tool_holds_a_judged_rule_still() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let folders = ["tools/xtask/rules", "tools/xtask/planted"];
    let files: Vec<String> = folders
        .iter()
        .flat_map(|folder| below(&root, folder))
        .collect();
    let judged = list()
        .into_iter()
        .filter(|(_, entry)| entry.get("judged").is_some());
    let planted = [
        "tools/xtask/rules/ONE-001.yml",
        "tools/xtask/rules/ONE-001.typescript.yml",
        "tools/xtask/planted/rust/ONE-001/fault.rs",
        "tools/xtask/planted/ui/kit/ONE-001/a/fault.ts",
        "tools/xtask/rules/ONE-0012.yml",
        "tools/xtask/rules/TWO-001.ONE-001.yml",
        "tools/xtask/planted/rust/TWO-001/ONE-001",
        "tools/semantic/ONE-001/a-1.rs",
    ]
    .map(str::to_owned);

    for (id, _) in judged {
        assert_eq!(held_still(&id, &files), Vec::<&str>::new(), "{id}");
    }
    assert_eq!(held_still("ONE-001", &planted), planted[..4]);
}

/// What `explain` says that no judged rule sees, with the floor of every judged rule.
const COMMON: &str = "Of any judged rule, a break to which the model gives a probability of 0.70 or less is not reported, so that a file of which nothing is said is not shown to keep the rule. Nor is a file asked that perch passes over: one that says in its first 40 lines that it is generated, one that a `.gitattributes` calls generated or vendored, and one below a folder whose name perch takes for a build's or a dependency's, `build`, `coverage`, `dist`, `node_modules`, `out`, `target`, `vendor`, `third_party`, `third-party`, `thirdparty` and `3rdparty` among them, with more that open with a dot or that other languages' tools make. A change can keep its own code from being asked so.";

/// `explain` says of a judged rule what a model is asked it of, and where its cases are, in place of a fault that it refuses; and, after what it does not see itself, what no judged rule sees.
///
/// Scenario: TEST-028, which has one scope, and WORD-004, which has four, each with a page; what each says is read from the list, and what is said of both is written out here.
///
/// Expected behavior:
/// - each exits 0, and prints the rule as a finding at its first rule file: its sentence word for word, why, each of its scopes in turn, its cases, what it does not see, what no judged rule sees, with the floor of 0.70, and what to do.
#[test]
fn a_judged_rule_is_explained_by_its_scopes_and_its_cases() {
    let list = list();
    let expected = |id: &str, file: &str, scopes: &str| {
        let text = |key: &str| list[id][key].as_str().unwrap();
        format!(
            "[{id}] {file}:1: {}, {}. It is for a model to judge, as advice that gates nothing, {scopes}. Its cases: `tools/semantic/{id}`. It does not see: {} {COMMON} — fix: {}\n",
            text("rule").trim_end_matches('.'),
            text("because"),
            text("unseen"),
            text("fix")
        )
    };
    let one = "of each test of `{crates/**/*.rs,tools/semantic/TEST-028/*.rs}`, with its calls";
    let four = ["access", "board", "flow", "landing"].map(|context| {
        format!("of each file of `{{crates/contexts/{context}/**/*.rs,tools/semantic/WORD-004/{context}/*.rs}}`, with `docs/spec/{context}.md`")
    });
    let tree = Tree::new("explain-judged", "");

    let said = ["TEST-028", "WORD-004"].map(|id| {
        let said = tree.xtask(&format!("explain {id}"));
        (said.exit, said.out)
    });

    let word = expected(
        "WORD-004",
        ".perch/rules/WORD-004.access.yaml",
        &four.join("; "),
    );
    assert_eq!(
        said,
        [(Some(0), expected("TEST-028", FILE, one)), (Some(0), word)]
    );
}

/// A rule file that is not what its judged rule writes is stale, and `gen` writes it again.
///
/// Scenario: in a repository whose guides keep every rule, where a `cargo` that does nothing stands for the program that writes the schemas, `gen` runs; then one thing is changed at a time: the rule file is taken away, its gate is turned on, a link to an equal copy stands in its place, and a file that no judged rule writes stands beside it. After each, `gen --check` runs, then `gen`, then `gen --check`. At the last, a folder stands beside it, and then one in its own place.
///
/// Expected behavior:
/// - `gen` writes the rule file, with the rule's sentence in it, and then nothing is stale;
/// - each change is one finding of `gen`, at the file's place, and the check exits 1; `gen` then writes the file as it was or removes the stray one, leaves the copy that the link pointed at as it was, and nothing is stale;
/// - each folder is one finding too, and in the rule file's own place no other is said of the file; `gen` exits 2, naming the folder alone, and leaves it.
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

    fresh("none yet");
    let written = tree.read(FILE);
    tree.run(&format!("rm {FILE}"));
    stale(&here);
    fresh("missing");
    assert_eq!(tree.read(FILE), written);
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
    let folder = |path: &str| {
        stale(&format!("[gen] {path}:1"));
        let left = tree.xtask("gen");
        assert_eq!(left.exit, Some(2), "{}", left.err);
        let says = format!("`gen` leaves `{path}`, which no source writes");
        assert!(left.err.contains(&says), "{}", left.err);
        assert_eq!(tree.run(&format!("test -d {path}")).exit, Some(0));
        tree.run(&format!("rmdir {path}"));
    };
    folder(".perch/rules/mine");
    tree.run(&format!("rm {FILE}"));
    tree.run(&format!("mkdir {FILE}"));
    folder(FILE);
}
