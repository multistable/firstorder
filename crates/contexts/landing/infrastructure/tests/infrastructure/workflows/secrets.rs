// SPDX-License-Identifier: Apache-2.0
//! The secrets that a job is given, found wherever its file may name one.

use std::collections::BTreeSet;

use landing_domain::workflows::{Secret, SecretName};

use super::{job, read_text};

/// Returns the secrets `names`, each by its name.
pub(super) fn named(names: &[&str]) -> BTreeSet<Secret> {
    names
        .iter()
        .map(|name| Secret::Named(SecretName::read(name).unwrap()))
        .collect()
}

/// Returns the secrets of a job whose one step's script is `script`.
fn of_script(script: &str) -> BTreeSet<Secret> {
    let script = script.replace('\'', "''");
    job(&format!("    steps: [{{run: '{script}'}}]\n"))
        .unwrap()
        .secrets
}

/// A secret is found in each place where a job's text may hold one.
///
/// Scenario: a job that reads `KEY` in its own variables, in a step's variables, input and script, in a script of several lines, in a container's password, in what it gives a workflow that it calls, in an output, and under a key that the program does not know.
///
/// Expected behavior:
/// - each job is given `KEY`, and no other.
#[test]
fn a_secret_is_found_in_each_place_that_may_hold_one() {
    for lines in [
        "    env: {A: '${{ secrets.KEY }}'}\n",
        "    steps: [{env: {A: '${{ secrets.KEY }}'}}]\n",
        "    steps: [{uses: some/action@v1, with: {a: '${{ secrets.KEY }}'}}]\n",
        "    steps: [{run: 'deploy ${{ secrets.KEY }}'}]\n",
        "    steps:\n      - run: |\n          make\n          deploy ${{ secrets.KEY }}\n",
        "    container: {image: any, credentials: {password: '${{ secrets.KEY }}'}}\n",
        "    uses: ./.github/workflows/release.yml\n    secrets: {key: '${{ secrets.KEY }}'}\n",
        "    outputs: {a: '${{ secrets.KEY }}'}\n",
        "    moonrise: [{tide: '${{ secrets.KEY }}'}]\n",
    ] {
        assert_eq!(job(lines).unwrap().secrets, named(&["KEY"]), "{lines}");
    }
}

/// A secret is found however an expression names it.
///
/// Scenario: a script that names a secret by a point and by an index, in small letters, with no space, inside a call, beside another, in a second expression, after a text that holds the end of an expression, and in an expression that is never closed.
///
/// Expected behavior:
/// - each secret is found by its name, in capitals.
#[test]
fn a_secret_is_found_however_it_is_named() {
    for (script, names) in [
        ("${{secrets.KEY}}", &["KEY"][..]),
        ("${{ secrets['KEY'] }}", &["KEY"]),
        ("${{ Secrets . key }}", &["KEY"]),
        ("${{ format('{0}', secrets.KEY) }}", &["KEY"]),
        (
            "${{ secrets.KEY || secrets.OTHER_KEY }}",
            &["KEY", "OTHER_KEY"],
        ),
        ("${{ github.sha }} ${{ secrets.KEY }}", &["KEY"]),
        ("${{ 'it''s }}' && secrets.KEY }}", &["KEY"]),
        ("${{ secrets.KEY", &["KEY"]),
        ("${{ github[secrets.KEY] }}", &["KEY"]),
    ] {
        assert_eq!(of_script(script), named(names), "{script}");
    }
}

/// Secrets that are read by no one name are said as what they are.
///
/// Scenario: a script that reads every secret at once, and scripts that work a secret's name out; and a job that hands every secret on.
///
/// Expected behavior:
/// - the first is every secret, the next one whose name is worked out, and the last every secret handed on.
#[test]
fn secrets_that_are_not_named_are_said_as_what_they_are() {
    for script in ["${{ toJSON(secrets) }}", "${{ secrets.* }}"] {
        assert_eq!(of_script(script), [Secret::Every].into(), "{script}");
    }
    for script in [
        "${{ secrets[matrix.key] }}",
        "${{ secrets[format('{0}_KEY', matrix.stage)] }}",
        "${{ secrets['A KEY'] }}",
    ] {
        assert_eq!(of_script(script), [Secret::WorkedOut].into(), "{script}");
    }
    let calling = job("    uses: ./.github/workflows/release.yml\n    secrets: inherit\n");
    assert_eq!(calling.unwrap().secrets, [Secret::HandedOn].into());
}

/// What is no secret of the repository is not told as one.
///
/// Scenario: a script that reads the run's own token in each of its names, and the output of a job and of a step that are named `secrets`; one that holds the word in quotes; and one that names a secret outside an expression.
///
/// Expected behavior:
/// - the job is given no secret.
#[test]
fn what_is_no_secret_is_not_told_as_one() {
    for script in [
        "${{ secrets.GITHUB_TOKEN }}",
        "${{ secrets.github_token }}",
        "${{ secrets['GITHUB_TOKEN'] }}",
        "${{ github.token }}",
        "${{ needs.secrets.outputs.KEY }}",
        "${{ steps['secrets'].outputs.KEY }}",
        "${{ 'secrets.KEY' }}",
        "echo secrets.KEY",
    ] {
        assert_eq!(of_script(script), BTreeSet::new(), "{script}");
    }
}

/// The secrets of a workflow's own variables are given to each job that runs, and to none that calls another workflow.
///
/// Scenario: a workflow whose variables read `SHARED_KEY`, with a job that reads `KEY`, one that reads none, and one that calls another workflow; and the same variables under an alias, in one job.
///
/// Expected behavior:
/// - the first has both, the second the shared one, and the third none;
/// - the job that takes the variables by the alias is given their secret.
#[test]
fn a_workflows_own_variables_give_their_secrets_to_each_job_that_runs() {
    let workflow = read_text(
        "\
on: push
env: {A: '${{ secrets.SHARED_KEY }}'}
jobs:
  deploy: {steps: [{run: '${{ secrets.KEY }}'}]}
  release: {uses: ./.github/workflows/release.yml}
  test: {runs-on: any}
",
    )
    .unwrap();
    let mut given: Vec<_> = workflow
        .jobs
        .into_iter()
        .map(|job| (job.name.as_str().to_owned(), job.secrets))
        .collect();
    given.sort();
    assert_eq!(
        given,
        [
            ("deploy".to_owned(), named(&["KEY", "SHARED_KEY"])),
            ("release".to_owned(), BTreeSet::new()),
            ("test".to_owned(), named(&["SHARED_KEY"])),
        ]
    );

    let aliased = "    env: &a {A: '${{ secrets.KEY }}'}\n    steps: [{env: *a}]\n";
    assert_eq!(job(aliased).unwrap().secrets, named(&["KEY"]));
}
