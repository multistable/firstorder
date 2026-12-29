// SPDX-License-Identifier: Apache-2.0
//! What `explain` says of a rule, and what the list of rules points to.

use std::fs;
use std::path::Path;

use toml::{Table, Value};

use crate::tree::{ROOT, Tree, unread};

mod cases;
mod generators;
mod judged;

use judged::{COMMON, list};

/// `explain` prints a rule of ours as a finding of it, points to a tool's own page for a tool's rule, and refuses one that nothing names.
///
/// Scenario: one of ours by its id, the same by the lint that holds it, a lint of clippy's that no rule of ours is held by, the finding of ruff's formatter, ruff's name and ty's of code that does not parse, a rule of ty's, a word of the design system's programs, no rule at all, and a word that is no rule.
///
/// Expected behavior:
/// - ours prints the rule, why, its planted fault and what to do, at the first file that holds it; asked by the lint, it prints the lint's page too;
/// - clippy's prints its page alone;
/// - the formatter's names the commands that lay out every file of its two checks, which take no path of a finding, since that is from the root and theirs from `python/`;
/// - code that does not parse is pointed to its own message, and not to a rule of ruff's or ty's, which have none of it;
/// - a rule of ty's prints the command by which ty explains it;
/// - a word of the design system's programs says what each such word is of, and where the design rule of a board's stands;
/// - one with a gap says what it does not see;
/// - no rule lists ours, each as the command that explains it;
/// - the word exits 2, with what to give.
#[test]
fn a_rule_is_explained_by_what_the_list_says() {
    let tree = Tree::new("explain", "");
    let said = |rule: &str| {
        let said = tree.xtask(&format!("explain {rule}"));
        (said.exit, said.out)
    };
    let ours = "[NAME-005] Cargo.toml:1: A function takes no `bool` parameter: an enum names the choice, so that a call says what it chooses. Its findings carry the name of the lint that holds it: `clippy/fn_params_excessive_bools`. A fault that it refuses: `tools/xtask/planted/rust/fn_params_excessive_bools`. — fix: Replace the `bool` parameter with an enum of two named cases.\n";
    let page =
        |lint: &str| format!("https://rust-lang.github.io/rust-clippy/stable/index.html#{lint}\n");

    assert_eq!(said("NAME-005"), (Some(0), ours.to_owned()));
    assert_eq!(
        said("clippy/fn_params_excessive_bools"),
        (
            Some(0),
            ours.to_owned() + &page("fn_params_excessive_bools")
        )
    );
    assert_eq!(
        said("clippy/indexing_slicing"),
        (Some(0), page("indexing_slicing"))
    );
    let layout = "\nruff's formatter lays the file out otherwise: `uv run --directory python --locked ruff format` lays out every file under `python/` as the settings of `python/pyproject.toml` ask, and the same with `--config pyproject.toml ../packaging` every file under `packaging/`\n";
    let formatter = said("ruff/unformatted");
    assert_eq!(formatter.0, Some(0));
    assert!(formatter.1.ends_with(layout), "{}", formatter.1);
    let unparsed =
        "ruff could not read the file as Python: the message names what did not parse, and where\n";
    assert_eq!(said("ruff/invalid-syntax"), (Some(0), unparsed.to_owned()));
    let untyped = unparsed.replacen("ruff", "ty", 1);
    assert_eq!(said("ty/invalid-syntax"), (Some(0), untyped));
    let cast = "`uv run --directory python --locked ty explain rule redundant-cast` says what the rule asks, and why; `python/pyproject.toml` makes every rule of ty's an error\n";
    assert_eq!(said("ty/redundant-cast"), (Some(0), cast.to_owned()));
    let stale = "`stale` is a word of the design system's own programs, in `ui/tools/`: `stale` is a file that its sources write otherwise, `refused` a source, or a board's CSS, that a program does not take, for the reason that the message gives, and a word that opens with `board-` breaks the design rule that names it in `ui/design-system/canvases/drawing.md`\n";
    assert_eq!(said("ui/stale"), (Some(0), stale.to_owned()));
    let unseen = said("SECRET-001").1;
    assert!(unseen.contains(
        " It does not see: In `verify`, a secret that one commit adds and a later one takes out, "
    ));
    let unseen = " It does not see: A case of ours that a `use` names alone, without its set, and a form inside a macro but `matches!`. Nor a set of ours";
    assert!(said("SUM-001").1.contains(unseen));
    let (exit, listed) = said("");
    assert_eq!(exit, Some(0));
    assert!(listed.contains("\ncargo xtask explain NAME-005  # A function takes no "));
    assert!(!listed.contains("{most}"), "{listed}");
    let refused = tree.xtask("explain no-rule");
    assert_eq!((refused.exit, refused.out.as_str()), (Some(2), ""));
    let why = "No rule of ours and no tool's is named `no-rule`. — fix: ";
    assert!(refused.err.contains(why), "{}", refused.err);
}

/// What no judged rule sees is said of each judged rule once, after what that rule alone does not see, and of no rule that a program holds.
///
/// Scenario: each judged rule of this repository's list, of which there is one at least; and SUM-001, which a program holds, and whose entry states what it does not see.
///
/// Expected behavior:
/// - the entry of each judged rule states what that rule alone does not see, and `explain` says it, and then each sentence of what no judged rule sees, once;
/// - of SUM-001 it says none of those sentences.
#[test]
fn what_no_judged_rule_sees_is_said_once_of_each_and_of_no_other() {
    let tree = Tree::new("explain-common", "");
    let list = list();
    let explained = |id: &str| tree.xtask(&format!("explain {id}")).out;
    let times = |said: &str| -> Vec<usize> {
        let sentences = COMMON.split_inclusive(". ").map(str::trim);
        let counted = sentences.map(|sentence| said.matches(sentence).count());
        counted.collect()
    };
    let (judged, held): (Vec<_>, Vec<_>) = list
        .iter()
        .partition(|(_, entry)| entry.get("judged").is_some());

    assert!(!judged.is_empty(), "no rule of the list is judged");
    for (id, entry) in judged {
        let own = entry.get("unseen").and_then(Value::as_str);
        assert!(own.is_some(), "{id} states nothing that it does not see");
        let said = explained(id);
        let both = format!(" It does not see: {} {COMMON} — fix: ", own.unwrap());
        assert!(said.contains(&both), "{said}");
        assert_eq!(times(&said), [1, 1, 1], "{said}");
    }
    let (_, entry) = held.iter().find(|(id, _)| *id == "SUM-001").unwrap();
    let said = explained("SUM-001");
    let own = entry["unseen"].as_str().unwrap();
    assert!(said.contains(own), "{said}");
    assert_eq!(times(&said), [0, 0, 0], "{said}");
}

/// A design rule is explained from the design system's index, as the checkout holds it, and the tool's list of rules holds none.
///
/// Scenario: in a checkout with no index, a design rule is asked for, and the list of rules; then an index in the generator's shape, with four of its rows, is written, with the leaf of one, which cites it in a paragraph above its heading, and a rule held by a reader, one held by a test, one that the index does not list, the list, and one of the design system's lints are asked for.
///
/// Expected behavior:
/// - with no index, the design rule exits 2, and says that the checkout holds no index and what writes it; the list exits 0, holds ours, and says on its error why it lists no design rule;
/// - with the index, the rule held by a reader is said at the line of its heading in its leaf, below a paragraph that cites it, as held by a reader, with no planted fault; the one held by a test names the test, at the first line of a leaf that is not there;
/// - the one that the index does not list exits 2, and says so; the list names each design rule after ours;
/// - a lint of the stylesheets is a rule of ours, which names the design rules that it holds.
#[test]
fn a_design_rule_is_explained_from_the_design_systems_index() {
    let tree = Tree::new("explain-design", "");
    let fix = " — fix: Do as its leaf says, which says why; a design rule is changed in its leaf, and `pnpm --dir ui run gen` writes the index from it.\n";
    let absent = "`ui/design-system/design-rules.md`, the index of the design rules, is not in this checkout";
    let writes = "`pnpm --dir ui run gen` writes the index from them";

    let alone = tree.xtask("explain DS-RANGE-001");
    let unlisted = tree.xtask("explain");
    tree.write(
        "ui/design-system/design-rules.md",
        include_str!("design-rules.md"),
    );
    tree.write(
        "ui/design-system/foundations/range.md",
        "# Range\n\nA bar is drawn as DS-RANGE-001 says.\n\n### DS-RANGE-001 A value is drawn against where it should be\n",
    );
    let reader = tree.xtask("explain DS-RANGE-001");
    let test = tree.xtask("explain DS-COLOUR-001");
    let stray = tree.xtask("explain DS-RANGE-099");
    let listed = tree.xtask("explain");
    let lint = tree.xtask("explain no-looping-animation");

    assert_eq!((alone.exit, alone.out.as_str()), (Some(2), ""));
    assert!(
        alone.err.contains(absent) && alone.err.contains(writes),
        "{}",
        alone.err
    );
    assert_eq!(unlisted.exit, Some(0), "{}", unlisted.err);
    assert!(unlisted.out.contains("\ncargo xtask explain NAME-005  # "));
    let designs = "\ncargo xtask explain DS-";
    assert!(!unlisted.out.contains(designs), "{}", unlisted.out);
    let note = format!("note: no design rule is listed: {absent}; ");
    assert!(unlisted.err.starts_with(&note), "{}", unlisted.err);
    let read = format!(
        "[DS-RANGE-001] ui/design-system/foundations/range.md:5: A value is drawn against where it should be. It is held by a reader.{fix}"
    );
    assert_eq!((reader.exit, reader.out), (Some(0), read));
    let held = "[DS-COLOUR-001] ui/design-system/foundations/colour.md:1: Amber means a person is needed. It is held by the test \"the signal fills the kit's parts for a person alone\" in `ui/tools/tests/signal.test.ts`, over every design token";
    assert!(test.out.starts_with(held), "{}", test.out);
    assert!(test.out.ends_with(fix), "{}", test.out);
    assert_eq!((stray.exit, stray.out.as_str()), (Some(2), ""));
    let unknown = "`ui/design-system/design-rules.md` lists no design rule `DS-RANGE-099`. — fix: ";
    assert!(stray.err.contains(unknown), "{}", stray.err);
    assert_eq!((listed.exit, listed.err.as_str()), (Some(0), ""));
    let ours = listed.out.find("\ncargo xtask explain NAME-005  # ");
    let design = listed.out.find(
        "\ncargo xtask explain DS-RANGE-001  # A value is drawn against where it should be.\n",
    );
    assert!(ours.is_some() && design > ours, "{}", listed.out);
    let rows = listed
        .out
        .lines()
        .filter(|line| line.starts_with("cargo xtask explain DS-"));
    assert_eq!(rows.count(), 4, "{}", listed.out);
    assert_eq!(lint.exit, Some(0), "{}", lint.err);
    let sheet = "[no-looping-animation] tools/xtask/rules/no-looping-animation.css.yml:1: No stylesheet under `ui/` moves by an animation, or for a time of its own";
    assert!(lint.out.starts_with(sheet), "{}", lint.out);
    assert!(
        lint.out.contains("(`DS-MOTION-001`, `DS-AGENT-002`)"),
        "{}",
        lint.out
    );
}

/// A file of the design system that cannot be read is a failure of what reads it, and of no other rule.
///
/// Scenario: with an index of the design rules and a leaf of it, a design rule is asked for while nobody may open the leaf, and then the index; and while nobody may open the index, the list is asked for, and a rule of ours.
///
/// Expected behavior:
/// - the design rule exits 2 each time, prints nothing, and says in one line that the file cannot be read, and to see that it can be;
/// - the list holds ours, says the same of the index, and exits 2;
/// - the rule of ours is said, and exits 0.
#[test]
fn a_design_rule_whose_file_cannot_be_read_is_not_explained() {
    let tree = Tree::new("explain-unread", "");
    let [index, leaf] =
        ["design-rules.md", "foundations/range.md"].map(|file| format!("ui/design-system/{file}"));
    tree.write(&index, include_str!("design-rules.md"));
    tree.write(&leaf, "### DS-RANGE-001 A value\n");
    let asked = |file: &str, line: &str| tree.closed(file, || tree.xtask(line)).whole();

    let said = [&leaf, &index].map(|file| asked(file, "explain DS-RANGE-001"));
    let (exit, listed, err) = asked(&index, "explain");
    let ours = asked(&index, "explain NAME-005");

    assert_eq!(said, [unread(&leaf), unread(&index)]);
    let (_, _, line) = unread(&index);
    assert_eq!((exit, err), (Some(2), line));
    assert!(listed.contains("\ncargo xtask explain NAME-005  # "));
    assert_eq!((ours.0, ours.2), (Some(0), String::new()));
    assert!(ours.1.starts_with("[NAME-005] "), "{}", ours.1);
}

/// A design rule's heading is the line that opens with `### ` and its id, outside a fence of code, as the design system's generator reads its leaves.
///
/// Scenario: with the index, three leaves each cite a rule on a line that starts with `#` above the rule's own heading: an earlier rule's heading whose title cites it; a rule's heading, `### <id>`, shown inside a fence of code; a heading of a deeper level that opens with the id, and a heading whose first word holds the id after other letters. The fenced line and the deeper heading are each refused by one check alone: the fence, and the heading's level.
///
/// Expected behavior:
/// - each rule is said at the line of its own heading, and at none of the lines that cite it.
#[test]
fn a_design_rule_is_said_at_its_own_heading_alone() {
    let tree = Tree::new("explain-heading", "");
    tree.write(
        "ui/design-system/design-rules.md",
        include_str!("design-rules.md"),
    );
    tree.write(
        "ui/design-system/foundations/range.md",
        "# Range\n\n### DS-RANGE-002 A trend is drawn as DS-RANGE-001 draws a value\n\n### DS-RANGE-001 A value is drawn against where it should be\n",
    );
    tree.write(
        "ui/design-system/foundations/motion.md",
        "# Motion\n\n```md\n### DS-MOTION-001 is how a leaf writes the rule\n**Held by:** the lint `no-looping-animation`.\n```\n\n### DS-MOTION-001 Nothing loops\n",
    );
    tree.write(
        "ui/design-system/patterns/agent.md",
        "# Agent\n\n#### DS-AGENT-002 as a lamp\n\n### XDS-AGENT-002 is no id\n\n### DS-AGENT-002 An agent at work shows five things\n",
    );
    let at = |rule: &str| {
        let said = tree.xtask(&format!("explain {rule}"));
        let place = said.out.split(": ").next().unwrap_or_default().to_owned();
        (said.exit, place)
    };

    let said = [at("DS-RANGE-001"), at("DS-MOTION-001"), at("DS-AGENT-002")];

    let heading = |place: &str| (Some(0), place.to_owned());
    assert_eq!(
        said,
        [
            heading("[DS-RANGE-001] ui/design-system/foundations/range.md:5"),
            heading("[DS-MOTION-001] ui/design-system/foundations/motion.md:8"),
            heading("[DS-AGENT-002] ui/design-system/patterns/agent.md:7"),
        ]
    );
}

/// A number that a tool's settings must repeat is the one that the rule gives.
///
/// Scenario: `most` of the two rules that another tool holds is read beside that tool's settings.
///
/// Expected behavior:
/// - the pattern and the message of ast-grep's rule say the first, and so does oxlint's setting;
/// - nextest ends a test after the second.
#[test]
fn a_tool_is_set_to_the_number_that_the_rule_gives() {
    let root = Path::new(ROOT);
    let read = |path: &str| fs::read_to_string(root.join(path)).unwrap();
    let rules: Table = toml::from_str(&read("tools/xtask/rules.toml")).unwrap();
    let most = |rule: &str| rules[rule]["most"].as_integer().unwrap();

    let long = read("tools/xtask/rules/STRUCT-001.yml");
    let lines = most("STRUCT-001");
    assert!(long.contains(&format!(
        "\nmessage: The file holds more than {lines} lines.\n"
    )));
    assert!(long.contains(&format!("){{{lines}}}\\s*\\S'\n")), "{long}");
    let oxlint = read(".oxlintrc.jsonc");
    let setting = format!("\"eslint/max-lines\": [\"error\", {{ \"max\": {lines} }}]");
    assert!(oxlint.contains(&setting), "{oxlint}");
    let tests: Table = toml::from_str(&read(".config/nextest.toml")).unwrap();
    let slow = &tests["profile"]["default"]["slow-timeout"];
    let seconds = format!("{}s", most("TEST-027"));
    assert_eq!(slow["period"].as_str(), Some(&*seconds));
    assert_eq!(slow["terminate-after"].as_integer(), Some(1));
}

/// Every rule of the list points to what is there.
///
/// Scenario: each entry's files and its planted fault are looked up from the repository's root.
///
/// Expected behavior:
/// - each entry states the files that hold it, and each is there; or it is a judged rule's, which states its scopes and no such file, since `gen --check` holds those that are written from them;
/// - each planted fault is a folder, or a test that its file holds; a judged rule's is the folder of its cases.
#[test]
fn every_rule_names_what_holds_it_and_a_fault_that_it_refuses() {
    let root = Path::new(ROOT);
    let rules = fs::read_to_string(root.join("tools/xtask/rules.toml")).unwrap();
    let rules: Table = toml::from_str(&rules).unwrap();

    for (id, entry) in rules {
        let stated = |key: &str| entry.get(key).and_then(|key| key.as_array());
        let (held, judged) = (stated("held"), stated("judged"));
        assert_eq!(held.is_some(), judged.is_none(), "{id}: what holds it");
        for held in held.into_iter().flatten() {
            assert!(
                root.join(held.as_str().unwrap()).is_file(),
                "{id}: {held:?}"
            );
        }
        let case = entry["case"].as_str().unwrap();
        let there = case.split_once("::").map_or_else(
            || root.join(case).is_dir(),
            |(file, test)| {
                let text = fs::read_to_string(root.join(file)).unwrap_or_default();
                // A test that waits on a store is an `async fn`.
                ["", "async "]
                    .iter()
                    .any(|form| text.contains(&format!("\n{form}fn {test}() {{")))
            },
        );
        assert!(there, "{id}: {case}");
        // A planted case is the rule's own: its folder by its id, or a crate that names it, and it holds a fault.
        let faulted = |folder: &str, mark: &str| {
            let files = fs::read_dir(root.join(folder))
                .into_iter()
                .flatten()
                .flatten();
            let mut texts = files.map(|file| fs::read_to_string(file.path()).unwrap_or_default());
            texts.any(|text| {
                let lists = |line: &str| {
                    let (_, said) = line.split_once(mark)?;
                    let (rules, _) = said.split_once(": ")?;
                    let rules = rules.split(", shown at ").next()?;
                    Some(rules.split(" and ").any(|rule| rule.trim() == id))
                };
                // A file of a rule's folder is its fault, where it does not say that it is none.
                let named = mark.is_empty() || text.lines().any(|line| lists(line) == Some(true));
                named && !text.contains("No fault: ")
            })
        };
        let program = ["rust", "typescript", "css"]
            .iter()
            .find_map(|faults| case.strip_prefix(&format!("tools/xtask/planted/{faults}/")));
        if let Some(rule) = program {
            // Or the folder of a lint that holds it, which its findings show.
            let shown = entry
                .get("shown")
                .and_then(|shown| shown.as_array())
                .into_iter()
                .flatten();
            let mut lints = shown.filter_map(|lint| lint.as_str()?.split_once('/'));
            let own = rule == id || lints.any(|(_, lint)| lint == rule);
            assert!(own, "{id}: its case is another rule's");
            assert!(faulted(case, ""), "{id}: no fault is planted in `{case}`");
        } else if case.starts_with("tools/xtask/planted/crates/") {
            let mark = "The fault of ";
            let crates = fs::read_dir(root.join(case))
                .into_iter()
                .flatten()
                .flatten();
            let deep = crates
                .filter(|one| one.path().is_dir())
                .any(|one| faulted(one.path().to_str().unwrap(), mark));
            assert!(
                faulted(case, mark) || deep,
                "{id}: no crate of `{case}` names it"
            );
        }
    }
}
