// SPDX-License-Identifier: Apache-2.0
//! What the tool says of each other tool's report.
//!
//! `tests/reports/<name>.txt` is what a tool printed of faults that were planted in this repository, with `{root}` in place of its folder and `/opt` in place of a person's own, and `<name>.findings.txt` is what is to be said of it.

use std::fs;

use crate::tree::Tree;

/// Each report: its name, the form and the other keys of its check, and the stream that it was printed on.
const REPORTS: [(&str, &str, u8); 16] = [
    ("helm", "helm\"", 1),
    ("kubeconform", "kubeconform\"", 1),
    ("clippy", "cargo\"", 1),
    ("rustdoc", "cargo\"", 1),
    ("cargo-lint", "cargo\"", 2),
    ("cargo-test", "cargo\"\nkind = \"test\"", 1),
    ("files", "files\"", 1),
    ("oxlint", "github\"\nat = \"typescript/firstorder\"", 1),
    ("pnpm", "pnpm\"\nat = \"typescript/firstorder\"", 2),
    ("ruff", "github\"", 1),
    ("tsc", "tsc\"", 1),
    ("ty", "github\"", 1),
    ("ui", "github\"", 1),
    ("ui-tests", "github\"\nkind = \"test\"", 1),
    ("vitest", "github\"\nkind = \"test\"", 1),
    ("zizmor", "zizmor\"", 1),
];

/// What each tool prints of a fault becomes one finding, and nothing else that it prints does.
///
/// Scenario: each report is printed by a check that ends badly. Among the faults are a fault of helm's in a template that names the file and the line of its parse error, one in YAML that names its line, and one of no file, said over two lines; a manifest that kubeconform refuses by two errors, one whose schema is not there, and one that it could not read, beside one that it skipped; a test that fails by an error that it returns, and for want of a panic; an example in the documentation; a file that does not parse; a finding of zizmor whose primary place is not its first; a generated file that is stale, and one that is not there yet; a fault of oxlint named from the package that it ran in, and two of no rule, a suppression that silences nothing and code that does not parse, each with its own fix; a fault of ruff with its help, one in a file whose name holds `: ` and the code, one of its formatter in a folder named for its code, one with no help, and code that does not parse, with the fix of a fault of no rule; two faults of ty's on one line, each of which says more on lines of its own, two with their help, one of them in a file that ty names by its whole path, since it stands outside the folder that ty ran in, and code that does not parse; what the design system's programs find, each by its own word and with its help, a generated file and a board that are stale, and three faults of boards, each at a line that is not the first, one of them in a folder whose name holds a comma; a setting of the compiler's that it refuses; a lock that does not hold what its manifest asks; a file of tests that does not load, a test that fails in a helper, and an error that no test caught; a test that fails in one of several packages, whose every line pnpm opens with the package's folder and the script's name; files whose names hold spaces, commas, colons, `: ` and brackets; and a message that holds a line break, escaped as GitHub's form asks. Beside them stand warnings, sums, and lines that look like a fault's.
///
/// Expected behavior:
/// - the run exits 1, with the findings that are written beside the report: each at the file and the line that the tool names, or at the member where it names none, and with the tool's own help as its fix where it gives any, and first the help that gives the code to write.
#[test]
fn what_a_tool_prints_of_a_fault_becomes_a_finding() {
    for (name, form, stream) in REPORTS {
        let run = format!("run = \"sh says.sh said.txt 1 {stream}\"\nreport = \"{form}");
        let tree = Tree::new(
            &format!("report-{name}"),
            &format!(
                "[member.one]\nholds = \"\"\n[member.one.check.its]\n{run}\nfix = \"See `{{code}}`.\"\n"
            ),
        );
        let [report, findings] = ["txt", "findings.txt"].map(|kind| {
            let reports = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/reports");
            fs::read_to_string(format!("{reports}/{name}.{kind}")).unwrap()
        });
        tree.write("said.txt", &report);
        for file in [
            "crates/wire/src/lib.rs",
            "typescript/firstorder/generate.ts",
        ] {
            tree.write(file, "");
        }

        let said = tree.xtask("verify");

        assert_eq!(
            (said.exit, said.out),
            (Some(1), findings),
            "{name}: {}",
            said.err
        );
    }
}

/// A workflow command behind other words than a package's folder and a script's name is no finding, since a test may print one in words of its own.
///
/// Scenario: in turn, a check that ends badly prints one error in GitHub's form behind one word, behind a word with a space before it, behind a word with a space after it, behind three words, and behind pnpm's prefix with a word of a test's own after it.
///
/// Expected behavior:
/// - each is a failed tool: the run exits 2, with no finding.
#[test]
fn a_command_behind_other_words_than_pnpm_s_prefix_is_no_finding() {
    let tree = Tree::new(
        "report-behind",
        "[member.one]\nholds = \"\"\n[member.one.check.its]\nrun = \"sh says.sh said.txt 1 1\"\nreport = \"github\"\nkind = \"test\"\nfix = \"See `{code}`.\"\n",
    );
    let error = "::error file=a.test.ts,title=a.test.ts > it holds,line=3,column=7::Error: no";
    for words in ["test", " test", "tools ", "a tools test", "tools test: it"] {
        tree.write("said.txt", &format!("{words}: {error}\n"));

        let said = tree.xtask("verify");

        assert_eq!(
            (said.exit, said.out.as_str()),
            (Some(2), ""),
            "`{words}`: {}",
            said.err
        );
    }
}

/// Three checks of cargo's form and one of each other, each of which prints what `told/<name>` holds through the stand-in `said`, and fails as a check that finds does.
const MEMBERS: &str = r#"
[member.crates]
holds = "The code."
[member.crates.check.clippy]
run = "said clippy"
report = "cargo"
fix = "Run clippy, and change the code as it says of `{code}`."
[member.crates.check.rustdoc]
run = "said clippy"
report = "cargo"
fix = "Run rustdoc."
[member.crates.check.dependencies]
run = "said deny"
report = "cargo-deny"
fix = "Take another crate."
[member.crates.check.workflows]
run = "said zizmor"
report = "own"
fix = "Change the workflow."
"#;

/// What clippy and the compiler say: a disallowed method with the reason of its settings, twice, and an error of the compiler's own with no help.
const CLIPPY: &str = r#"{"reason":"compiler-message","message":{"message":"use of a disallowed method `std::time::SystemTime::now`","code":{"code":"clippy::disallowed_methods"},"level":"error","spans":[{"file_name":"crates/a.rs","line_start":9,"is_primary":true}],"children":[{"message":"the clock is a parameter: take a value that gives the time","level":"note","spans":[]},{"message":"for further information visit https://rust-lang.github.io/rust-clippy/","level":"help","spans":[]}]}}
{"reason":"compiler-message","message":{"message":"use of a disallowed method `std::time::SystemTime::now`","code":{"code":"clippy::disallowed_methods"},"level":"error","spans":[{"file_name":"crates/a.rs","line_start":9,"is_primary":true}],"children":[{"message":"the clock is a parameter: take a value that gives the time","level":"note","spans":[]}]}}
{"reason":"compiler-message","message":{"message":"missing field `effect` in initializer of `Command`","code":{"code":"E0063"},"level":"error","spans":[{"file_name":"crates/a.rs","line_start":30,"is_primary":true}],"children":[]}}
"#;

/// What cargo-deny says of a licence that the policy refuses, in a crate that a crate of the workspace takes itself.
const DENY: &str = r#"{"type":"diagnostic","fields":{"code":"rejected","severity":"error","message":"failed to satisfy license requirements","labels":[],"graphs":[{"Krate":{"name":"untrusted","version":"0.9.0"},"parents":[{"Krate":{"name":"firstorder-bytes","version":"0.1.0"}}]}]}}
"#;

/// What zizmor says, as this tool's own finding, of an action that is not pinned.
const ZIZMOR: &str = r#"{"path":".github/workflows/ci.yml","line":67,"rule":"zizmor/unpinned-uses","message":"Unpinned action reference.","fix":"Do as https://docs.zizmor.sh/audits/#unpinned-uses says."}
"#;

/// A finding speaks in the words that say what to do, at the place of the fault, and each is counted once.
///
/// Scenario: clippy names a disallowed method twice, with the reason of its settings, and an error of the compiler's own with no help; a second check of cargo's form names the same three; cargo-deny refuses a licence in a crate that the manifest of `crates/bytes` takes; zizmor names an action that is not pinned, which `CI-002` shows.
///
/// Expected behavior:
/// - the disallowed method's fix is the reason of the settings, and the compiler's error's is its own words with where it is explained;
/// - the licence is said at the manifest's line that takes the crate;
/// - zizmor's finding names `CI-002` beside its code and gives `CI-002`'s fix, with zizmor's after it;
/// - the counts add up to the four lines printed: clippy's two, the second check's none of its own, and the sum four.
#[test]
fn a_finding_speaks_in_the_words_that_mend_it() {
    let tree = Tree::new("told", MEMBERS);
    tree.run("git init --quiet");
    tree.write(
        "said",
        "#!/bin/sh\ncat \"told/$1.out\"\ncat \"told/$1.err\" >&2\nexit 1\n",
    );
    tree.run("chmod +x said");
    let bytes = "[package]\nname = \"firstorder-bytes\"\n\n[dependencies]\nuntrusted = \"0.9\"\n";
    for (path, text) in [
        ("told/clippy.out", CLIPPY),
        ("told/clippy.err", ""),
        ("told/deny.out", ""),
        ("told/deny.err", DENY),
        ("told/zizmor.out", ZIZMOR),
        ("told/zizmor.err", ""),
        ("Cargo.toml", "[workspace]\nmembers = [\"crates/bytes\"]\n"),
        ("crates/bytes/Cargo.toml", bytes),
        ("crates/a.rs", ""),
    ] {
        tree.write(path, text);
    }
    tree.run("git add --all");
    let said = tree.xtask("verify");
    let lines: Vec<&str> = said.out.lines().collect();
    assert_eq!(lines.len(), 4, "{}", said.out);
    let line = |opening: &str| {
        lines
            .iter()
            .find(|line| line.starts_with(opening))
            .copied()
            .unwrap_or_default()
    };
    assert!(
        line("[clippy/disallowed_methods] crates/a.rs:9: ")
            .ends_with("— fix: The clock is a parameter: take a value that gives the time."),
        "{}",
        said.out
    );
    assert!(
        line("[rustc/E0063] crates/a.rs:30: ").contains(
            "— fix: Change the code so that the compiler no longer says: missing field `effect` in initializer of `Command`; `rustc --explain E0063` says more."
        ),
        "{}",
        said.out
    );
    assert!(
        !line("[cargo-deny/rejected] crates/bytes/Cargo.toml:5: ").is_empty(),
        "{}",
        said.out
    );
    let zizmor = line(
        "[zizmor/unpinned-uses] .github/workflows/ci.yml:67: CI-002, which `zizmor/unpinned-uses` holds: ",
    );
    assert!(
        zizmor.contains("— fix: Pin") && zizmor.ends_with("`zizmor/unpinned-uses` says: Do as https://docs.zizmor.sh/audits/#unpinned-uses says."),
        "{}",
        said.out
    );
    assert!(
        said.err
            .contains("note: crates/clippy: 2 findings, and 1 other "),
        "{}",
        said.err
    );
    assert!(
        said.err
            .contains("note: crates/rustdoc: no finding, and 3 others "),
        "{}",
        said.err
    );
    assert!(said.err.contains("verify: 4 findings "), "{}", said.err);
}
