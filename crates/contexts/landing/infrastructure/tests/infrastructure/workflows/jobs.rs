// SPDX-License-Identifier: Apache-2.0
//! What a job, and the workflow for its jobs, says of its token, its cache, its environment and the code that it takes.

use firstorder_landing_infrastructure::workflows::Unreadable;
use landing_domain::EnvironmentName;
use landing_domain::workflows::{CacheAccess, JobEnvironment, RightName, TokenRights};

use super::{job, read_text};

/// Returns the rights to write `names`, and no other.
fn stated(names: &[&str]) -> TokenRights {
    TokenRights::Stated {
        writes: names
            .iter()
            .map(|name| RightName::read(name).unwrap())
            .collect(),
    }
}

/// What a token may do is read in each form, of the workflow and of a job, and what is not said stays not said.
///
/// Scenario: a workflow, and then a job, that says nothing of its token; that gives it every right to read, every right to write, none, and some of each.
///
/// Expected behavior:
/// - not said is a case of its own;
/// - only the rights to write are kept, the right to an identity token among them.
#[test]
fn what_a_token_may_do_is_read_in_each_form() {
    for (said, token) in [
        ("", TokenRights::NotSaid),
        ("permissions: read-all", stated(&[])),
        ("permissions: write-all", TokenRights::WritesEverything),
        ("permissions: {}", stated(&[])),
        (
            "permissions: {contents: read, packages: write, issues: none, id-token: write}",
            stated(&["id-token", "packages"]),
        ),
    ] {
        let text = format!("on: push\n{said}\njobs: {{test: {{}}}}\n");
        assert_eq!(read_text(&text).unwrap().token, token, "{said}");
        let job = job(&format!("    runs-on: any\n    {said}\n")).unwrap();
        assert_eq!(job.token, token, "{said}");
    }
}

/// What the cache is asked for is read, of the workflow and of a job.
///
/// Scenario: a workflow, and then a job, that says nothing of the cache, and that says each of the forge's four words.
///
/// Expected behavior:
/// - not said is a case of its own, and each word that lets the cache be filled fills it.
#[test]
fn what_is_asked_of_the_cache_is_read() {
    for (said, cache) in [
        ("", CacheAccess::NotSaid),
        ("cache-mode: read", CacheAccess::NotFilled),
        ("cache-mode: none", CacheAccess::NotFilled),
        ("cache-mode: write", CacheAccess::Filled),
        ("cache-mode: write-only", CacheAccess::Filled),
    ] {
        let text = format!("on: push\n{said}\njobs: {{test: {{}}}}\n");
        assert_eq!(read_text(&text).unwrap().cache, cache, "{said}");
        let job = job(&format!("    runs-on: any\n    {said}\n")).unwrap();
        assert_eq!(job.cache, cache, "{said}");
    }
}

/// A job's environment is read as a name and as a map that holds one, and one that is worked out is said as that.
///
/// Scenario: a job that names no environment, that names `production` in each form, and that names one by an expression in each form.
///
/// Expected behavior:
/// - each is what the job says, and an expression is never taken for a name.
#[test]
fn a_jobs_environment_is_read_in_each_form() {
    let production = JobEnvironment::Named(EnvironmentName::read("production").unwrap());
    for (said, environment) in [
        ("runs-on: any", JobEnvironment::NotSaid),
        ("environment: production", production.clone()),
        (
            "environment: {name: production, url: 'https://example.com'}",
            production,
        ),
        (
            "environment: '${{ github.ref_name }}'",
            JobEnvironment::WorkedOut,
        ),
        (
            "environment: {name: 'on-${{ inputs.stage }}'}",
            JobEnvironment::WorkedOut,
        ),
    ] {
        let job = job(&format!("    {said}\n")).unwrap();
        assert_eq!(job.environment, environment, "{said}");
    }
}

/// A word that is not known, where it could change a warning, leaves the workflow unread.
///
/// Scenario: a job whose rights, access to a right, cache, environment and secrets are each in a form that the program does not know; and a workflow whose rights and cache are.
///
/// Expected behavior:
/// - each is refused by its place.
#[test]
fn a_word_that_is_not_known_leaves_the_workflow_unread() {
    for (said, place) in [
        ("permissions: all", "jobs.<job>.permissions"),
        ("permissions:", "jobs.<job>.permissions"),
        ("permissions: {contents: admin}", "jobs.<job>.permissions"),
        ("permissions: {contents: }", "jobs.<job>.permissions"),
        ("cache-mode: always", "jobs.<job>.cache-mode"),
        ("environment:", "jobs.<job>.environment"),
        ("environment: ''", "jobs.<job>.environment"),
        ("environment: {url: here}", "jobs.<job>.environment"),
        ("secrets: all", "jobs.<job>.secrets"),
    ] {
        assert_eq!(
            job(&format!("    {said}\n")),
            Err(Unreadable::Misshapen(place)),
            "{said}"
        );
    }
    for (said, place) in [
        ("permissions: [contents]", "permissions"),
        ("cache-mode: 1", "cache-mode"),
    ] {
        assert_eq!(
            read_text(&format!("on: push\n{said}\njobs: {{test: {{}}}}\n")),
            Err(Unreadable::Misshapen(place)),
            "{said}"
        );
    }
}

/// A key of a job that the program does not know is passed over.
///
/// Scenario: a job with a key that no job has.
///
/// Expected behavior:
/// - the job is read, and says nothing more.
#[test]
fn a_jobs_key_that_is_not_known_is_passed_over() {
    assert_eq!(job("    moonrise: {tide: 1}\n"), job("    runs-on: any\n"));
}

/// A job that calls another workflow is read as one.
///
/// Scenario: a job that names a workflow to call, and a job whose step names an action.
///
/// Expected behavior:
/// - the first calls another workflow, and the second does not.
#[test]
fn a_job_that_calls_another_workflow_is_read_as_one() {
    let calling = job("    uses: ./.github/workflows/release.yml\n").unwrap();
    let step = job("    steps: [{uses: some/action@v1}]\n").unwrap();

    assert_eq!((calling.calls, step.calls), (true, false));
}

/// A checkout of a pull request's code is seen, however the file names that code.
///
/// Scenario: a job that checks out by an input: the pull request's commit, its merge, its branch and its repository, each as the forge's documentation names them, one by an index and one in other capitals; the same of the run before; and a checkout among steps that run at once.
///
/// Expected behavior:
/// - each job takes the pull request's code.
#[test]
fn a_checkout_of_a_pull_requests_code_is_seen() {
    for input in [
        "ref: '${{ github.event.pull_request.head.sha }}'",
        "ref: '${{ github.event.pull_request.merge_commit_sha }}'",
        "ref: '${{ github.head_ref }}'",
        "ref: '${{ github.head_ref || github.ref }}'",
        "ref: 'refs/pull/${{ github.event.number }}/merge'",
        "repository: '${{ github.event.pull_request.head.repo.full_name }}'",
        "ref: '${{ github.event[''pull_request''].head.sha }}'",
        "Ref: '${{ GitHub.Event.Pull_Request.Head.Sha }}'",
        "ref: '${{ github.event.workflow_run.head_sha }}'",
        "ref: '${{ github.event.workflow_run.head_branch }}'",
        "ref: '${{ github.event.workflow_run.head_commit.id }}'",
        "repository: '${{ github.event.workflow_run.head_repository.full_name }}'",
        "ref: '${{ github.event.workflow_run.pull_requests[0].head.sha }}'",
    ] {
        for step in [
            format!("{{uses: actions/checkout@v6, with: {{{input}}}}}"),
            format!("{{parallel: [{{uses: Actions/Checkout@v6, with: {{{input}}}}}]}}"),
        ] {
            let job = job(&format!("    steps: [{step}]\n")).unwrap();
            assert!(job.takes_pull, "{step}");
        }
    }
}

/// A checkout of any other code is not taken for a pull request's.
///
/// Scenario: a job that checks out with no input, by the branch that the pull request goes to, by a tag, with the pull request's commit as an input that names no code; and one whose step gives that commit to another action.
///
/// Expected behavior:
/// - no job takes a pull request's code.
#[test]
fn a_checkout_of_other_code_is_not_a_pull_requests() {
    for step in [
        "{uses: actions/checkout@v6}",
        "{uses: actions/checkout@v6, with: {fetch-depth: 0}}",
        "{uses: actions/checkout@v6, with: {ref: '${{ github.event.pull_request.base.sha }}'}}",
        "{uses: actions/checkout@v6, with: {ref: v1}}",
        "{uses: actions/checkout@v6, with: {path: '${{ github.head_ref }}'}}",
        "{uses: some/action@v1, with: {ref: '${{ github.head_ref }}'}}",
    ] {
        let job = job(&format!("    steps: [{step}]\n")).unwrap();
        assert!(!job.takes_pull, "{step}");
    }
}
