// SPDX-License-Identifier: Apache-2.0
//! The rules that read TypeScript and CSS, beside their planted faults: each counted only under a family whose places the rule's settings judge, as the places' own table puts the family.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use toml::Table;

use super::places;

/// A rule, by its name, with the globs of its scope: the override that switches it on, or the `files` of its rule's file; none where it holds wherever its tool judges.
type Named = (String, Vec<String>);

/// The tool that judges a rule, which says where the members' checks run it.
#[derive(Clone, Copy)]
enum Linter {
    /// oxlint, which judges in the folder of its check, its `at`.
    Oxlint,
    /// ast-grep, which judges in each folder that its check's `ast-grep scan` names.
    AstGrep,
}

/// Every rule that oxlint's settings switch on by name has a planted fault, under a family that those settings judge.
///
/// Scenario: the lines of `.oxlintrc.jsonc` that name a rule, and set it to anything but `off`, each with the globs of the override that holds it, are read beside the folders of the planted faults of each family that the places put beside code.
///
/// Expected behavior:
/// - each such rule has its folder, and there are such rules.
#[test]
fn every_rule_that_oxlint_switches_on_by_name_has_a_planted_fault() {
    let root = root();
    let settings = read(&root, ".oxlintrc.jsonc");
    let mut globs = Vec::new();
    let named = settings.lines().filter_map(|line| {
        if let Some(files) = line.trim().strip_prefix("\"files\": [") {
            globs = overridden(files);
        }
        let (rule, value) = line.trim().strip_prefix('"')?.split_once("\": ")?;
        let (_, rule) = rule.split_once('/')?;
        (!value.starts_with("\"off\"")).then(|| (rule.to_owned(), globs.clone()))
    });
    let named: Vec<Named> = named.collect();

    assert_eq!(
        without_a_fault(&root, Linter::Oxlint, &named),
        Vec::<String>::new()
    );
    assert!(named.len() > 5, "{named:?}");
}

/// Every rule of ours that reads TypeScript has a planted fault, in the folder of its id.
///
/// Scenario: the files of `tools/xtask/rules/` whose language is TypeScript are read beside the folders of the planted faults of each family that the places put beside code, each file by its id up to its first `.`, as a finding names it, and as a rule of every folder of TypeScript.
///
/// Expected behavior:
/// - each such rule has its folder, and there are such rules.
#[test]
fn every_rule_of_ours_that_reads_typescript_has_a_planted_fault() {
    let root = root();
    let ids = ours(&root, "tsx")
        .into_iter()
        .map(|(id, _)| (id, Vec::new()));
    let ids: Vec<Named> = ids.collect();

    assert_eq!(
        without_a_fault(&root, Linter::Oxlint, &ids),
        Vec::<String>::new()
    );
    assert!(ids.len() > 5, "{ids:?}");
}

/// Every rule of ours that reads CSS has a planted fault, under a family whose places its scope takes.
///
/// Scenario: the files of `tools/xtask/rules/` whose language is CSS are read, each by its id up to its first `.` and with the globs of its `files`, beside the folders of the planted faults of each family that the places put beside code and the folders that the members' checks scan with ast-grep.
///
/// Expected behavior:
/// - each such rule has its folder, and the three of the design system's stylesheets are among them.
#[test]
fn every_rule_of_ours_that_reads_css_has_a_planted_fault() {
    let root = root();
    let ids = ours(&root, "css")
        .into_iter()
        .map(|(id, text)| (id, scoped(&text)));
    let ids: Vec<Named> = ids.collect();
    let sheets = [
        "no-looping-animation",
        "shadow-on-buttons-only",
        "type-floor",
    ];

    assert_eq!(
        without_a_fault(&root, Linter::AstGrep, &ids),
        Vec::<String>::new()
    );
    assert!(
        sheets
            .iter()
            .all(|sheet| ids.iter().any(|(id, _)| id == sheet)),
        "{ids:?}"
    );
}

/// The census names a rule whose only planted fault is under a family that its settings do not judge.
///
/// Scenario: in a tree of its own, whose members lint TypeScript at `typescript/firstorder` and at `ui`, `TEST-005`, an id that Rust also plants, is planted for Rust alone, and a rule for `ui/` alone is planted for the client's family and Python's; then each is planted under a family that its settings judge.
///
/// Expected behavior:
/// - first both are named;
/// - then neither is.
#[test]
fn a_rule_planted_only_where_its_settings_do_not_judge_is_named() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("census-matcher");
    let _ = fs::remove_dir_all(&root);
    let lint = |member: &str, at: &str| {
        format!(
            "[member.{member}.check.lint]\nrun = \"pnpm --dir {at} exec oxlint --format github .\"\nat = \"{at}\"\n"
        )
    };
    let members = lint("typescript", "typescript/firstorder") + &lint("ui", "ui");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("members.toml"), members).unwrap();
    let named = [
        ("TEST-005".to_owned(), Vec::new()),
        (
            "consistent-type-imports".to_owned(),
            vec!["ui/**".to_owned()],
        ),
    ];
    let plant =
        |folder: &str| fs::create_dir_all(root.join("tools/xtask/planted").join(folder)).unwrap();
    plant("rust/TEST-005");
    plant("typescript/consistent-type-imports");
    plant("python/consistent-type-imports");
    let elsewhere = without_a_fault(&root, Linter::Oxlint, &named);
    plant("typescript/TEST-005");
    plant("ui/kit/consistent-type-imports");

    let judged = without_a_fault(&root, Linter::Oxlint, &named);

    assert_eq!(elsewhere, ["TEST-005", "consistent-type-imports"]);
    assert_eq!(judged, Vec::<String>::new());
}

/// The census pairs a rule of ours that reads CSS with the folders that ast-grep scans, the tool that holds it, and not with where oxlint judges.
///
/// Scenario: in a tree of its own, whose members lint TypeScript with oxlint at `typescript/firstorder` alone and scan `crates` and `ui` with ast-grep, a stylesheet's rule for `ui/` alone and one with no scope are each planted under `css/`; then the scan of `ui` is taken away.
///
/// Expected behavior:
/// - first only the rule with no scope is named, since it holds where ast-grep scans `crates` too;
/// - then both are.
#[test]
fn a_stylesheet_rule_is_paired_with_the_folders_that_ast_grep_scans() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("census-stylesheets");
    let _ = fs::remove_dir_all(&root);
    let check = |member: &str, name: &str, run: &str, at: &str| {
        format!("[member.{member}.check.{name}]\nrun = \"{run}\"\n{at}")
    };
    let oxlint = "pnpm --dir typescript/firstorder exec oxlint --format github .";
    let lint = check(
        "typescript",
        "lint",
        oxlint,
        "at = \"typescript/firstorder\"\n",
    );
    let crates = check("crates", "rules", "ast-grep scan --json=stream crates", "");
    let ui = check("ui", "rules", "ast-grep scan --json=stream ui", "");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("members.toml"), format!("{lint}{crates}{ui}")).unwrap();
    let named = [
        ("type-floor".to_owned(), vec!["ui/**".to_owned()]),
        ("unscoped".to_owned(), Vec::new()),
    ];
    let plant =
        |rule: &str| fs::create_dir_all(root.join("tools/xtask/planted/css").join(rule)).unwrap();
    plant("type-floor");
    plant("unscoped");
    let scanned = without_a_fault(&root, Linter::AstGrep, &named);
    fs::write(root.join("members.toml"), format!("{lint}{crates}")).unwrap();

    let unscanned = without_a_fault(&root, Linter::AstGrep, &named);

    assert_eq!(scanned, ["unscoped"]);
    assert_eq!(unscanned, ["type-floor", "unscoped"]);
}

/// The root of this repository.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Returns what a file of the repository at `root` holds.
fn read(root: &Path, file: &str) -> String {
    fs::read_to_string(root.join(file)).unwrap()
}

/// Each file of `tools/xtask/rules/` whose language is `language`, by its id up to its first `.`, as a finding names it, with its text.
fn ours(root: &Path, language: &str) -> Vec<(String, String)> {
    let files = fs::read_dir(root.join("tools/xtask/rules")).unwrap();
    let texts = files.map(|file| fs::read_to_string(file.unwrap().path()).unwrap());
    let said = format!("language: {language}");
    let texts = texts.filter(|text| text.lines().any(|line| line == said));
    let ids = texts.filter_map(|text| {
        let id = text.lines().find_map(|line| line.strip_prefix("id: "))?;
        let id = id.split('.').next()?.to_owned();
        Some((id, text))
    });
    ids.collect()
}

/// The globs of a rule file's `files`, written on one line: none where it has none.
fn scoped(text: &str) -> Vec<String> {
    let files = text.lines().find_map(|line| line.strip_prefix("files: ["));
    files.map_or_else(Vec::new, overridden)
}

/// The globs of a list of `files`, an override's or a rule file's, from what follows its `[` on its line.
fn overridden(files: &str) -> Vec<String> {
    let files = files.split(']').next().unwrap_or_default().split(',');
    let files = files.map(|glob| glob.trim().trim_matches('"').to_owned());
    files.filter(|glob| !glob.is_empty()).collect()
}

/// The folders where `linter` judges: the `at` of each check of a member that runs oxlint, or each folder that a check's `ast-grep scan` names.
fn linted(root: &Path, linter: Linter) -> Vec<String> {
    let members: Table = toml::from_str(&read(root, "members.toml")).unwrap();
    let members = members["member"].as_table().unwrap().values();
    let checks = members.filter_map(|member| member.get("check")?.as_table());
    let checks = checks.flat_map(|checks| checks.values());
    let folders = checks.flat_map(|check| {
        let run = check.get("run").and_then(toml::Value::as_str);
        let at = check.get("at").and_then(toml::Value::as_str);
        judging(linter, run.unwrap_or_default(), at)
    });
    folders.collect()
}

/// The folders where a check that runs `run`, from `at`, judges with `linter`: none where it runs another tool.
fn judging(linter: Linter, run: &str, at: Option<&str>) -> Vec<String> {
    match linter {
        Linter::Oxlint if run.contains(" oxlint ") => at.into_iter().map(str::to_owned).collect(),
        Linter::Oxlint => Vec::new(),
        Linter::AstGrep => {
            let words = run.strip_prefix("ast-grep scan ").unwrap_or_default();
            let folders = words.split(' ').filter(|word| !word.starts_with('-'));
            folders
                .filter(|word| !word.is_empty())
                .map(str::to_owned)
                .collect()
        }
    }
}

/// The rules that have no folder under a family that their settings judge: one whose every place `globs` take, in a folder where `linter` judges, and whose places reach each such folder that `globs` touch.
fn without_a_fault(root: &Path, linter: Linter, named: &[Named]) -> Vec<String> {
    let linted = linted(root, linter);
    let planted = root.join("tools/xtask/planted");
    let families = places::families();
    let faulted = |(rule, globs): &Named| {
        let judged: BTreeSet<&String> = linted
            .iter()
            .filter(|folder| touched(globs, folder))
            .collect();
        families.iter().any(|(faults, at)| {
            reached(&linted, globs, at).as_ref() == Some(&judged)
                && planted.join(faults).join(rule).is_dir()
        })
    };
    let without = named.iter().filter(|named| !faulted(named));
    without.map(|(rule, _)| rule.clone()).collect()
}

/// The folders where the rule's tool judges that hold the places `at`; none where a place is one that `globs` do not take, or lies in no such folder.
fn reached<'a>(
    linted: &'a [String],
    globs: &[String],
    at: &[&str],
) -> Option<BTreeSet<&'a String>> {
    let folder = |place: &&str| {
        let taken = globs.is_empty() || globs.iter().any(|glob| within(place, folder_of(glob)));
        let folder = linted.iter().find(|folder| within(place, folder));
        folder.filter(|_| taken)
    };
    at.iter().map(folder).collect()
}

/// Whether `globs` take any file of the folder where the rule's tool judges: none take every one.
fn touched(globs: &[String], folder: &str) -> bool {
    let touches =
        |glob: &String| within(folder, folder_of(glob)) || within(folder_of(glob), folder);
    globs.is_empty() || globs.iter().any(touches)
}

/// The folder that a glob of a rule's scope takes whole, `<folder>/**`, the one form that the census reads.
fn folder_of(glob: &str) -> &str {
    glob.strip_suffix("/**")
        .unwrap_or_else(|| panic!("the census reads a glob `<folder>/**` alone, and not `{glob}`"))
}

/// Whether `path` is `folder`, or lies below it.
fn within(path: &str, folder: &str) -> bool {
    path == folder
        || path
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}
