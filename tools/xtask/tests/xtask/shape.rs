// SPDX-License-Identifier: Apache-2.0
//! The tree's shape: how full a folder is, whose lints a crate takes, and which examples have a twin.

use crate::tree::{ROOT, Tree, unread};

mod examples;

/// The shape is read from the files that git lists and that are there, committed or not, and from the crates of the workspace.
///
/// Scenario: the command is first run where there is no repository. Then one commit holds a folder of 15 files, one of 16, and one of 16 of which one is then deleted; another of 16 is added and not committed. Of TypeScript, a folder holds 16 files, and another 8 files of each language, beside a file that is no code; a folder holds 16 files that the generator wrote, under its whole header, one of them with ast-grep's word, and another 16 files that a person wrote, which say "and never by hand" in their opening lines, one of them with the word; one file holds ast-grep's word at the end of a line of code, and another holds it on its own line, as Rust allows. Of three crates, one takes the workspace's lints, one sets its own in their place, and one says nothing of them.
///
/// Expected behavior:
/// - outside a repository the command exits 2, and names no fault;
/// - then the three folders of 16 are findings, and the one of two languages, and the one of what a person wrote, and each line of TypeScript that holds the word, the generator's among them, and the two crates that do not take the lints, and nothing else: no folder of what the generator wrote;
/// - each finding of a folder or of a crate's lints says what `explain` says to do of its rule.
#[test]
fn the_shape_is_read_from_what_is_there() {
    let tree = Tree::new("shape", "");
    let code = |folder: &str, files: usize| {
        (0..files).for_each(|n| tree.write(&format!("{folder}/{n}.rs"), ""));
    };
    code("even", 15);
    code("full", 16);
    code("gone", 16);
    (0..16).for_each(|n| tree.write(&format!("typed/{n}.ts"), ""));
    for n in 0..8 {
        tree.write(&format!("mixed/{n}.rs"), "");
        tree.write(&format!("mixed/{n}.tsx"), "");
    }
    tree.write("mixed/package.json", "{}");
    let word = concat!("ast-grep", "-ignore");
    let written = "// SPDX-License-Identifier: Apache-2.0\n// Written from `contracts/a.json`, and never by hand, by:\n//     pnpm --dir typescript/firstorder run generate\n";
    (0..16).for_each(|n| tree.write(&format!("written/{n}.ts"), written));
    tree.write("written/0.ts", &format!("{written}fail(); // {word}\n"));
    let phrased = "// SPDX-License-Identifier: Apache-2.0\n// What it is, written once and never by hand again.\n";
    (0..16).for_each(|n| tree.write(&format!("phrased/{n}.ts"), phrased));
    tree.write("phrased/0.ts", &format!("{phrased}fail(); // {word}\n"));
    tree.write(
        "quiet/end.ts",
        &format!("// What it is.\nfail(); // {word}\n"),
    );
    let alone = format!("// What it is.\n// It is planted.\n// {word}: NAME-006\nfail();\n");
    tree.write("quiet/alone.ts", &alone);
    let crates = [
        ("on", "[lints]\nworkspace = true\n"),
        ("own", "[lints]\nrust.unsafe_code = \"allow\"\n"),
        ("bare", ""),
    ];
    for (name, lints) in crates {
        let package = format!("[package]\nname = \"{name}\"\nedition = \"2024\"\n{lints}");
        tree.write(&format!("{name}/Cargo.toml"), &package);
        tree.write(&format!("{name}/src/lib.rs"), "");
    }
    let root =
        "[workspace]\nresolver = \"3\"\nmembers = [\"on\", \"own\", \"bare\"]\n[workspace.lints]\n";
    tree.write("Cargo.toml", root);
    let outside = tree.xtask("shape");
    tree.run("git init --quiet");
    tree.run("cargo generate-lockfile --offline");
    tree.run("git add .");
    assert_eq!(tree.run("git commit --quiet --message all").exit, Some(0));
    tree.run("rm gone/0.rs");
    code("new", 16);

    let shape = tree.xtask("shape");

    assert_eq!((outside.exit, outside.out.as_str()), (Some(2), ""));
    let places = shape
        .out
        .lines()
        .map(|line| line.split(": ").next().unwrap());
    let places: Vec<&str> = places.collect();
    let owed = [
        "[LINTS-002] phrased/0.ts:3",
        "[LINTS-002] quiet/alone.ts:3",
        "[LINTS-002] quiet/end.ts:2",
        "[LINTS-002] written/0.ts:4",
        "[STRUCT-006] full:1",
        "[STRUCT-006] mixed:1",
        "[STRUCT-006] new:1",
        "[STRUCT-006] phrased:1",
        "[STRUCT-006] typed:1",
        "[LINTS-001] bare/Cargo.toml:1",
        "[LINTS-001] own/Cargo.toml:1",
    ];
    assert_eq!(
        (shape.exit, places),
        (Some(1), owed.to_vec()),
        "{}",
        shape.err
    );
    tree.says_explained(&shape.out, "[STRUCT-006]", "STRUCT-006");
    tree.says_explained(&shape.out, "[LINTS-001]", "LINTS-001");
}

/// A comment that turns ast-grep off in a workflow or in a chart names the one rule that it turns off, under a comment that says why, or is refused.
///
/// Scenario: in a repository with one crate, a workflow and a chart's rendered copy each turn off one rule on the line below, under a comment that says why. Beside them, a workflow of each suffix and a chart's file of each hold a comment that names no rule; and other workflows hold one that names a rule and gives no reason, one that names two rules, one that names LINTS-002, one that no line follows, and one at the end of a line. A file of YAML that no rule of ours reads holds a comment that names no rule.
///
/// Expected behavior:
/// - each comment but the first two and the last is a finding of LINTS-002, at its line, which says to put a comment of YAML's that names its rule; and there is no other finding.
#[test]
fn a_comment_in_yaml_that_turns_a_rule_off_names_it_and_says_why() {
    let tree = Tree::new("shape-yaml", "");
    tree.run("git init --quiet");
    tree.write(
        "Cargo.toml",
        "[package]\nname = \"one\"\nedition = \"2024\"\n[lints]\nworkspace = true\n[workspace]\n[workspace.lints]\n",
    );
    tree.write("src/lib.rs", "");
    tree.run("cargo generate-lockfile --offline");
    let word = concat!("ast-grep", "-ignore");
    let whole = format!("a: a\n# It is planted.\n# {word}: SEC-003\nb: b\n");
    let bare = format!("a: a\n# It is planted.\n# {word}\nb: b\n");
    let held = [
        (".github/workflows/whole.yml", whole.clone()),
        ("charts/a/ci/rendered/whole.yaml", whole),
        ("docs/a.yml", bare.clone()),
    ];
    let refused = [
        (".github/workflows/bare.yaml", bare.clone()),
        (".github/workflows/bare.yml", bare.clone()),
        (
            ".github/workflows/end.yml",
            format!("a: a\n# It is planted.\nb: b # {word}: SEC-003\nc: c\n"),
        ),
        (
            ".github/workflows/itself.yml",
            format!("a: a\n# It is planted.\n# {word}: LINTS-002\nb: b\n"),
        ),
        (
            ".github/workflows/last.yml",
            format!("a: a\n# It is planted.\n# {word}: SEC-003\n"),
        ),
        (
            ".github/workflows/silent.yml",
            format!("a: a\nb: b\n# {word}: SEC-003\nc: c\n"),
        ),
        (
            ".github/workflows/two.yml",
            format!("a: a\n# It is planted.\n# {word}: SEC-002, SEC-003\nb: b\n"),
        ),
        ("charts/a/values.yaml", bare.clone()),
        ("charts/a/values.yml", bare),
    ];
    for (file, text) in held.iter().chain(&refused) {
        tree.write(file, text);
    }

    let shape = tree.xtask("shape");

    let owed = refused
        .each_ref()
        .map(|(file, _)| format!("[LINTS-002] {file}:3"));
    assert_eq!(
        (shape.exit, shape.placed()),
        (Some(1), owed.each_ref().map(String::as_str).to_vec()),
        "{}{}",
        shape.out,
        shape.err
    );
    let form = format!("Or put `# {word}: <rule>` on its own line");
    assert!(
        shape.out.lines().all(|line| line.contains(&form)),
        "{}",
        shape.out
    );
}

/// The shape is a check of the repository, which every change owes: it counts the files of code of Rust and of TypeScript wherever they stand, so a change to one member's alone, as to TypeScript's, runs it.
///
/// Scenario: the repository's `members.toml` is read.
///
/// Expected behavior:
/// - `xtask shape` is a check of `[repository]`, and of no member.
#[test]
fn the_shape_is_owed_by_every_change() {
    let text = std::fs::read_to_string(format!("{ROOT}/members.toml")).unwrap();
    let listed: toml::Table = toml::from_str(&text).unwrap();
    let runs = |checks: &toml::Value| {
        let checks = checks.as_table().into_iter().flatten();
        let mut said = checks.filter_map(|(_, check)| check.get("run")?.as_str());
        said.any(|run| run.starts_with("xtask shape"))
    };
    let members = listed["member"].as_table().unwrap();
    let owners = members
        .iter()
        .filter(|(_, member)| member.get("check").is_some_and(runs));
    let owners: Vec<&String> = owners.map(|(name, _)| name).collect();

    assert!(runs(&listed["repository"]["check"]), "{text}");
    assert_eq!(owners, Vec::<&String>::new());
}

/// A file that the shape reads and cannot is a failure, and is never taken for an empty one.
///
/// Scenario: a repository of one crate holds a file of TypeScript and a workflow, each with a comment that turns ast-grep off and names no rule. The check runs while nobody may open the one, and then the other.
///
/// Expected behavior:
/// - each run exits 2, with no finding, and says in one line that the file cannot be read.
#[test]
fn a_file_that_the_shape_cannot_read_is_a_failure() {
    let tree = Tree::new("shape-unread", "");
    tree.run("git init --quiet");
    tree.write(
        "Cargo.toml",
        "[package]\nname = \"one\"\nedition = \"2024\"\n[lints]\nworkspace = true\n[workspace]\n[workspace.lints]\n",
    );
    tree.write("src/lib.rs", "");
    tree.run("cargo generate-lockfile --offline");
    let word = concat!("ast-grep", "-ignore");
    let files = ["quiet/a.ts", ".github/workflows/a.yml"];
    tree.write(
        files[0],
        &format!("// It is planted.\n// {word}\nfail();\n"),
    );
    tree.write(
        files[1],
        &format!("a: a\n# It is planted.\n# {word}\nb: b\n"),
    );

    let open = tree.xtask("shape");
    let closed = files.map(|file| tree.closed(file, || tree.xtask("shape")).whole());

    assert_eq!(open.placed().len(), 2, "{}{}", open.out, open.err);
    assert_eq!(closed, files.map(unread));
}
