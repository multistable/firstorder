// SPDX-License-Identifier: Apache-2.0
//! Which build the program says that it is, at `/readyz`, asked of the built program; what its build script takes of a merge, reached by its path, since a script publishes nothing, and the names that the program takes it by, read from its module; and the steps of the two workflows that hand it a merge's version and commit, read from the workflows and run with a stand-in for cargo.

use std::collections::BTreeMap;
use std::process::Command;

use serde_json::{Value, json};

use super::{fresh, front_of, started, stopped_with_errors};
use crate::calls::{answer_text, parsed};
use crate::logged::{logged, no_database};
use crate::organisations::migrated;
use crate::schema::admitted;

/// The program's build script.
#[path = "../../../build.rs"]
mod script;

/// The schema of what `/readyz` answers of the program, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../../contracts/ready.json");

/// The workflow that builds the image of each merge and pushes it.
const IMAGE: &str = include_str!("../../../../../../.github/workflows/image.yml");

/// The workflow that builds the program, which the first calls.
const BUILD: &str = include_str!("../../../../../../.github/workflows/build.yml");

/// The program's module that takes what its build script hands on.
const TAKING: &str = include_str!("../../../src/serve/ready.rs");

/// The two variables by which a build is told of a merge, its version's and its commit's.
const VARIABLES: [&str; 2] = ["FIRSTORDER_BUILD_VERSION", "FIRSTORDER_BUILD_COMMIT"];

/// A merge's version, of the workspace's version `0.1.0-alpha.1`, made up.
const VERSION: &str = "0.1.0-alpha.1.17";

/// That merge's commit.
const COMMIT: &str = "4f0c1d2e3b5a69788796a5b4c3d2e1f00f1e2d3c";

/// Returns the names of the headers of `answer`, a whole text of [`answer_text`]'s, in the order of the alphabet. The one that says when the answer was sent is not in that text.
fn headers(answer: &str) -> Vec<&str> {
    let (head, _) = answer.split_once("\r\n\r\n").unwrap();
    let mut names: Vec<&str> = head
        .lines()
        .skip(1)
        .map(|line| line.split_once(':').unwrap().0)
        .collect();
    names.sort_unstable();
    names
}

/// The program says which build it is to anyone, ready or not, and nothing else.
///
/// Scenario: the front serves on a test database of the program's tables that holds no organisation; `/readyz` is asked with no token, then again once the database is gone, and then `/healthz`.
///
/// Expected behavior:
/// - `/readyz` answers 200 and then 503, each time with the same body: the workspace's version, `unreleased` in the place of a commit, since this build was told of no merge, and no other field;
/// - the headers of both answers are the connection's, the body's length and its type, beside the time at which each was sent, and no other;
/// - the committed schema admits that body;
/// - `/healthz` answers 200 with no body;
/// - the front's standard error holds one line, of the connection that was not made to the database that was gone, and none of its build.
#[tokio::test]
async fn readyz_says_which_build_the_program_is_ready_or_not() {
    let test = fresh().await;
    migrated(&test);
    let (running, listen) = started(&mut front_of(&test));

    let ready = answer_text(listen, "GET", "/readyz", &[], "");
    test.remove().await.unwrap();
    let away = answer_text(listen, "GET", "/readyz", &[], "");
    let health = answer_text(listen, "GET", "/healthz", &[], "");
    let (exit, answer, told) = stopped_with_errors(running, "TERM");

    let body = json!({ "version": env!("CARGO_PKG_VERSION"), "build": "unreleased" });
    assert_eq!(parsed(&ready), (200, body.clone()));
    assert_eq!(parsed(&away), (503, body.clone()));
    assert_eq!(
        [headers(&ready), headers(&away)],
        [["connection", "content-length", "content-type"]; 2]
    );
    assert!(admitted(SCHEMA, &body), "{body}");
    assert!(health.starts_with("HTTP/1.1 200 "), "{health}");
    assert!(health.ends_with("\r\n\r\n"), "{health}");
    assert_eq!(exit, Some(0), "{answer}");
    let told: Vec<Value> = told.iter().map(|line| logged(line)).collect();
    assert_eq!(told, [no_database()]);
}

/// The contract takes a whole commit or `unreleased` as the build, and nothing between them, so that no reader takes an empty build for one.
///
/// Scenario: the committed schema is asked of a body of a made-up merge, and of the same body with its build empty, cut short, in capitals, and with another word in its place, and then with its version empty.
///
/// Expected behavior:
/// - it admits the first, and none of the others.
#[test]
fn the_contract_takes_a_whole_commit_or_unreleased_alone() {
    let body = |version: &str, build: &str| json!({ "version": version, "build": build });

    assert!(admitted(SCHEMA, &body(VERSION, COMMIT)));
    for build in ["", "4f0c1d2", &COMMIT.to_uppercase(), "unknown"] {
        assert!(!admitted(SCHEMA, &body(VERSION, build)), "{build:?}");
    }
    assert!(!admitted(SCHEMA, &body("", COMMIT)));
}

/// The build script takes a merge's version and commit whole, or neither, and stops the build at anything else with a sentence that names what is wrong.
///
/// Scenario: the script of a workspace at `0.1.0-alpha.1` is told both of a merge and then neither; then one of the two alone; then an empty, a short and a capitalised commit; and then a version that is empty, the workspace's own, of another workspace's, with an empty count, and with a count of a leading zero.
///
/// Expected behavior:
/// - both are taken as they came, and neither is taken as a build of no merge;
/// - each other is refused, by a sentence that opens with the variable that is wrong.
#[test]
fn the_build_script_takes_a_merges_version_and_commit_whole_or_neither() {
    let told = |version, commit| script::told("0.1.0-alpha.1", version, commit);
    let (named, of) = ("`FIRSTORDER_BUILD_VERSION`", "`FIRSTORDER_BUILD_COMMIT`");

    assert_eq!(
        told(Some(VERSION), Some(COMMIT)),
        Ok(Some((VERSION, COMMIT)))
    );
    assert_eq!(told(None, None), Ok(None));
    let capitals = COMMIT.to_uppercase();
    let faults = [
        (Some(VERSION), None, named),
        (None, Some(COMMIT), of),
        (Some(VERSION), Some(""), of),
        (Some(VERSION), Some("4f0c1d2"), of),
        (Some(VERSION), Some(capitals.as_str()), of),
        (Some(""), Some(COMMIT), named),
        (Some("0.1.0-alpha.1"), Some(COMMIT), named),
        (Some("0.1.0-alpha.2.17"), Some(COMMIT), named),
        (Some("0.1.0-alpha.1."), Some(COMMIT), named),
        (Some("0.1.0-alpha.1.017"), Some(COMMIT), named),
    ];
    for (version, commit, wrong) in faults {
        let fault = told(version, commit).expect_err("the build is stopped");
        assert!(fault.starts_with(wrong), "{version:?} {commit:?}: {fault}");
    }
}

/// The program takes the two values under the names that its build script hands them on by. A name misspelt there compiles all the same, and each merge's program would then say that it is unreleased.
///
/// Scenario: the text of the program's module is read for each value of its build that it takes where there is one.
///
/// Expected behavior:
/// - it takes two: the version and then the commit, each by its variable's name.
#[test]
fn the_program_takes_both_values_by_the_scripts_own_names() {
    let taken: Vec<&str> = TAKING
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("option_env!"))
        .collect();

    assert_eq!(
        taken,
        VARIABLES.map(|name| format!("option_env!({name:?}),"))
    );
}

/// Returns the lines of `text` under the line `opens`, which stand further in than it does, up to the first that does not.
fn under<'a>(text: &'a str, opens: &str) -> Vec<&'a str> {
    let depth = |line: &str| line.len() - line.trim_start().len();
    let mut lines = text.lines().skip_while(|line| *line != opens);
    let least = depth(lines.next().expect("the workflow holds the line"));
    lines
        .take_while(|line| line.is_empty() || depth(line) > least)
        .collect()
}

/// Returns what `lines` give the key `key`, each time that they give it a value in its own line.
fn given<'a>(lines: &[&'a str], key: &str) -> Vec<&'a str> {
    let opens = format!("{key}: ");
    lines
        .iter()
        .filter_map(|line| line.trim_start().strip_prefix(opens.as_str()))
        .collect()
}

/// Runs the step of [`BUILD`] that builds the program, as its shell runs it, in a run whose inputs are `version` and `commit`, with a stand-in for cargo, and returns each variable of a build that cargo was handed.
fn handed(version: &str, commit: &str) -> BTreeMap<String, String> {
    let step = under(BUILD, "      - name: Build the program");
    let script = step.iter().skip_while(|line| line.trim() != "run: |");
    let script: Vec<&str> = script.skip(1).copied().collect();
    let value = |variable| match given(&step, variable).as_slice() {
        ["${{ inputs.version }}"] => version,
        ["${{ inputs.commit }}"] => commit,
        other => panic!("the step hands on another value: {other:?}"),
    };
    let output = Command::new("bash")
        .args(["--noprofile", "--norc", "-euo", "pipefail", "-c"])
        .arg(format!("cargo() {{ env; }}\n{}", script.join("\n")))
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .envs([("RUNNER_OS", "Linux"), ("TARGET", "a-target")])
        .envs(["MERGE_VERSION", "MERGE_COMMIT"].map(|name| (name, value(name))))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .filter_map(|line| line.split_once('='))
        .filter(|(name, _)| name.starts_with("FIRSTORDER_"))
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect()
}

/// The program of a merge's image is told the version that the image is pushed under and the commit of the run that pushes it, and a dry run's is told neither.
///
/// Scenario: the job of `image.yml` that calls the build is read for when it runs and for what it hands on, the job that pushes the image for the version that it pushes under, and every other step that is given a version for that version; both workflows are read for a checkout of another commit than the run's.
///
/// Expected behavior:
/// - the image is pushed under what the job `version` answers, and no step of the workflow is given another version;
/// - the build waits for that job, and on a push runs only where it answered, while a dry run builds whatever became of it;
/// - the build is handed the same answer and the run's own commit, each on a push alone and else nothing;
/// - no checkout of either workflow chooses a commit, so that what is built is the run's own.
#[test]
fn a_merges_program_is_told_the_version_that_its_image_is_pushed_under() {
    let build = under(IMAGE, "  build:");
    let everything: Vec<&str> = IMAGE.lines().collect();
    let pushed = "${{ needs.version.outputs.version }}";

    let publish = under(IMAGE, "  publish:");
    assert_eq!(given(&publish, "VERSION"), [pushed]);
    for version in given(&everything, "VERSION") {
        assert_eq!(version, pushed);
    }
    assert_eq!(given(&build, "needs"), ["version"]);
    assert_eq!(
        given(&build, "if"),
        [
            "${{ !cancelled() && (github.event_name != 'push' || needs.version.result == 'success') }}"
        ]
    );
    assert_eq!(
        given(&build, "version"),
        ["${{ github.event_name == 'push' && needs.version.outputs.version || '' }}"]
    );
    assert_eq!(
        given(&build, "commit"),
        ["${{ github.event_name == 'push' && github.sha || '' }}"]
    );
    for workflow in [IMAGE, BUILD] {
        let lines: Vec<&str> = workflow.lines().collect();
        assert_eq!(given(&lines, "ref"), Vec::<&str>::new());
    }
}

/// The step that builds the program hands the build script what the workflow was given: both of a merge, neither where it was given neither, and a half as it is, which the script then refuses.
///
/// Scenario: the step of `build.yml` that builds the program is run by its own shell, with a stand-in for cargo that says what it was handed, for a made-up merge, for a build of no merge, and for each half of that merge.
///
/// Expected behavior:
/// - of a merge, cargo is handed its version and its commit, each under the variable that the build script reads, and the script takes them;
/// - of no merge, it is handed neither variable;
/// - of a half, it is handed both, one of them empty, and the script refuses them.
#[test]
fn the_step_that_builds_hands_the_script_a_merge_whole_or_not_at_all() {
    let both = |version: &str, commit: &str| {
        let values = [version, commit].map(str::to_owned);
        VARIABLES
            .map(str::to_owned)
            .into_iter()
            .zip(values)
            .collect()
    };
    let told = |handed: &BTreeMap<String, String>| {
        let [version, commit] = VARIABLES.map(|name| handed.get(name).map(String::as_str));
        script::told("0.1.0-alpha.1", version, commit)
            .map(|told| told.is_some())
            .map_err(|_| ())
    };

    let cases = [
        ((VERSION, COMMIT), both(VERSION, COMMIT), Ok(true)),
        (("", ""), BTreeMap::new(), Ok(false)),
        (("", COMMIT), both("", COMMIT), Err(())),
        ((VERSION, ""), both(VERSION, ""), Err(())),
    ];
    for ((version, commit), expected, taken) in cases {
        let handed = handed(version, commit);

        assert_eq!(handed, expected, "{version:?} {commit:?}");
        assert_eq!(told(&handed), taken, "{version:?} {commit:?}");
    }
}
