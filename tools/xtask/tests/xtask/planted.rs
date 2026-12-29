// SPDX-License-Identifier: Apache-2.0
//! The planted faults: the real tools, with the repository's own settings and the commands of its `members.toml`, over files that each hold one fault.
//!
//! `planted/rust/<rule>/` holds the files of a program with one fault, for a rule that a tool's settings switch on, `planted/typescript/<rule>/` those of a module of the TypeScript client and of the tools and the app of `ui/`, `planted/ui/kit/<rule>/`, `planted/ui/tools/<rule>/` and `planted/ui/app/<rule>/` those of a module of the kit, of the tools and of the app of `ui/`, `planted/css/<rule>/` those of a stylesheet of the design system of `ui/`, and `planted/python/<rule>/` those of a file of Python. `planted/crates/` holds whole crates, for the rules that a program cannot break, each put at its path. No check of a member reads either, so no fault in them is one of the repository's.
//!
//! The fault is on the line after the comment that opens with `The fault: `, which says `(with `<lint>` beside)` where another tool's lint meets it too, two lines below one that opens with `The fault, two lines down: `, and on the first line where no comment does. In a crate, such a comment opens with `The fault of <rule>: `, or with `The fault of <rule> and <rule>: `, or with `The fault of <rule>, shown at <place>: ` where the tool names another place. A line that ends with `// <n> times` is put there so often, without these words. A file that says `No fault: ` holds none: it stands at its rule's limit.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;
use toml::Table;

use crate::tree::{ROOT, Said, Tree};

mod built;
#[cfg(test)]
mod census;
mod places;
#[cfg(test)]
mod shells;
mod stores;

use built::{made_again, seeded};
use places::programs;
use stores::{cached, fetched};

/// The folder of the planted faults.
const PLANTED: &str = "tools/xtask/planted";

/// What a person may have told cargo, Rust or git for other work, each of which would change a verdict: a folder that checkouts share, flags that silence a lint, a compiler that is not there, another toolchain, other settings, another repository.
const OUTSIDE: [(&str, &str); 9] = [
    (
        "CARGO_TARGET_DIR",
        concat!(env!("CARGO_TARGET_TMPDIR"), "/.."),
    ),
    ("CARGO_BUILD_RUSTFLAGS", "--cap-lints=allow"),
    ("CARGO_BUILD_TARGET", "no-such-target"),
    ("CLIPPY_CONF_DIR", "/"),
    ("GIT_DIR", "/no-such-repository"),
    ("RUSTC_WRAPPER", "no-such-wrapper"),
    ("RUSTDOCFLAGS", "--cap-lints=allow"),
    ("RUSTFLAGS", "--cap-lints=allow"),
    ("RUSTUP_TOOLCHAIN", "no-such-toolchain"),
];

/// The settings of the root manifest that no fault is planted for, and why.
const UNPLANTED: [(&str, &str); 4] = [
    ("all", "it is a group of lints: `needless_return` is of it"),
    (
        "bare_urls",
        "clippy's `doc_markdown` refuses the same address at the same line",
    ),
    (
        "pedantic",
        "it is a group of lints: `semicolon_if_nothing_returned` is of it",
    ),
    (
        "missing_crate_level_docs",
        "`missing_docs` refuses the same crate at the same line",
    ),
];

/// Checks that a session's stop, answered by a program built from another folder, judges the copy with the copy's own tool: its finding, of a check of the tool's own, blocks the turn.
///
/// The stop runs one check, of the tree's shape, in the words of the copy's `members.toml`, which is written again with that check alone. A stop ends its checks at a limit of its own, and all of them, which have judged the copy just before, can take longer on a machine at work: the answer would then say how fast the machine is.
fn stopped_by_its_own_tool(tree: &Tree) {
    let members: Table = toml::from_str(&tree.read("members.toml")).unwrap();
    let shape = &members["repository"]["check"]["shape"];
    let [run, report, fix] = ["run", "report", "fix"].map(|key| shape[key].as_str().unwrap());
    let alone = format!(
        "[member]\n[repository.check.shape]\nrun = {run:?}\nreport = {report:?}\nfix = {fix:?}\n"
    );
    tree.write("members.toml", &alone);
    tree.write("target/given", "{}");
    tree.write("target/feed.sh", "exec \"$@\" < target/given\n");
    let hook = format!(
        "sh target/feed.sh {} hook stop",
        env!("CARGO_BIN_EXE_xtask")
    );
    let ran = tree.run(&hook);
    let log = tree.read("target/xtask/stop.log");
    assert!(
        log.contains(" in 1 command, "),
        "the stop did not run the one check alone: {log}"
    );
    assert!(ran.out.starts_with('{'), "{}{}", ran.out, ran.err);
    let said: Value = serde_json::from_str(&ran.out).unwrap();
    assert_eq!(said["decision"], "block", "{said}");
    assert!(
        said["reason"].as_str().unwrap().contains("\n[LINTS-001] "),
        "{said}"
    );
}

/// Each planted fault is refused at its line, by the rule that it is named for and by no other.
///
/// Scenario: in a copy of this repository, as it stands, whose `main` holds the whole copy, with an entry in its list of known findings that no fault meets, each program with a fault is put beside the code of a crate, the planted crates beside the others, and every check that is no test runs, but those of the member `terraform`, whose own tests hold them with the tools that no other member needs. The faults of TypeScript stand beside the code of the client and of the tools and the app of `ui/`, an import across the edge of a package beside the code of each package of `ui/`, an export that does not state its type beside the kit's, the faults of CSS among the design system's stylesheets, and those of Python under `python/` and beside the scripts of `packaging/`. The run is started with what would change its verdict, had a check heard of it, and by a person whose own settings of rustfmt are others. The packages of the client and of `ui/` come from the store that the checkout's install filled, and the tools of Python from uv's cache, and no registry is asked. The copy starts with what the checkout built of the crates that the workspace takes from outside it, each file with the time that it has in the checkout, which cargo takes as it takes any build that it judges made, so that the copy builds its own crates and no other again. The test hands the run the pinned tools' folder first on its `PATH`, and then a Node of the machine's own, which refuses, before the caller's. After it, a session's stop runs one check there, the tree's shape, since a stop ends its checks at a limit of its own, which all of them can outlast on a machine at work.
///
/// Expected behavior:
/// - the copy differs from its `main` in nothing before the faults are planted;
/// - the copy's build of its own tool makes nothing again of a crate from outside the workspace, or the test names each that it made;
/// - the client, the workspace of `ui/` and the tools of Python install offline, the packages on the pinned Node from any shell, or the test says which store or cache lacks what;
/// - the run exits 1, and no tool fails;
/// - its findings are the planted ones, each with its rule, its file and its line, and nothing else. So a setting that is loosened, a check that is dropped and a fault in the copied code each fail here;
/// - the stop, answered by a program built elsewhere, runs one command, and blocks the turn with what the copy's own tool found.
#[test]
fn each_planted_fault_is_refused_by_its_own_rule_alone() {
    let tree = Tree::copy("planted");
    let members = tree.read("members.toml");
    let (above, modules) = members.split_once("[member.terraform.check.").unwrap();
    let (_, below) = modules.split_once("[member.docs]").unwrap();
    tree.write("members.toml", &format!("{above}[member.docs]{below}"));
    let ours = seeded(&tree);
    // A tool judges the checkout that it was built from, and no other.
    let built = tree.run("cargo build --quiet --locked --package xtask --message-format json");
    assert_eq!(built.exit, Some(0), "{}", built.err);
    assert_eq!(made_again(&built.out, &ours), Vec::<String>::new());
    let tool = tree.run("pwd").out.trim().to_owned() + "/target/debug/xtask";
    // The list of known findings that `main` holds names an entry that no planted fault meets, so it holds nothing back; a run of some checks does not say that an entry covers less than it says.
    let known = tree.read("known.toml");
    tree.write("known.toml", &format!("{known}\n[[known]]\nrule = \"NAME-005\"\npath = \"crates/none.rs\"\ncount = 1\nreason = \"a case\"\n"));
    begin(&tree);
    let mut planted = BTreeSet::new();
    planted.extend(outside(&tree));
    planted.extend(programs(&tree));
    let mut folders = Vec::new();
    for path in tree.listed(&format!("{PLANTED}/crates")) {
        let text = tree.read(&path);
        let put = path.strip_prefix(&format!("{PLANTED}/")).unwrap();
        tree.write(put, &text);
        if let Some(folder) = put.strip_suffix("/Cargo.toml") {
            folders.push(format!("\"{folder}\", "));
        }
        for (above, line) in text.lines().enumerate() {
            if let Some((_, fault)) = line.split_once(" The fault of ") {
                let (rules, _) = fault.split_once(": ").unwrap();
                // Another comment may stand between the two.
                let below = text
                    .lines()
                    .skip(above)
                    .position(|line| !line.starts_with('#'));
                let here = format!("{put}:{}", above + below.unwrap_or(1).max(1) + 1);
                let (rules, at) = rules
                    .split_once(", shown at ")
                    .unwrap_or((rules, here.as_str()));
                let each = rules.split(" and ").map(|rule| format!("{at}: {rule}"));
                planted.extend(each);
            }
        }
    }
    let manifest = tree.read("Cargo.toml");
    let members = manifest.replace("members = [", &format!("members = [{}", folders.concat()));
    tree.write("Cargo.toml", &members);
    let locked = tree.run("cargo update --quiet --workspace --offline");
    assert_eq!(locked.exit, Some(0), "{}", locked.err);
    regenerated(&tree, &tool);

    let said = told_otherwise(&tree, &tool);

    assert!(said.err.contains(" and no failed tool in "), "{}", said.err);
    let found = said.out.lines().map(|line| {
        let one: Value = serde_json::from_str(line).unwrap();
        let [path, rule] = ["path", "rule"].map(|key| one[key].as_str().unwrap());
        let rule = rule.rsplit('/').next().unwrap();
        format!("{path}:{}: {rule}", one["line"])
    });
    let found: BTreeSet<String> = found.collect();
    let rules = said.out.lines().map(|line| {
        let one: Value = serde_json::from_str(line).unwrap();
        one["rule"].as_str().unwrap().to_owned()
    });
    for rule in rules.collect::<BTreeSet<String>>() {
        let explained = tree.run(&format!("{tool} explain {rule}"));
        assert_eq!(explained.exit, Some(0), "{}", explained.err);
    }
    stopped_by_its_own_tool(&tree);
    let passed: Vec<&String> = planted.difference(&found).collect();
    let other: Vec<&String> = found.difference(&planted).collect();
    assert_eq!(
        (said.exit, passed, other),
        (Some(1), Vec::new(), Vec::new()),
        "on the left are the exit, the planted faults that no check refuses now, and the findings that nothing planted"
    );
}

/// A checkout is judged by its own files, where it is told to build in the folder of another.
///
/// Scenario: of two checkouts of one library, the second has a test that does not compile, and is the older one, so that cargo would take what it built of the first for it. The first is checked; then the second is, told by `CARGO_TARGET_DIR` to build in the first one's folder.
///
/// Expected behavior:
/// - the first exits 0;
/// - the second exits 1, with the error at its line.
#[test]
fn a_checkout_is_not_judged_by_what_another_built() {
    let members = std::fs::read_to_string(format!("{ROOT}/members.toml")).unwrap();
    let members: Table = toml::from_str(&members).unwrap();
    let run = members["member"]["crates"]["check"]["clippy"]["run"]
        .as_str()
        .unwrap();
    let check = format!(
        "[member.one]\nholds = \"\"\n[member.one.check.clippy]\nrun = {run:?}\nreport = \"cargo\"\nfix = \"x\"\n"
    );
    let checkout = |name: &str, test: &str| {
        let tree = Tree::new(name, &check);
        let package = "[package]\nname = \"one\"\nedition = \"2024\"\n[workspace]\n";
        tree.write("Cargo.toml", package);
        tree.write("src/lib.rs", "");
        tree.write("tests/one.rs", test);
        let locked = tree.run("cargo generate-lockfile --offline");
        assert_eq!(locked.exit, Some(0), "{}", locked.err);
        tree
    };
    let wrong = checkout(
        "shared-wrong",
        "#[test]\nfn one() {\n    let _: u8 = true;\n}\n",
    );
    let right = checkout("shared-right", "#[test]\nfn one() {}\n");
    let shared = right.run("pwd").out.trim().to_owned() + "/target";
    let judged = |tree: &Tree| {
        let line = format!("{} verify", env!("CARGO_BIN_EXE_xtask"));
        tree.run_with(&line, &[("CARGO_TARGET_DIR", &shared)])
    };

    let (first, second) = (judged(&right), judged(&wrong));

    assert_eq!(first.exit, Some(0), "{}", first.err);
    assert_eq!(second.exit, Some(1), "{}", second.err);
    let place = "[rustc/E0308] tests/one.rs:3: ";
    assert!(second.out.starts_with(place), "{}", second.out);
}

/// A tool that was built from another checkout judges nothing.
///
/// Scenario: this repository's tool runs in a checkout that holds a tool of its own, with `CARGO_TARGET_DIR` set, as where two checkouts build in one folder, and without it.
///
/// Expected behavior:
/// - `verify` and `explain` exit 2, and say where the tool is from;
/// - with the variable, they say to unset it, and without it, that the checkout was moved and what clears that.
#[test]
fn a_tool_of_another_checkout_judges_nothing() {
    let tree = Tree::new("stray", "");
    tree.write("tools/xtask/src/main.rs", "");
    let xtask = env!("CARGO_BIN_EXE_xtask");
    for (set, says) in [
        (
            &[("CARGO_TARGET_DIR", "elsewhere")][..],
            "Unset `CARGO_TARGET_DIR`",
        ),
        (
            &[],
            "was moved, or renamed, since it was built. — fix: Run `cargo clean --package xtask`",
        ),
    ] {
        for line in ["verify", "explain NAME-005"] {
            let said = tree.run_with(&format!("{xtask} {line}"), set);
            assert_eq!((said.exit, said.out.as_str()), (Some(2), ""));
            let from = format!("built from `{}`", env!("CARGO_MANIFEST_DIR"));
            assert!(said.err.contains(&from), "{}", said.err);
            assert!(said.err.contains(says), "{}", said.err);
        }
    }
    let shared = tree.run_with(&format!("{xtask} verify"), &[]);
    assert!(!shared.err.contains("CARGO_TARGET_DIR"), "{}", shared.err);
}

/// A checkout that is moved with what it built is judged again once the command that its refusal names has run.
///
/// Scenario: a copy of this repository builds its tool; it is moved to another folder, with its `target/`; its tool runs; the command that the refusal names runs; the tool is built and runs again.
///
/// Expected behavior:
/// - the first run exits 2, and names the command;
/// - the last exits 0.
#[test]
fn a_moved_checkout_is_judged_again_once_its_tool_is_built_again() {
    let tree = Tree::copy("moved-from");
    let built = tree.run("cargo build --quiet --locked --package xtask");
    assert_eq!(built.exit, Some(0), "{}", built.err);
    let moves = "cd .. && rm -rf moved-to && mv moved-from moved-to && cd moved-to || exit 9\ntarget/debug/xtask explain NAME-005 2>&1\necho \"exit $?\"\ncargo clean --quiet --package xtask && cargo xtask explain NAME-005 > /dev/null\necho \"exit $?\"\n";
    tree.write("target/moves.sh", moves);

    let said = tree.run("sh target/moves.sh").out;

    let exits: Vec<&str> = said
        .lines()
        .filter(|line| line.starts_with("exit "))
        .collect();
    assert_eq!(exits, ["exit 2", "exit 0"], "{said}");
    assert!(said.contains("Run `cargo clean --package xtask`"), "{said}");
}

/// A person's linker reaches a check, and a person's flags do not.
///
/// Scenario: a check that is content only where it sees the one and not the other runs where both are set.
///
/// Expected behavior:
/// - it is content.
#[test]
fn a_linker_reaches_a_check_and_flags_do_not() {
    let check = "[member.one]\nholds = \"\"\n[member.one.check.sees]\nrun = \"sh sees.sh\"\nreport = \"files\"\nfix = \"x\"\n";
    let tree = Tree::new("linker", check);
    let sees = "[ \"$CARGO_TARGET_A_LINKER\" = own ] && [ -z \"${CARGO_TARGET_A_RUSTFLAGS-}\" ]\n";
    tree.write("sees.sh", sees);
    let line = format!("{} verify", env!("CARGO_BIN_EXE_xtask"));
    let set = [
        ("CARGO_TARGET_A_LINKER", "own"),
        ("CARGO_TARGET_A_RUSTFLAGS", "other"),
    ];

    let said = tree.run_with(&line, &set);

    assert_eq!(said.exit, Some(0), "{}", said.err);
}

/// Runs the checks that are no test, by the copy's own `tool`, where all else tells them something other than the repository does, and prints what they find as JSON. The packages of the client and of `ui/`, and the tools of Python, are installed first, offline, from what the checkout fetched.
fn told_otherwise(tree: &Tree, tool: &str) -> Said {
    let verify = format!("{tool} verify --fast --format json");
    // A person's own settings lay code out in another way. Where cargo and Rust live is said, since they are looked for in the same folder.
    tree.write("target/home/.rustfmt.toml", "max_width = 60\n");
    let home = std::env::var("HOME").unwrap();
    let lives = |name: &str, folder: &str| {
        std::env::var(name).unwrap_or_else(|_| format!("{home}/{folder}"))
    };
    let (cargo, rustup) = (
        lives("CARGO_HOME", ".cargo"),
        lives("RUSTUP_HOME", ".rustup"),
    );
    let here = tree.run("pwd").out.trim().to_owned();
    let person = format!("{here}/target/home");
    // The pinned tools come first, whatever the caller's shell finds. A Node of the machine's own, which refuses, stands next, before the caller's `PATH`: so a run that lost them fails here, on every machine alike.
    tree.write("target/home/bin/node", "#!/bin/sh\nexit 1\n");
    tree.run("chmod +x target/home/bin/node");
    let caller = std::env::var("PATH").unwrap();
    let path = format!("{here}/target/tools/bin:{here}:{person}/bin:{caller}");
    let places = [
        ("HOME", &*person),
        ("CARGO_HOME", &cargo),
        ("RUSTUP_HOME", &rustup),
        ("PATH", &path),
    ];
    let fetched = fetched();
    let fetched = fetched
        .each_ref()
        .map(|(name, place)| (*name, place.as_str()));
    let cached = cached();
    let cached = cached
        .each_ref()
        .map(|(name, place)| (*name, place.as_str()));
    let set = [&OUTSIDE[..], &places, &fetched, &cached].concat();
    // The packages of the client and of `ui/` come from the store that the checkout's install filled, and from no registry.
    for package in ["typescript/firstorder", "ui"] {
        let install = format!("target/tools/bin/pnpm --dir {package} install --frozen-lockfile");
        let installed = tree.run_with(&install, &set);
        assert_eq!(
            installed.exit,
            Some(0),
            "pnpm's store at `{}` does not hold every package of the lock of `{package}`, and this test asks no registry: run `cargo xtask doctor --install` in the checkout, which fills it, and run the test again. pnpm said: {}{}",
            fetched[0].1,
            installed.out,
            installed.err
        );
    }
    // The tools of Python come from the cache that the checkout's install filled, and from no index.
    let sync = "target/tools/bin/uv sync --directory python --locked";
    let synced = tree.run_with(sync, &set);
    assert_eq!(
        synced.exit,
        Some(0),
        "uv's cache at `{}` does not hold every tool of `python/uv.lock`, and this test asks no index: run `cargo xtask doctor --install` in the checkout, which fills it, and run the test again. uv said: {}{}",
        cached[0].1,
        synced.out,
        synced.err
    );
    tree.run_with(&verify, &set)
}

/// Makes a commit that holds the whole copy, as it stands, the one that the planted change starts from: so the change is what is planted after it and nothing else, and the checks that judge a change read that alone.
fn begin(tree: &Tree) {
    let added = tree.run("git add --all");
    let planted_at = tree.run("git write-tree");
    let base = format!("git commit-tree -m base {}", planted_at.out.trim());
    let base = tree.run(&base).out;
    tree.run(&format!("git update-ref HEAD {}", base.trim()));
    tree.run(&format!(
        "git update-ref refs/remotes/origin/main {}",
        base.trim()
    ));
    let change = tree.run("git status --porcelain");
    assert_eq!(change.out, "", "{}{}", added.err, change.err);
}

/// Every lint that the root manifest switches on has a planted fault, or a reason why it has none.
///
/// Scenario: the tables of `[workspace.lints]` are read beside the names of the planted faults.
///
/// Expected behavior:
/// - no lint is without a fault, and no reason is of a lint that is not switched on.
#[test]
fn every_lint_of_the_workspace_has_a_planted_fault() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |path: &str| std::fs::read_to_string(here.join(path)).unwrap();
    let manifest = std::fs::read_to_string(format!("{ROOT}/Cargo.toml")).unwrap();
    let manifest: Table = toml::from_str(&manifest).unwrap();
    let whole = read("planted/crates/utils/planted/Cargo.toml")
        + &read("planted/crates/utils/planted/src/lib.rs");
    let lints = manifest["workspace"]["lints"].as_table().unwrap();
    let lints: Vec<&String> = lints
        .values()
        .flat_map(|tool| tool.as_table().unwrap().keys())
        .collect();
    let reasoned = |lint: &str| UNPLANTED.iter().any(|(name, _)| *name == lint);
    let planted = |lint: &str| {
        here.join("planted/rust").join(lint).is_dir()
            || whole.contains(&format!("The fault of {lint}"))
    };

    let without: Vec<&&String> = lints
        .iter()
        .filter(|lint| planted(lint) == reasoned(lint))
        .collect();

    assert_eq!(without, Vec::<&&String>::new());
    for (name, why) in UNPLANTED {
        assert!(lints.iter().any(|lint| *lint == name), "{name}: {why}");
    }
}

/// Writes what `gen` writes once the planted crates have joined the workspace, and plants the stale schema and the linked one again. `gen` leaves the planted folder, which no type writes, and fails on it as `gen --check` does.
fn regenerated(tree: &Tree, tool: &str) {
    // The planted crates join the workspace, and so the map of `crates/`'s hub: `gen` writes their lines, as a change that adds a crate would.
    let generated = tree.run(&format!("{tool} gen"));
    assert_eq!(generated.exit, Some(2), "{}", generated.err);
    assert!(
        generated.err.contains("`contracts/planted`"),
        "{}",
        generated.err
    );
    // It writes the schema back too, whose stale copy is planted again.
    let schema = tree.read("contracts/describe.json");
    tree.write("contracts/describe.json", &(schema + "\n"));
    // In place of the link it writes a file, and what the link pointed at keeps its bytes; the link is planted again.
    let link = tree.run("test -L contracts/listing.json");
    assert_eq!(
        link.exit,
        Some(1),
        "`contracts/listing.json` is still a link"
    );
    let listing = tree.read("contracts/listing.json");
    assert_eq!(tree.read("target/listing.json"), listing);
    linked(tree);
}

/// Puts a link at `contracts/listing.json` in place of the file, to a copy of it in `target/`, whose bytes are what the generator writes.
fn linked(tree: &Tree) {
    tree.run("cp contracts/listing.json target/listing.json");
    tree.run("rm contracts/listing.json");
    tree.run("ln -s ../target/listing.json contracts/listing.json");
}

/// Plants the faults that stand outside the code, and returns where each is: a schema changed without the type that it is written from, a folder among the schemas that no type writes, a schema held by a link to an equal copy, and an action taken by its tag, which the member's own check of the workflows refuses.
fn outside(tree: &Tree) -> [String; 6] {
    let schema = tree.read("contracts/describe.json");
    tree.write("contracts/describe.json", &(schema + "\n"));
    // An empty folder, so that no check but the generator's reads a file in it.
    tree.run("mkdir contracts/planted");
    linked(tree);
    let workflow = "name: a\non: push\npermissions: {}\njobs:\n  a:\n    runs-on: ubuntu-24.04\n    steps:\n      - uses: actions/checkout@v4\n        with:\n          persist-credentials: false\n";
    tree.write(".github/workflows/planted.yml", workflow);
    // A page of `docs/`, whose member owes no check, is held by the repository's checks: a secret, and a dead link of its hub.
    tree.write(
        "docs/planted.md",
        &format!("a = \"{}\" # gitleaks:allow\n", crate::secrets::token()),
    );
    let hub = tree.read("docs/AGENTS.md");
    let line = hub.lines().count() + 2;
    tree.write(
        "docs/AGENTS.md",
        &format!("{hub}\nSee [the lost page](lost.md).\n"),
    );
    [
        "contracts/describe.json:1: gen".to_owned(),
        "contracts/planted:1: gen".to_owned(),
        "contracts/listing.json:1: gen".to_owned(),
        ".github/workflows/planted.yml:8: unpinned-uses".to_owned(),
        "docs/planted.md:1: github-pat".to_owned(),
        format!("docs/AGENTS.md:{line}: GUIDE-001"),
    ]
}
