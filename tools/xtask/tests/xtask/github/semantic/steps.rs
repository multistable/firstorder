// SPDX-License-Identifier: Apache-2.0
//! The scripts of the steps of `semantic.yml`, each run by the shell that the workflow names, with no key and no network: a link to `sh` stands where the pinned Node does, and a script of its own where perch's does.

use std::fs;
use std::path::Path;

use serde_json::Value;

use super::COPY;
use crate::tree::{Said, Tree};

/// The value that stands for the key.
const KEY: &str = "not-a-key";

/// What stands where perch does: it keeps the words that it was given, how long the key was, where its parser would look for a grammar and then for a list of them, and each rule that it would ask; it says a line that GitHub would read as a command, and then `SAYS` on its standard error, as perch says why it failed; and it ends as `CODE` or `LABELLED` says, by what it was asked of.
const STAND_IN: &str = "\
{ echo \"$@\"; echo \"key: ${#PERCH_API_KEY}\"; echo \"grammars: $TREE_SITTER_LANGUAGE_PACK_LIBS_DIR, $TREE_SITTER_LANGUAGE_PACK_MANIFEST_URL\"; cat .perch/rules/*; } >> \"$RUNNER_TEMP/asked\"
echo '::error::a reason of the change'
echo \"$SAYS\" >&2
[ \"$2\" = crates ] && exit \"$CODE\"
exit \"$LABELLED\"
";

/// Runs the script of the step `name` of the job `ask` at the root of `tree`, with `temp/`, there, as the runner's folder, with the variables that the workflow gives the step but those that GitHub alone can tell, and with these too.
fn step(tree: &Tree, name: &str, with: &[(&str, &str)]) -> Said {
    let workflow: Value = serde_saphyr::from_str(COPY).unwrap();
    let steps = workflow["jobs"]["ask"]["steps"].as_array().unwrap();
    let step = steps.iter().find(|step| step["name"] == name).unwrap();
    tree.write("temp/step.sh", step["run"].as_str().unwrap());
    let shell = workflow["defaults"]["run"]["shell"].as_str().unwrap();
    let temp = tree.run("pwd").out.trim_end().to_owned() + "/temp";
    let output = format!("{temp}/output");
    let own: Vec<(&String, String)> = step["env"].as_object().map_or_else(Vec::new, |own| {
        let told = |value: &Value| value.as_str().unwrap().replace("${{ runner.temp }}", &temp);
        own.iter()
            .map(|(name, value)| (name, told(value)))
            .collect()
    });
    let mut all = vec![("RUNNER_TEMP", &*temp), ("GITHUB_OUTPUT", &*output)];
    let known = own.iter().filter(|(_, value)| !value.contains("${{"));
    all.extend(known.map(|(name, value)| (name.as_str(), value.as_str())));
    all.extend(with);
    tree.run_with(&shell.replace("{0}", "temp/step.sh"), &all)
}

/// Returns a repository of the test `name` as it stands before the key step: with the stand-ins, the base's rule in place, and the change's set aside.
fn before_the_key(name: &str) -> Tree {
    let tree = Tree::new(name, "");
    tree.run("git init --quiet");
    let perch = "temp/base/.perch/node_modules/@lakeday/perch/bin/perch.mjs";
    tree.write(perch, STAND_IN);
    tree.write(".perch/rules/a.yaml", "the base's rule\n");
    tree.write("temp/head-rules/a.yaml", "the change's rule\n");
    tree.run("mkdir temp/tools");
    tree.run("ln -s /bin/sh temp/tools/node");
    tree
}

/// The step that holds the key asks the model of the code by the base's rules, and of the cases by the change's, only where they are owed and the code was asked; each way to fail is one line, the key is kept in no file, and perch's parser is given no place to download from.
///
/// Scenario: the step runs with an empty key; then with one, where the cases are owed and perch ends well; where they are not owed; where perch exits 1 when it is asked of the code, and where it says then that the call was refused with HTTP 401; and where it exits 2 when it is asked of the cases. Then perch says that the call was refused with HTTP 402, when it exits 1 on the code, and when it exits 1 on the cases.
///
/// Expected behavior:
/// - with no key it exits 1, with one line of error that names the key, and perch is not started;
/// - where both are asked it exits 0 and says nothing: perch was given the key, and was asked of `crates` since the base with the base's rule, and then of `tools/semantic` with the change's, each time with the runner's folder of grammars and an empty file for the list of others; what it said is in the files that a later step prints;
/// - where the cases are not owed, they are not asked, nor are they after the code could not be;
/// - each failure of perch is its exit, with one line of error that says which was not asked and what of a change can be the cause, and a refusal with HTTP 401 has the same line as any other;
/// - a refusal with HTTP 402 has one line of its own, the same for the code and for the cases, which says that payment is required and names no rule file;
/// - no file holds the key, and no line that the step prints is what perch said, on its standard output or on its standard error.
#[test]
fn the_step_with_the_key_asks_the_code_and_then_the_cases() {
    let asked = |name: &str, key: &str, [cases, code, labelled, says]: [&str; 4]| {
        let tree = before_the_key(name);
        let with = [
            ("BASE", "b1"),
            ("CASES", cases),
            ("PERCH_API_KEY", key),
            ("CODE", code),
            ("LABELLED", labelled),
            ("SAYS", says),
        ];
        let said = step(&tree, "Ask the model, with the key", &with);
        assert_eq!(said.err, "", "{name}");
        assert_eq!(tree.run(&format!("grep -r {KEY} .")).exit, Some(1));
        let asked = tree.run("cat temp/asked").out;
        let asked = asked.replace(&*tree.run("pwd").out.trim_end().to_owned(), "");
        let kept = tree.untracked("temp/said");
        assert!(
            kept.iter()
                .all(|file| tree.read(file).starts_with("::error::a reason"))
        );
        (said.exit, said.out, asked, kept.len())
    };
    let line = |says: &str| format!("::error title=semantic::{says}\n");
    let given = "key: 9\ngrammars: /temp/grammars, file:///dev/null\n";
    let code = format!(
        "scan crates --since b1 --filter type=lint --out /temp/judged\n{given}the base's rule\n"
    );
    let cases = format!(
        "scan tools/semantic --all --filter type=lint --out /temp/cases\n{given}the change's rule\n"
    );
    let refused = |status: &str| format!("perch: System One request failed with HTTP {status}: a");

    let none = line(
        "The workflow `semantic` asked nothing: this run was given no key PERCH_API_KEY. This is no finding of the change, and it holds no landing.",
    );
    let empty = asked("semantic-no-key", "", ["yes", "0", "0", ""]);
    assert_eq!(empty, (Some(1), none, String::new(), 0));
    let both = asked("semantic-both", KEY, ["yes", "0", "0", ""]);
    assert_eq!(both, (Some(0), String::new(), format!("{code}{cases}"), 2));
    let not_owed = asked("semantic-not-owed", KEY, ["no", "0", "0", ""]);
    assert_eq!(not_owed, (Some(0), String::new(), code.clone(), 1));
    let failed = line(
        "The workflow `semantic` could not ask the model: perch exited 1, and the last step of this job prints its own words. One cause is a change that moves a page that a rule names, since the code is asked by the base's rules. It holds no landing.",
    );
    for says in ["", &refused("401")] {
        let unasked = asked("semantic-code", KEY, ["yes", "1", "0", says]);
        assert_eq!(unasked, (Some(1), failed.clone(), code.clone(), 1));
    }
    let failed = line(
        "The workflow `semantic` could not ask the model the labelled cases: perch exited 2. They are asked by the change's own rule files, so a rule file of the change is a likely cause. It holds no landing.",
    );
    let unasked = asked("semantic-cases", KEY, ["yes", "0", "2", ""]);
    assert_eq!(unasked, (Some(2), failed, format!("{code}{cases}"), 2));
    let unpaid = line(
        "The workflow `semantic` could not ask the model: its endpoint refused the call with HTTP 402, payment required. This is no finding of the change, and it holds no landing.",
    );
    let says = &*refused("402");
    let unasked = asked("semantic-code-unpaid", KEY, ["yes", "1", "0", says]);
    assert_eq!(unasked, (Some(1), unpaid.clone(), code.clone(), 1));
    let unasked = asked("semantic-cases-unpaid", KEY, ["yes", "0", "1", says]);
    assert_eq!(unasked, (Some(1), unpaid, format!("{code}{cases}"), 2));
}

/// Before the key, the base's rules stand in the checkout and no rule of the change's does; the cases are owed where the change touches what can turn an answer; and a file of perch's own settings is refused.
///
/// Scenario: a repository whose base has one rule, with a page; then one change at a time: to a page that no rule names; to the page of the rule; one that adds a rule; one that adds a rule file whose name holds a line break, beside a file at each of the two paths that the name reads as, line by line; to the base's rule; to a case; to the workflow; and one that adds `perch.yaml`, and `.env`.
///
/// Expected behavior:
/// - the first seven exit 0, and the cases are owed by each but the first;
/// - the rule that the change adds is empty in the checkout, and not taken away, since perch would then read it from the commit; so is the one whose name holds a line break, and the file at the root, which is no rule file, stays as it is; the rule that the change alters is the base's; and each is kept aside as the change has it;
/// - each of the last two exits 1, with one line of error that names the file.
#[test]
fn the_base_s_rules_are_laid_over_the_change_s() {
    let tree = Tree::new("semantic-owed", "");
    let rule = |page: &str| {
        format!("[\n  {{\n    \"context\": \"docs/{page}.md\",\n    \"min\": 70\n  }}\n]\n")
    };
    let base = [
        (".gitignore", "/temp\n".to_owned()),
        (".perch/rules/a.yaml", rule("a")),
        ("docs/a.md", String::new()),
        ("docs/b.md", String::new()),
    ];
    for (path, text) in &base {
        tree.write(path, text);
    }
    tree.run("git init --quiet --initial-branch main");
    tree.run("git add --all");
    tree.run("git commit --quiet --message base");
    let changed = |files: &[(&str, &str)]| {
        tree.run("git worktree remove --force temp/base");
        tree.run("rm -rf temp");
        tree.run("git checkout --quiet --force --detach main");
        for (path, text) in files {
            tree.write(path, text);
        }
        tree.run("git add --all");
        tree.run("git commit --quiet --message change");
        let named = "Take the base's rules, and say whether the cases are owed";
        let said = step(&tree, named, &[("BASE", "main")]);
        (said.exit, said.out)
    };
    let owed = |answer: &str| (Some(0), format!("cases={answer}\n"));

    assert_eq!(changed(&[("docs/b.md", "b\n")]), owed("no"));
    assert_eq!(changed(&[("docs/a.md", "a\n")]), owed("yes"));
    let adds = [(".perch/rules/c/b.yaml", &*rule("b"))];
    assert_eq!(changed(&adds), owed("yes"));
    assert_eq!(tree.read(".perch/rules/c/b.yaml"), "");
    assert_eq!(tree.read("temp/head-rules/c/b.yaml"), rule("b"));
    assert_eq!(tree.read("temp/output"), "cases=yes\n");
    let broken = ".perch/rules/d\ne.yaml";
    let adds = [
        (broken, &*rule("b")),
        (".perch/rules/d", "d\n"),
        ("e.yaml", "e\n"),
    ];
    assert_eq!(changed(&adds), owed("yes"));
    let left = [broken, ".perch/rules/d", "e.yaml"].map(|file| tree.read(file));
    assert_eq!(left, ["", "", "e\n"]);
    assert_eq!(tree.read("temp/head-rules/d\ne.yaml"), rule("b"));
    let own = rule("a").replace("70", "71");
    assert_eq!(changed(&[(".perch/rules/a.yaml", &own)]), owed("yes"));
    assert_eq!(tree.read(".perch/rules/a.yaml"), rule("a"));
    assert_eq!(tree.read("temp/head-rules/a.yaml"), own);
    assert_eq!(
        changed(&[("tools/semantic/A-001/a.rs", "a\n")]),
        owed("yes")
    );
    assert_eq!(changed(&[(super::WORKFLOW, "a\n")]), owed("yes"));
    for file in ["perch.yaml", ".env"] {
        let says = format!(
            "::error title=semantic::The change holds a file {file} at its root, which perch would read as its settings: nothing was asked. Take the file out.\n"
        );
        assert_eq!(changed(&[(file, "a\n")]), (Some(1), says));
    }
}

/// Node and pnpm are those of the base's pins for the runner's machine, each checked by its hash as an archive and as a program, and pnpm then installs the base's perch by its lock with no script.
///
/// Scenario: a `tools.toml` with a row of each for a runner and for another machine, whose archives are files here; then the same with another hash for Node's archive, and with another for its program.
///
/// Expected behavior:
/// - the first exits 0: both programs are the runner's rows', and pnpm, which writes down its words, was asked for a frozen install, with no scripts, of the base's folder;
/// - each of the others exits 1, and pnpm is not run.
#[test]
fn the_pinned_node_and_pnpm_install_the_base_s_perch() {
    let tree = Tree::new("semantic-tools", "");
    let hash = |path: &str| {
        let said = tree.run(&format!("sha256sum {path}")).out;
        said.split(' ').next().unwrap().to_owned()
    };
    tree.write("in/bin/node", "node\n");
    tree.write(
        "in/pnpm",
        "#!/bin/sh\necho \"$@\" > \"$RUNNER_TEMP/installed\"\n",
    );
    let mut pins = String::new();
    for (name, program) in [("node", "bin/node"), ("pnpm", "pnpm")] {
        tree.run(&format!("tar -czf {name}.tar.gz -C in {program}"));
        let [archive, own] =
            [format!("{name}.tar.gz"), format!("in/{program}")].map(|path| hash(&path));
        for (machine, archive, url) in [
            ("macos-aarch64", "0", "none"),
            ("linux-x86_64", &*archive, name),
        ] {
            let row = format!(
                "[[tool]]\nname = \"{name}\"\nmachine = \"{machine}\"\nurl = \"file://{{root}}/{url}.tar.gz\"\nsha256 = \"{archive}\"\nprogram = \"{program}\"\nprogram_sha256 = \"{own}\"\n"
            );
            pins.push_str(&row);
        }
    }
    let installed = |pins: &str| {
        tree.run("rm -rf temp");
        tree.write("temp/base/tools/xtask/tools.toml", pins);
        let exit = step(&tree, "Install the base's perch", &[]).exit;
        (exit, tree.run("cat temp/installed").out)
    };
    let root = tree.run("pwd").out.trim_end().to_owned();
    let frozen =
        format!("--dir {root}/temp/base/.perch install --frozen-lockfile --ignore-scripts\n");
    let [archive, program] = [hash("node.tar.gz"), hash("in/bin/node")];

    assert_eq!(installed(&pins), (Some(0), frozen));
    assert_eq!(tree.read("temp/tools/node"), "node\n");
    for own in [archive, program] {
        let other = pins.replace(&own, &"0".repeat(64));
        assert_eq!(installed(&other), (Some(1), String::new()));
    }
}

/// The one grammar that perch's parser loads is taken from the pinned archive before any step holds the key, and it is loaded there, since perch says nothing of a grammar that does not load.
///
/// Scenario: an archive, a file here, that holds two grammars, with its hash, and a stand-in for Node that keeps what it was given where it finds the grammar of Rust; then the same with another hash; and then with a grammar that does not load.
///
/// Expected behavior:
/// - the first exits 0: the grammar of Rust stands alone in the folder of grammars, and the base's perch was asked to load it with no list of others to download;
/// - with another hash it exits 1, nothing is taken out of the archive, and nothing is loaded;
/// - where the grammar does not load, it exits as Node does.
#[test]
fn the_grammar_is_taken_by_its_hash_and_loaded_before_the_key() {
    let tree = Tree::new("semantic-grammar", "");
    let [rust, other] = ["./libtree_sitter_rust.so", "./libtree_sitter_c.so"];
    tree.write(&format!("in/{rust}"), "rust\n");
    tree.write(&format!("in/{other}"), "c\n");
    tree.run(&format!("tar -czf grammars.tar.gz -C in {rust} {other}"));
    let hash = tree.run("sha256sum grammars.tar.gz").out;
    let hash = hash.split(' ').next().unwrap();
    let root = tree.run("pwd").out.trim_end().to_owned();
    let url = format!("file://{root}/grammars.tar.gz");
    let node = "#!/bin/sh\ncat \"$TREE_SITTER_LANGUAGE_PACK_LIBS_DIR/libtree_sitter_rust.so\" > \"$RUNNER_TEMP/loaded\"\necho \"$TREE_SITTER_LANGUAGE_PACK_MANIFEST_URL $4\" >> \"$RUNNER_TEMP/loaded\"\nexit \"$LOADS\"\n";
    let fetched = |hash: &str, loads: &str| {
        tree.run("rm -rf temp");
        tree.write("temp/tools/node", node);
        tree.run("chmod +x temp/tools/node");
        let with = [("URL", &*url), ("SHA256", hash), ("LOADS", loads)];
        let said = step(&tree, "Fetch the grammar of perch's parser", &with);
        let [kept, loaded] = ["ls temp/grammars", "cat temp/loaded"].map(|line| tree.run(line).out);
        (said.exit, kept, loaded)
    };
    let kept = "libtree_sitter_rust.so\n".to_owned();
    let perch = format!("{root}/temp/base/.perch/node_modules/@lakeday/perch/dist/cli.mjs");
    let loaded = format!("rust\nfile:///dev/null {perch}\n");

    assert_eq!(fetched(hash, "0"), (Some(0), kept.clone(), loaded.clone()));
    let unlike = fetched(&"0".repeat(64), "0");
    assert_eq!(unlike, (Some(1), String::new(), String::new()));
    assert_eq!(fetched(hash, "3"), (Some(3), kept, loaded));
}

/// The answers of `the_cases_are_counted_against_their_labels`, as perch keeps them: of a file and of a test, the probability that the rule is broken; of a method, by the rule's name, that it holds.
const ANSWERS: [&str; 4] = [
    r#"{"type":"checked","rule":"TWO-001.a","unit":"tools/semantic/TWO-001/a/a.rs","broken":0.71}"#,
    r#"{"type":"checked","rule":"TWO-001.b","unit":"tools/semantic/TWO-001/b/b.rs","broken":0.7}"#,
    r#"{"type":"read","method":"tools/semantic/ONE-001/a.rs::Answer.of","ONE-001":0.1}"#,
    r#"{"type":"read","method":"tools/semantic/ONE-001/a.rs::run","ONE-001":0.2}"#,
];

/// The cases are counted against their labels by scope, those that should be reported apart from those that should hold: one that was not asked fails the run, and one that is judged otherwise than its label is said and fails nothing.
///
/// Scenario: two rules: one of methods, whose two cases are a type's function that should be reported and a function that should hold; and one of files, with two scopes and a case in each, one on each side of the floor of every rule file. perch answered of each; then of the file that should be reported with a probability at the floor; then of the last not at all; then of the first with a failure, which has no probability; then it left no answers.
///
/// Expected behavior:
/// - the first exits 0 and prints nothing: it gives each scope its two counts, takes `Answer::of` for perch's `Answer.of`, takes a probability of 0.71 for a report and one of 0.7 for none, and says the one that is not as labelled, with its probability and why it is labelled so;
/// - the second exits 0 too: the scope of that file is said to have reported none of the one that it should, and the file is said beside the first;
/// - the next two exit 1, with one line of error, and name the case that was not asked;
/// - the last exits 1 with the same line;
/// - the floor is the one that `gen` writes into a rule file.
#[test]
fn the_cases_are_counted_against_their_labels() {
    let tree = Tree::new("semantic-tally", "");
    let case = |unit: &str, expect: &str| {
        format!("[[case]]\nunit = \"{unit}\"\nexpect = \"{expect}\"\nwhy = \"It is.\"\n")
    };
    let one = case("a.rs::Answer::of", "reported") + &case("a.rs::run", "holds");
    let two = case("a/a.rs", "reported") + &case("b/b.rs", "holds");
    tree.write("tools/semantic/ONE-001/cases.toml", &one);
    tree.write("tools/semantic/TWO-001/cases.toml", &two);
    tree.run("mkdir -p temp/said");
    let counted = |answers: &[&str]| {
        tree.write("temp/cases/scan.jsonl", &(answers.join("\n") + "\n"));
        let said = step(&tree, "Count the cases against their labels", &[]);
        (said.exit, said.out, tree.read("temp/said/tally.txt"))
    };
    let lost = "::error title=semantic::A labelled case was not asked, or the cases could not be counted: the next step prints which. It holds no landing.\n";
    let scope = |name: &str, [reported, of, held, all]: [u8; 4]| {
        format!(
            "{name}: {reported} of {of} cases labelled reported were reported, and {held} of {all} labelled holds held\n"
        )
    };
    let [one, b] = [
        scope("ONE-001", [1, 1, 0, 1]),
        scope("TWO-001.b", [0, 0, 1, 1]),
    ];
    let run = "not as labelled: tools/semantic/ONE-001/a.rs::run is labelled holds, and breaks ONE-001 with probability 0.80: It is.\n";
    let file = "not as labelled: tools/semantic/TWO-001/a/a.rs is labelled reported, and breaks TWO-001.a with probability 0.70: It is.\n";

    let a = scope("TWO-001.a", [1, 1, 0, 0]);
    let tally = format!("{one}{a}{b}{run}");
    assert_eq!(counted(&ANSWERS), (Some(0), String::new(), tally));
    let missed = ANSWERS[0].replace("0.71", "0.7");
    let a = scope("TWO-001.a", [0, 1, 0, 0]);
    let tally = format!("{one}{a}{b}{run}{file}");
    let answered = counted(&[&[&*missed], &ANSWERS[1..]].concat());
    assert_eq!(answered, (Some(0), String::new(), tally));
    let (exit, out, tally) = counted(&ANSWERS[..3]);
    assert_eq!((exit, &*out), (Some(1), lost));
    let says = "\nnot asked: tools/semantic/ONE-001/a.rs::run\n";
    assert!(tally.ends_with(says), "{tally}");
    let failed = ANSWERS[0].replace("0.71", "null");
    let (exit, out, tally) = counted(&[&[&*failed], &ANSWERS[1..]].concat());
    assert_eq!((exit, &*out), (Some(1), lost));
    let says = "\nnot asked: tools/semantic/TWO-001/a/a.rs\n";
    assert!(tally.ends_with(says), "{tally}");
    tree.run("rm temp/cases/scan.jsonl");
    let none = step(&tree, "Count the cases against their labels", &[]);
    assert_eq!((none.exit, &*none.out), (Some(1), lost));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let written = fs::read_to_string(root.join(".perch/rules/TEST-028.yaml")).unwrap();
    assert!(written.contains("\"min\": 70,"), "{written}");
}

/// What perch said is printed as text: between a line that stops GitHub's commands and the line that starts them again, whose word no text of a change can know.
///
/// Scenario: what perch said holds a command of GitHub's and an end marker of another word; the step runs twice, and then where nothing was said.
///
/// Expected behavior:
/// - the first line stops the commands until a word of 32 hexadecimal digits, the last line gives that word, and each file stands whole between the two, under its name;
/// - the second run's word is another;
/// - where nothing was said, the two lines stand alone.
#[test]
fn what_perch_said_is_printed_as_text() {
    let tree = Tree::new("semantic-print", "");
    let said = "::error::a reason\n::0123::\n::stop-commands::0123\n";
    tree.write("temp/said/cases.txt", said);
    tree.write("temp/said/tally.txt", "counted\n");
    let printed = || {
        let printed = step(
            &tree,
            "Print what was said, as text and never as commands",
            &[],
        );
        assert_eq!(printed.exit, Some(0), "{}", printed.err);
        let (first, rest) = printed.out.split_once('\n').unwrap();
        let word = first.strip_prefix("::stop-commands::").unwrap().to_owned();
        let between = rest.strip_suffix(&format!("::{word}::\n")).unwrap();
        assert!(word.len() == 32 && word.chars().all(|letter| letter.is_ascii_hexdigit()));
        (word, between.to_owned())
    };

    let [one, other] = [printed(), printed()];

    let between = format!("== cases.txt\n{said}\n== tally.txt\ncounted\n\n");
    assert_eq!([&one.1, &other.1], [&between, &between]);
    assert_ne!(one.0, other.0);
    tree.run("rm -r temp/said");
    assert_eq!(printed().1, "");
}
