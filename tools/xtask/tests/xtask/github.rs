// SPDX-License-Identifier: Apache-2.0
//! The tests of what holds the repository on GitHub: its workflows, the rules of `main`, and its code owners.

use crate::tree::Tree;

mod semantic;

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
    let tree = Tree::checked("ci-zizmor", ["crates", "workflows"], &["zizmor.yml"]);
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

/// A workflow that a privileged trigger starts is refused, and so is a cache in one that a tag starts, by the check of the workflows that `members.toml` lists.
///
/// Scenario: the check, as `members.toml` runs it, reads three workflows: one that `pull_request_target` starts, one that `workflow_run` starts, and one that a tag starts, whose job restores a cache.
///
/// Expected behavior:
/// - there are three findings: `zizmor/dangerous-triggers` at the trigger of each of the first two, and `zizmor/cache-poisoning` at the step of the third.
#[test]
fn a_privileged_trigger_and_a_cache_where_a_tag_starts_are_refused() {
    let tree = Tree::checked("ci-triggers", ["crates", "workflows"], &["zizmor.yml"]);
    let job = "permissions: {}\njobs:\n  a:\n    runs-on: ubuntu-24.04\n    steps:\n";
    let cache = "      - uses: actions/cache@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0\n        with:\n          path: a\n          key: a\n";
    for (file, text) in [
        (
            "a",
            format!("name: a\non: pull_request_target\n{job}      - run: echo a\n"),
        ),
        (
            "b",
            format!(
                "name: b\non:\n  workflow_run:\n    workflows: [a]\n{job}      - run: echo b\n"
            ),
        ),
        (
            "c",
            format!("name: c\non:\n  push:\n    tags: [\"v*\"]\n{job}{cache}"),
        ),
    ] {
        tree.write(&format!(".github/workflows/{file}.yml"), &text);
    }

    let said = tree.xtask("verify");

    assert_eq!(said.exit, Some(1), "{}{}", said.out, said.err);
    assert_eq!(
        said.placed(),
        [
            "[zizmor/cache-poisoning] .github/workflows/c.yml:10",
            "[zizmor/dangerous-triggers] .github/workflows/a.yml:2",
            "[zizmor/dangerous-triggers] .github/workflows/b.yml:3",
        ],
        "{}",
        said.out
    );
}

/// The cases of `a_cache_in_a_job_that_may_write_is_refused`, a line each: the file, the line of its finding or `-` for none, the workflow's own rights, the job's or `-` where it states none, and the step's action with its one input.
const CACHES: &str = "\
restores | 9 | {} | {contents: write} | actions/cache/restore@v6
token | 9 | {} | {id-token: write} | actions/cache@v6
all | 9 | {} | write-all | Swatinem/rust-cache@v2
top | 9 | {packages: write} | - | actions/cache@v6
go | 9 | {} | {contents: write} | actions/setup-go@v6
mise | 9 | {} | {contents: write} | jdx/mise-action@v3
node | 9 | {} | {contents: write} | actions/setup-node@v7
uv | 9 | {} | {contents: write} | astral-sh/setup-uv@v10
buildx | 9 | {} | {contents: write} | docker/setup-buildx-action@v4
java | 11 | {} | {contents: write} | actions/setup-java@v5 cache: maven
layers | 11 | {} | {contents: write} | docker/build-push-action@v6 cache-from: type=gha
node-on | 11 | {} | {contents: write} | actions/setup-node@v7 package-manager-cache: true
uv-on | 11 | {} | {contents: write} | astral-sh/setup-uv@v10 enable-cache: true
buildx-on | 11 | {} | {contents: write} | docker/setup-buildx-action@v4 cache-binary: true
bundler-on | 11 | {} | {contents: write} | ruby/setup-ruby@v1 bundler-cache: true
use-on | 11 | {} | {contents: write} | an-owner/an-action@v1 use-cache: true
gha-on | 11 | {} | {contents: write} | an-owner/an-action@v1 use-gha-cache: true
sccache-on | 11 | {} | {contents: write} | an-owner/an-action@v1 sccache: true
cased | 9 | {} | {contents: write} | Actions/Cache@v6
cased-go | 9 | {} | {contents: write} | Actions/Setup-Go@v6
cased-mise | 9 | {} | {contents: write} | JDX/Mise-Action@v3
cased-node | 9 | {} | {contents: write} | Actions/Setup-Node@v7
cased-uv | 9 | {} | {contents: write} | Astral-SH/Setup-UV@v10
cased-buildx | 9 | {} | {contents: write} | Docker/Setup-Buildx-Action@v4
cased-input | 11 | {} | {contents: write} | actions/setup-java@v5 Cache: maven
cased-saves | - | {} | {contents: write} | Actions/Cache/Save@v6
cased-go-off | - | {} | {contents: write} | actions/setup-go@v6 Cache: false
cased-node-off | - | {} | {contents: write} | actions/setup-node@v7 Package-Manager-Cache: false
cased-uv-off | - | {} | {contents: write} | astral-sh/setup-uv@v10 Enable-Cache: false
cased-buildx-off | - | {} | {contents: write} | docker/setup-buildx-action@v4 Cache-Binary: false
java-none | - | {} | {contents: write} | actions/setup-java@v5 cache: ''
java-off | - | {} | {contents: write} | actions/setup-java@v5 cache: 'false'
reads | - | {} | {contents: read} | actions/cache@v6
narrowed | - | {packages: write} | {} | actions/cache@v6
saves | - | {} | {contents: write} | actions/cache/save@v6
go-off | - | {} | {contents: write} | actions/setup-go@v6 cache: false
mise-off | - | {} | {contents: write} | jdx/mise-action@v3 cache: false
node-off | - | {} | {contents: write} | actions/setup-node@v7 package-manager-cache: false
uv-off | - | {} | {contents: write} | astral-sh/setup-uv@v10 enable-cache: false
buildx-off | - | {} | {contents: write} | docker/setup-buildx-action@v4 cache-binary: false
artifact | - | {} | {contents: write} | actions/download-artifact@v8
";

/// The workflows of the same test that are written in another form than its cases are: the file, the line of its finding or `-` for none, and its text.
const WRITTEN: [(&str, &str, &str); 7] = [
    (
        "anchored-jobs.yml",
        "3",
        "permissions: {}\n&j jobs:\n  a: {permissions: {contents: write}, steps: [{uses: actions/cache@v6}]}\n",
    ),
    (
        "jobs-key.yml",
        "4",
        "name: &j jobs\npermissions: {}\n*j :\n  a: {permissions: {contents: write}, steps: [{uses: actions/cache@v6}]}\n",
    ),
    (
        "suffix.yaml",
        "5",
        "permissions: {}\njobs:\n  a:\n    permissions: {contents: write}\n    steps: [{uses: actions/cache@v6}]\n",
    ),
    (
        "flow.yml",
        "2",
        "permissions: {}\njobs: {a: {permissions: {contents: write}, steps: [{uses: an-owner/an-action@v1, with: {cache: a}}]}}\n",
    ),
    (
        "quoted.yml",
        "6",
        "\"permissions\": {}\n\"jobs\":\n  \"a\":\n    \"permissions\": {\"contents\": \"write\"}\n    \"steps\":\n      - \"uses\": \"actions/cache@v6\"\n",
    ),
    (
        "alias.yml",
        "9",
        "permissions: {}\njobs:\n  a:\n    permissions: {}\n    steps: &steps\n      - uses: actions/cache@v6\n  b:\n    permissions: {contents: write}\n    steps: *steps\n",
    ),
    (
        "alias-reads.yml",
        "-",
        "permissions: {}\njobs:\n  a:\n    permissions: {}\n    steps: &steps\n      - uses: actions/cache@v6\n  b:\n    permissions: {contents: read}\n    steps: *steps\n",
    ),
];

/// The cases of the same test with an alias or an anchor of YAML, a line each: the file, the line of its finding or `-` for none, the workflow's own rights, and its two jobs, of which `a` stands on line 3 and `b` on line 4.
const ALIASED: &str = "\
step | 4 | {} | {permissions: {}, steps: [&c {uses: actions/cache@v6}]} | {permissions: {contents: write}, steps: [*c]}
inputs | 4 | {} | {permissions: {}, steps: [{uses: actions/setup-java@v5, with: &w {cache: maven}}]} | {permissions: {contents: write}, steps: [{uses: actions/setup-java@v5, with: *w}]}
name | 4 | {} | {permissions: {}, steps: [{uses: &c actions/cache@v6}]} | {permissions: {contents: write}, steps: [{uses: *c}]}
rights | 4 | {} | {permissions: &p {contents: read}, steps: [{run: a}]} | {permissions: *p, steps: [{run: a}]}
right | 4 | {} | {permissions: {}, env: {A: &w write}, steps: [{run: a}]} | {permissions: {contents: *w}, steps: [{run: a}]}
rights-key | 4 | {} | {permissions: {}, env: {A: &p permissions}, steps: [{run: a}]} | {*p : {contents: write}, steps: [{run: a}]}
anchored-name | 4 | {} | {permissions: {}, steps: [{run: a}]} | {permissions: {contents: write}, steps: [{uses: &c actions/cache@v6}]}
anchored-right | 4 | {} | {permissions: {}, steps: [{run: a}]} | {permissions: {contents: &w write}, steps: [{run: a}]}
anchored-all | 4 | {} | {permissions: {}, steps: [{run: a}]} | {permissions: &w write-all, steps: [{run: a}]}
anchored-key | 4 | {} | {permissions: {}, steps: [{run: a}]} | {&p permissions: {contents: write}, steps: [{run: a}]}
anchored-top | 4 | &w write-all | {permissions: {}, steps: [{run: a}]} | {steps: [{uses: actions/cache@v6}]}
whole | 3 | {} | &a {permissions: {contents: write}, steps: [{run: a}]} | *a
aliased-reads | - | {} | {permissions: {}, env: &e {A: a}, steps: [&c {uses: actions/cache@v6}]} | {permissions: {contents: &r read}, env: *e, steps: [*c, {uses: &n actions/setup-java@v5, with: {cache: maven}}]}
";

/// A cache that a job restores is refused where the job holds a right to write or an identity token, whichever action restores it, and however the job publishes; and so is each alias and each anchor of YAML in such a job, through which a cache could pass unread.
///
/// Scenario: the check of our rules, as `members.toml` runs it, reads one workflow for each case, started by hand, whose one job gives its rights and holds one step. In the refused ones the job may write, by its own rights or by the workflow's, and the step restores a cache: by a cache action, by each input that turns on an action's own, or by a set-up action that restores one by itself, the name of the action or of the input in small letters or in others. In the others the job may only read, or the step saves a cache, turns off a set-up action's own, or takes an artifact. Beside them stand a workflow whose file ends in `.yaml`, one in YAML's flow style, one with its keys in quotes, one with an anchor before the key `jobs` and one whose key `jobs` an alias gives, each with such a cache, and two whose second job takes the steps of the first by an alias: in the one it may write, and in the other it may only read. Last come workflows of two jobs. In the refused ones a job that may write takes one step, an action's inputs, an action's name, its rights, one right or the key of its rights by an alias; or holds an anchor before a name, a right, its rights or their key, or before the whole job, which the second then is; or takes its rights from a workflow that gives them after an anchor. In the other, two jobs that may only read share a step and an environment, and hold anchors before a right and a name.
///
/// Expected behavior:
/// - each refused workflow holds one finding, SEC-003's, at the line of the action, of the input, of the alias or of the anchor, which says what `explain SEC-003` says to do;
/// - no other workflow holds one.
#[test]
fn a_cache_in_a_job_that_may_write_is_refused() {
    let tree = Tree::ruled("ci-caches", "crates", "SEC-003");
    let mut refused = Vec::new();
    for (file, line, text) in WRITTEN {
        let path = format!(".github/workflows/{file}");
        tree.write(&path, text);
        if line != "-" {
            refused.push(format!("[SEC-003] {path}:{line}"));
        }
    }
    for case in ALIASED.lines() {
        let [file, line, top, a, b] =
            <[&str; 5]>::try_from(case.split(" | ").collect::<Vec<_>>()).unwrap();
        let path = format!(".github/workflows/{file}.yml");
        tree.write(
            &path,
            &format!("permissions: {top}\njobs:\n  a: {a}\n  b: {b}\n"),
        );
        if line != "-" {
            refused.push(format!("[SEC-003] {path}:{line}"));
        }
    }
    for case in CACHES.lines() {
        let [file, line, top, own, step] =
            <[&str; 5]>::try_from(case.split(" | ").collect::<Vec<_>>()).unwrap();
        // A job that states no rights holds a line of another key there, so that each step stands at one line.
        let own = if own == "-" {
            "timeout-minutes: 5".to_owned()
        } else {
            format!("permissions: {own}")
        };
        let (action, input) = step.split_once(' ').unwrap_or((step, "name: a"));
        let path = format!(".github/workflows/{file}.yml");
        tree.write(
            &path,
            &format!("name: a\non: workflow_dispatch\npermissions: {top}\njobs:\n  a:\n    runs-on: ubuntu-24.04\n    {own}\n    steps:\n      - uses: {action}\n        with:\n          {input}\n      - run: gh release create a\n"),
        );
        if line != "-" {
            refused.push(format!("[SEC-003] {path}:{line}"));
        }
    }
    refused.sort();

    let said = tree.xtask("verify");

    assert_eq!(said.exit, Some(1), "{}{}", said.out, said.err);
    assert_eq!(said.placed(), refused, "{}", said.out);
    tree.says_explained(&said.out, "[SEC-003] ", "SEC-003");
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
