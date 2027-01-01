// SPDX-License-Identifier: Apache-2.0
//! The code that a job's steps check out, and the forms of a step that are read.

use firstorder_landing_infrastructure::workflows::Unreadable;
use landing_domain::workflows::Checkout;

use super::job;

/// Returns what a job checks out whose steps are `steps`, each a map between braces, parted by commas.
fn checkout(steps: &str) -> Result<Checkout, Unreadable> {
    job(&format!("    steps: [{steps}]\n")).map(|job| job.checkout)
}

/// Returns the step that gives `input` to the forge's own checkout.
fn given(input: &str) -> String {
    format!("{{uses: actions/checkout@v6, with: {{{input}}}}}")
}

/// A checkout of a pull request's code is seen, however the file names that code.
///
/// Scenario: a job that checks out by an input: the pull request's commit, its merge, its branch and its repository, each as the forge's documentation names them, one by an index, one in other capitals and one as one of two; the same of the run before; and each checkout again among steps that run at once, by the action's name in other capitals. Then the pull request's branch, given to that action by each other text that the forge's runner takes for its name: with a `/` at its head, at its end and twice, with a `\`, and with a folder after it.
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
        let alone = given(input);
        let at_once = format!("{{parallel: [{{uses: Actions/Checkout@v6, with: {{{input}}}}}]}}");
        assert_eq!(checkout(&alone), Ok(Checkout::Pull), "{alone}");
        assert_eq!(checkout(&at_once), Ok(Checkout::Pull), "{at_once}");
    }
    for name in [
        "actions/checkout/",
        "actions//checkout",
        "/actions/checkout",
        "actions\\checkout",
        "actions/checkout/.",
    ] {
        let step = format!("{{uses: {name}@v6, with: {{ref: '${{{{ github.head_ref }}}}'}}}}");
        assert_eq!(checkout(&step), Ok(Checkout::Pull), "{step}");
    }
}

/// A checkout of the repository's own code, or of none, is not taken for a pull request's.
///
/// Scenario: a job with no step; one that checks out with no input, with one that names no code, by a tag, and by each of what the forge's documentation gives as the repository's own: the commit, the branch and its name that the workflow runs, the branch and the commit that the pull request goes to, the default branch, the repository and its owner; one that gives the pull request's branch as an input that names no code; and one whose step gives it to another action: one of another name, one whose name opens as the checkout's does, one of another owner, one in a folder of the repository, and a name of two versions, which the forge runs as none.
///
/// Expected behavior:
/// - no job takes a pull request's code, nor code that is worked out.
#[test]
fn a_checkout_of_the_repositorys_own_code_is_not_a_pull_requests() {
    assert_eq!(checkout(""), Ok(Checkout::NotPull));
    assert_eq!(
        job("    runs-on: any\n").unwrap().checkout,
        Checkout::NotPull
    );
    for step in [
        "{uses: actions/checkout@v6}".to_owned(),
        given("fetch-depth: 0"),
        given("ref: v1"),
        given("ref: 7"),
        given("ref: '${{ github.sha }}'"),
        given("ref: '${{ github.ref }}'"),
        given("ref: '${{ github.ref_name }}'"),
        given("ref: '${{ github.base_ref }}'"),
        given("ref: '${{ github.event.pull_request.base.sha }}'"),
        given("ref: '${{ github.event.repository.default_branch }}'"),
        given("repository: '${{ github.repository }}'"),
        given("repository: '${{ github.repository_owner }}/tools'"),
        given("path: '${{ github.head_ref }}'"),
        "{uses: some/action@v1, with: {ref: '${{ github.head_ref }}'}}".to_owned(),
        "{uses: actions/checkout-all@v1, with: {ref: '${{ github.head_ref }}'}}".to_owned(),
        "{uses: some/checkout@v1, with: {ref: '${{ github.head_ref }}'}}".to_owned(),
        "{uses: ./actions/checkout, with: {ref: '${{ github.head_ref }}'}}".to_owned(),
        "{uses: actions/checkout@v6@v5, with: {ref: '${{ github.head_ref }}'}}".to_owned(),
    ] {
        assert_eq!(checkout(&step), Ok(Checkout::NotPull), "{step}");
    }
}

/// A checkout of what is worked out as the job runs is said as that, and never as the repository's own.
///
/// Scenario: a job that checks out by what another step gives, what another job gives, an input of the workflow, a variable, the number of the pull request, a part of the pull request that is worked out, and an input whose name is; and one such checkout in a job that takes the pull request's code as well, in each order.
///
/// Expected behavior:
/// - each job checks out what is worked out;
/// - the last takes the pull request's code, whatever the order.
#[test]
fn a_checkout_that_is_worked_out_is_said_as_that() {
    for input in [
        "ref: '${{ steps.pick.outputs.sha }}'",
        "ref: '${{ needs.pick.outputs.sha }}'",
        "ref: '${{ inputs.ref }}'",
        "ref: '${{ env.COMMIT }}'",
        "ref: '${{ github.sha || inputs.ref }}'",
        "ref: 'pull/${{ github.event.number }}/head'",
        "ref: '${{ github.event.pull_request[inputs.side].sha }}'",
        "repository: '${{ matrix.repository }}'",
        "'${{ inputs.name }}': main",
    ] {
        let step = given(input);
        assert_eq!(checkout(&step), Ok(Checkout::WorkedOut), "{step}");
    }
    let picked = given("ref: '${{ steps.pick.outputs.sha }}'");
    let pull = given("ref: '${{ github.head_ref }}'");
    for steps in [format!("{picked}, {pull}"), format!("{pull}, {picked}")] {
        assert_eq!(checkout(&steps), Ok(Checkout::Pull), "{steps}");
    }
}

/// Each key that a step may have is known, and a step of any other form leaves the workflow unread.
///
/// Scenario: a step with each of the keys that the forge's documentation and the form that it publishes of a workflow's file name, one by one; then steps that are no list, a step that is a word, one with a key of an invented name, alone and among steps that run at once, one whose action is a number, one whose inputs are a word, and a checkout whose commit is a list.
///
/// Expected behavior:
/// - each of the first is read;
/// - each of the others is refused by its place.
#[test]
fn each_key_of_a_step_is_known_and_any_other_leaves_the_workflow_unread() {
    for said in [
        "name: Build",
        "id: build",
        "if: always()",
        "run: make",
        "working-directory: here",
        "shell: bash",
        "uses: some/action@v1",
        "with: {a: b}",
        "env: {A: b}",
        "continue-on-error: true",
        "timeout-minutes: 5",
        "background: true",
        "wait: [build]",
        "wait-all:",
        "cancel: build",
        "parallel: [{run: make}]",
    ] {
        assert_eq!(
            checkout(&format!("{{{said}}}")),
            Ok(Checkout::NotPull),
            "{said}"
        );
    }
    let misshapen = Err(Unreadable::Misshapen("jobs.<job>.steps"));
    for steps in [
        "make",
        "{moonrise: 1}",
        "{Uses: actions/checkout@v6}",
        "{parallel: [{moonrise: 1}]}",
        "{parallel: {run: make}}",
        "{uses: 7}",
        "{uses: some/action@v1, with: all}",
        "{uses: actions/checkout@v6, with: {ref: [main]}}",
    ] {
        assert_eq!(checkout(steps), misshapen, "{steps}");
    }
    assert_eq!(
        job("    steps: {run: make}\n").map(|job| job.checkout),
        misshapen
    );
}
