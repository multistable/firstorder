// SPDX-License-Identifier: Apache-2.0
//! The tests of what holds the repository on GitHub: its workflows, the rules of `main`, and its code owners.

use crate::tree::Tree;

/// Returns a repository on `main` with one commit.
fn repository(name: &str) -> Tree {
    let tree = Tree::new(name, "[member.one]\nholds = \"\"\n");
    tree.run("git init --quiet --initial-branch main");
    tree.write(".gitignore", "/target\n");
    tree.run("git add --all");
    tree.run("git commit --quiet --message all");
    tree
}

/// An action that is not pinned by its commit is refused, by the check of the workflows that `members.toml` lists.
///
/// Scenario: the check, as `members.toml` runs it, reads a workflow whose one step takes an action by its tag, then by its commit; then a workflow that cannot be read stands beside it.
///
/// Expected behavior:
/// - the first exits 1 with a finding of `zizmor/unpinned-uses` at the step's line;
/// - the second exits 0;
/// - the third exits 2: a workflow that cannot be read is a tool that failed, never one that passed.
#[test]
fn an_unpinned_action_is_refused() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let members: toml::Table =
        toml::from_str(&std::fs::read_to_string(here.join("../../members.toml")).unwrap()).unwrap();
    let run = members["member"]["crates"]["check"]["workflows"]["run"]
        .as_str()
        .unwrap();
    let check = format!(
        "[member.one.check.workflows]\nrun = \"{run}\"\nreport = \"zizmor\"\nfix = \"x\"\n"
    );
    let tree = Tree::new("ci-zizmor", &format!("[member.one]\nholds = \"\"\n{check}"));
    tree.write(
        "tools/xtask/tools.toml",
        &std::fs::read_to_string(here.join("tools.toml")).unwrap(),
    );
    tree.write(
        "zizmor.yml",
        &std::fs::read_to_string(here.join("../../zizmor.yml")).unwrap(),
    );
    tree.tools();
    let step = |uses: &str| {
        format!(
            "name: a\non: push\npermissions: {{}}\njobs:\n  a:\n    runs-on: ubuntu-24.04\n    steps:\n      - uses: {uses}\n        with:\n          persist-credentials: false\n"
        )
    };
    tree.write(".github/workflows/a.yml", &step("actions/checkout@v4"));
    let said = tree.xtask("verify");
    assert_eq!(said.exit, Some(1), "{}{}", said.out, said.err);
    assert!(
        said.out
            .starts_with("[zizmor/unpinned-uses] .github/workflows/a.yml:8: "),
        "{}",
        said.out
    );
    tree.write(
        ".github/workflows/a.yml",
        &step("actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1"),
    );
    let said = tree.xtask("verify");
    assert_eq!(said.exit, Some(0), "{}{}", said.out, said.err);
    tree.write(".github/workflows/b.yml", "jobs: [\n");
    let said = tree.xtask("verify");
    assert_eq!(said.exit, Some(2), "{}{}", said.out, said.err);
}

/// The rules that GitHub applies to `main` are held to the file that names them, whole.
///
/// Scenario: the file names two rules, one with parameters; the API answers with both, as named; then in each way that differs: a rule missing, a parameter that the file lacks, a count that changed, a merge method added, a parameter missing, a switch that differs, and a rule that the file does not name.
///
/// Expected behavior:
/// - the first exits 0;
/// - each other exits 1, with one finding of `CI-003` that names what differs, at the line of the rule it is about, or at the head for the rule not named, and says what `explain CI-003` says to do.
#[test]
fn the_rules_of_main_are_those_the_file_names() {
    let tree = repository("ci-rules");
    tree.write(".github/rules.toml", "[[rule]]\ntype = \"deletion\"\n\n[[rule]]\ntype = \"pull_request\"\n\n[rule.parameters]\nallowed_merge_methods = [\"squash\"]\nrequired_approving_review_count = 0\nrequire_last_push_approval = false\n");
    let judged = |live: &str| {
        tree.write("target/rules.json", live);
        tree.xtask("ci rules --live target/rules.json")
    };
    let rules = |parameters: &str| {
        format!(
            r#"[{{"type": "deletion"}}, {{"type": "pull_request", "parameters": {{{parameters}}}}}]"#
        )
    };
    let named = r#""allowed_merge_methods": ["squash"], "required_approving_review_count": 0, "require_last_push_approval": false"#;
    let said = judged(&rules(named));
    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(0), ""),
        "{}",
        said.err
    );
    let pulled = format!(r#"[{{"type": "pull_request", "parameters": {{{named}}}}}]"#);
    for (live, at, word) in [
        (pulled, 1, "no rule `deletion`"),
        (
            rules(&format!(r#"{named}, "required_reviewers": []"#)),
            4,
            "in `required_reviewers`",
        ),
        (
            rules(&named.replace("count\": 0", "count\": 1")),
            4,
            "in `required_approving_review_count`",
        ),
        (
            rules(&named.replace(r#"["squash"]"#, r#"["squash", "merge"]"#)),
            4,
            "in `allowed_merge_methods`",
        ),
        (
            rules(&named.replace(r#", "require_last_push_approval": false"#, "")),
            4,
            "in `require_last_push_approval`",
        ),
        (
            rules(&named.replace("approval\": false", "approval\": true")),
            4,
            "in `require_last_push_approval`",
        ),
        (
            format!(
                r#"{}, {{"type": "creation"}}]"#,
                rules(named).trim_end_matches(']')
            ),
            1,
            "`creation`, which",
        ),
    ] {
        let said = judged(&live);
        assert_eq!(said.exit, Some(1), "{live}");
        let start = format!("[CI-003] .github/rules.toml:{at}: ");
        assert!(
            said.out.starts_with(&start)
                && said.out.contains(word)
                && said.out.lines().count() == 1,
            "{live}: {}",
            said.out
        );
        tree.says_explained(&said.out, &start, "CI-003");
    }
}

/// The repository's own file names the rules of `main` as GitHub gave them on the day that the file names.
///
/// Scenario: `.github/rules.toml` is held to the answer of the API that was recorded that day.
///
/// Expected behavior:
/// - it exits 0, so a parameter cut from the file fails here, and not only at night.
#[test]
fn the_file_names_the_rules_of_main_as_they_were() {
    let tree = repository("ci-own-rules");
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    tree.write(
        ".github/rules.toml",
        &std::fs::read_to_string(here.join("../../.github/rules.toml")).unwrap(),
    );
    tree.write(
        "target/rules.json",
        &std::fs::read_to_string(here.join("tests/xtask/main-rules.json")).unwrap(),
    );
    let said = tree.xtask("ci rules --live target/rules.json");
    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(0), ""),
        "{}",
        said.err
    );
}

/// `.github/CODEOWNERS` gives each held path to the maintainer, and nothing else: the same list as `tools/xtask/door.toml`.
///
/// Scenario: both files of this repository are read, beside the files that git lists.
///
/// Expected behavior:
/// - the paths of the one are those of the other, each once, a file written as a file and a folder as a folder;
/// - every line names the one owner, the maintainer;
/// - every held path is a file that git lists, or a folder that holds one, but `UNCOMMITTED`'s.
#[test]
fn the_code_owners_are_the_held_paths() {
    /// The held paths that no checkout commits: a session's own leave, held so that no session writes it.
    const UNCOMMITTED: [&str; 1] = [".claude/settings.local.json"];
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let door: toml::Table =
        toml::from_str(&std::fs::read_to_string(root.join("tools/xtask/door.toml")).unwrap())
            .unwrap();
    let held: Vec<&str> = door["held"]
        .as_array()
        .unwrap()
        .iter()
        .map(|path| path.as_str().unwrap())
        .collect();
    let owners = std::fs::read_to_string(root.join(".github/CODEOWNERS")).unwrap();
    let lines: Vec<Vec<&str>> = owners
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| line.split_whitespace().collect())
        .collect();
    let written: Vec<String> = held
        .iter()
        .map(|path| {
            if root.join(path).is_dir() {
                format!("/{path}/")
            } else {
                format!("/{path}")
            }
        })
        .collect();
    let paths: Vec<&str> = lines.iter().map(|words| words[0]).collect();
    let listed = std::process::Command::new("git")
        .arg("ls-files")
        .current_dir(&root)
        .output()
        .unwrap();
    let listed = String::from_utf8(listed.stdout).unwrap();
    let absent: Vec<&&str> = held
        .iter()
        .filter(|path| !UNCOMMITTED.contains(path))
        .filter(|path| {
            !listed.lines().any(|file| {
                file.strip_prefix(**path)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
            })
        })
        .collect();

    assert_eq!(paths, written);
    assert!(
        lines.iter().all(|words| words[1..] == ["@raufer"]),
        "{owners}"
    );
    assert!(absent.is_empty(), "held, and not in the tree: {absent:?}");
}
