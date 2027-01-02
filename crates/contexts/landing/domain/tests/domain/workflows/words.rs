// SPDX-License-Identifier: Apache-2.0
//! The sentences of each warning, whole: what is so, what it lets a branch or an outsider do, and the change that mends it; and the sentence of each thing that was not judged.

use std::collections::BTreeSet;

use firstorder_landing_domain::EnvironmentName;
use firstorder_landing_domain::workflows::{
    CodeStart, OutsiderStart, Secret, Unjudged, Warning, Words, Writes,
};

use super::{at, job_name, rights, secrets, unjudged};

/// Returns the sentences of `warning`, at the job `job` where one is named.
fn words(job: Option<&str>, warning: Warning) -> Words {
    at(job, warning).words()
}

/// Returns the three sentences `found`, `lets` and `mend`.
fn three(found: &str, lets: &'static str, mend: &'static str) -> Words {
    Words {
        found: found.to_owned(),
        lets,
        mend,
    }
}

/// The mend of a secret that a job hands on.
const KEEP_WHERE_CALLED: &str = "Keep the secret in an environment whose rules let in your default branch alone, and in no other place, and name that environment in the job of the called workflow that uses it, since a job that calls a workflow can name none; hand on by name only the secrets that the called workflow needs; or start this workflow on your default branch alone.";

/// The mend of a secret in an environment whose rules were not read.
const KEEP: &str = "Keep the secret in an environment whose rules let in your default branch alone, and in no other place, and name that environment in the job that uses it; or start the workflow on your default branch alone.";

/// What is warned of for people who may not write to the repository is said in three sentences, and each start by the word that the workflow's file has for it.
///
/// Scenario: the warning of all nine starts that are open to them, that of a pull request's code at a job, and that of the cache, at the workflow and at a job, both of a workflow that a comment starts.
///
/// Expected behavior:
/// - each says its three sentences, whole;
/// - the nine starts are named in their order, parted by commas, the last by `and`.
#[test]
fn what_outsiders_may_do_is_said_in_three_sentences() {
    let all = BTreeSet::from([
        OutsiderStart::Pull,
        OutsiderStart::RunOfAnother,
        OutsiderStart::Comment,
        OutsiderStart::Issue,
        OutsiderStart::Discussion,
        OutsiderStart::DiscussionComment,
        OutsiderStart::Fork,
        OutsiderStart::Star,
        OutsiderStart::WikiPage,
    ]);
    let comment = || BTreeSet::from([OutsiderStart::Comment]);
    let cache = |found: &str| {
        three(
            found,
            "What such a run puts in the cache can be taken out by later runs on any branch, those with more rights among them.",
            "Write `cache-mode: read` here, or take `cache-mode` out of the workflow and of the job both, and fill the cache from a workflow that starts on a push to your default branch.",
        )
    };

    assert_eq!(
        words(None, Warning::OutsidersStart(all)),
        three(
            "The workflow `.github/workflows/build.yml` starts on a pull request, with the rights of the default branch (`pull_request_target`), the run of another workflow (`workflow_run`), a comment on an issue or a pull request (`issue_comment`), an issue (`issues`), a discussion (`discussion`), a comment on a discussion (`discussion_comment`), a fork of the repository (`fork`), a star given to the repository (`watch`) and a page of the wiki that is made or changed (`gollum`), and people who may not write to the repository can start it.",
            "Its run can be given the repository's secrets and a token that may write, whoever starts it.",
            "Start it on `pull_request` where that will do, since by the forge's default a fork's pull request then gets no secret and a token that only reads; otherwise give it no secret, and `permissions` that only read.",
        )
    );
    assert_eq!(
        words(Some("test"), Warning::OutsidersCode(comment())),
        three(
            "The job `test` of the workflow `.github/workflows/build.yml` checks out the code of a pull request, and people who may not write to the repository can start it.",
            "Where a later step runs that code, whoever wrote it can use the job's secrets and its token.",
            "Take the pull request out of the checkout, so that the job has your default branch's code, or do this work in a workflow that starts on `pull_request`.",
        )
    );
    assert_eq!(
        words(None, Warning::CacheFilled(comment())),
        cache(
            "The workflow `.github/workflows/build.yml` asks for the right to fill the repository's cache, and people who may not write to the repository can start it."
        )
    );
    assert_eq!(
        words(Some("test"), Warning::CacheFilled(comment())),
        cache(
            "The job `test` of the workflow `.github/workflows/build.yml` asks for the right to fill the repository's cache, and people who may not write to the repository can start it."
        )
    );
}

/// That people who may not write to the repository can start a workflow is said as a fact only where one of its starts is open to them as it is, and else with what it hangs on, in each warning that says it.
///
/// Scenario: the warnings of a workflow, of the pull request's code that its job takes and of the cache that it asks to fill, where the run of another workflow starts it; where a page of the wiki does; where both do; and where a comment does beside both.
///
/// Expected behavior:
/// - for the run of another, each of the three says that they can start it where they can start the workflow that it follows, and that what starts that one was not judged;
/// - for a page of the wiki, each says that they can where the wiki is open to them;
/// - for both, each says the one and then the other;
/// - with the comment, each says it as a fact.
#[test]
fn who_can_start_a_workflow_is_said_with_what_it_hangs_on() {
    use OutsiderStart::{Comment, RunOfAnother, WikiPage};
    for (starts, said) in [
        (
            vec![RunOfAnother],
            "and people who may not write to the repository can start it where they can start the workflow that it follows, and what starts that one was not judged.",
        ),
        (
            vec![WikiPage],
            "and people who may not write to the repository can start it where its wiki is open to them.",
        ),
        (
            vec![RunOfAnother, WikiPage],
            "and people who may not write to the repository can start it where its wiki is open to them, or where they can start the workflow that it follows, and what starts that one was not judged.",
        ),
        (
            vec![Comment, RunOfAnother, WikiPage],
            "and people who may not write to the repository can start it.",
        ),
    ] {
        let starts: BTreeSet<OutsiderStart> = starts.into_iter().collect();
        for warning in [
            Warning::OutsidersStart(starts.clone()),
            Warning::OutsidersCode(starts.clone()),
            Warning::CacheFilled(starts.clone()),
        ] {
            let found = words(None, warning.clone()).found;
            assert!(found.ends_with(said), "{warning:?}: {found}");
        }
    }
}

/// What is warned of a token that an agent's branch may use is said in three sentences, each right by its name.
///
/// Scenario: the warning of a token that may write one thing, at a job; two and everything, at the workflow; and one that is not said.
///
/// Expected behavior:
/// - each says its three sentences, whole.
#[test]
fn what_a_token_may_do_is_said_in_three_sentences() {
    let writes = |found: &str| {
        three(
            found,
            "An agent's branch starts the workflow, so code of that branch that the workflow runs can use what the token may do.",
            "Leave only rights to read in `permissions` here, such as `contents: read`, and do what has to write in a workflow that starts on your default branch alone.",
        )
    };
    let these = |names: &[&str]| Warning::TokenWrites(Writes::These(rights(names)));

    assert_eq!(
        words(Some("test"), these(&["packages"])),
        writes(
            "The job `test` of the workflow `.github/workflows/build.yml` gives its token the right to write `packages`."
        )
    );
    assert_eq!(
        words(None, these(&["id-token", "contents"])),
        writes(
            "The workflow `.github/workflows/build.yml` gives its token the right to write `contents` and `id-token`."
        )
    );
    assert_eq!(
        words(None, Warning::TokenWrites(Writes::Everything)),
        writes("The workflow `.github/workflows/build.yml` gives its token every right to write.")
    );
    assert_eq!(
        words(None, Warning::TokenNotSaid),
        three(
            "The workflow `.github/workflows/build.yml` does not say what the token of each of its jobs may do.",
            "An agent's branch starts it, and the token may do what your repository's settings give by default, which were not read and may let it write.",
            "Write `permissions` at the top of the workflow, with `contents: read` under it, and give a job more only where it needs more.",
        )
    );
}

/// What is warned of a secret is said with the change that mends it, each secret by its name where it has one; the words of one that a branch reaches say as well when there is nothing to change, and the words of one in an environment, or of one that is handed on, claim no fault.
///
/// Scenario: the warning of a secret with no environment; of one by a name, one by a name that is not known and every secret, together; of one by a name that is handed on, and of every secret that is; of a secret in the environment `production`; and of one in an environment that is not known.
///
/// Expected behavior:
/// - each says its sentences, whole;
/// - the first two alone say that what the job's steps run was not judged.
#[test]
fn what_a_job_reads_is_said_with_what_mends_it() {
    let reached = |found: &str| {
        three(
            found,
            "An agent's branch starts the workflow, so code of that branch that the workflow runs can read what the job reads.",
            "Keep the secret in an environment whose rules let in your default branch alone, and in no other place, and name that environment in the job that uses it; or start the workflow on your default branch alone. What the job's steps run was not judged: where none of them runs the branch's own code, there is nothing to change.",
        )
    };
    let unread = |found: &str| {
        three(
            found,
            "An agent's branch starts the workflow, and those rules say whether the job then runs.",
            KEEP,
        )
    };
    let key = || secrets(&["DEPLOY_KEY"]);
    let mut all = key();
    all.extend([Secret::Every, Secret::WorkedOut]);
    let handed = |found: &str| {
        three(
            found,
            "An agent's branch starts the workflow, and whether an environment keeps what is handed on out of that branch's reach is said by the called workflow alone, which was not judged.",
            KEEP_WHERE_CALLED,
        )
    };
    let inside = |environment: Option<EnvironmentName>| Warning::EnvironmentNotRead {
        environment,
        secrets: key(),
    };

    assert_eq!(
        words(Some("deploy"), Warning::SecretReached(key())),
        reached(
            "The job `deploy` of the workflow `.github/workflows/build.yml` reads the secret `DEPLOY_KEY`, and names no environment."
        )
    );
    assert_eq!(
        words(Some("deploy"), Warning::SecretReached(all)),
        reached(
            "The job `deploy` of the workflow `.github/workflows/build.yml` reads the secret `DEPLOY_KEY`, a secret whose name is known only as the job runs and every secret, and names no environment."
        )
    );
    assert_eq!(
        words(Some("release"), Warning::SecretHandedOn(key())),
        handed(
            "The job `release` of the workflow `.github/workflows/build.yml` calls another workflow and hands it the secret `DEPLOY_KEY`."
        )
    );
    assert_eq!(
        words(
            Some("release"),
            Warning::SecretHandedOn(BTreeSet::from([Secret::HandedOn]))
        ),
        handed(
            "The job `release` of the workflow `.github/workflows/build.yml` calls another workflow and hands it every secret by `secrets: inherit`."
        )
    );
    assert_eq!(
        words(Some("deploy"), inside(EnvironmentName::read("production"))),
        unread(
            "The job `deploy` of the workflow `.github/workflows/build.yml` reads the secret `DEPLOY_KEY` in the environment `production`, whose rules were not read."
        )
    );
    assert_eq!(
        words(Some("deploy"), inside(None)),
        unread(
            "The job `deploy` of the workflow `.github/workflows/build.yml` reads the secret `DEPLOY_KEY` in an environment that is known only as the job starts, whose rules were not read."
        )
    );
}

/// What was not judged is said in one sentence, with the workflow, and the job where it is of one.
///
/// Scenario: a file that did not read, branches that could not be judged, a deployment alone and every start whose code the file does not name, files that narrow every start, a job that checks out what is worked out as it runs, in a workflow that a comment starts and in one that the run of another does, and a job that calls another workflow.
///
/// Expected behavior:
/// - each says its sentence, whole.
#[test]
fn what_was_not_judged_is_said_in_one_sentence() {
    for (what, said) in [
        (
            Unjudged::Whole,
            "The workflow `.github/workflows/build.yml` could not be read, so nothing is known of what it gives to a branch.",
        ),
        (
            Unjudged::Branches,
            "Whether a push to an agent's branch starts the workflow `.github/workflows/build.yml` is not known, since the branches that it names could not be made out; if one does, it may be given a secret, or a token that may write.",
        ),
        (
            Unjudged::Code(BTreeSet::from([CodeStart::Deployment])),
            "The workflow `.github/workflows/build.yml` starts on a deployment, with the code that is deployed (`deployment` or `deployment_status`). Its file does not say whose code that is, so whether it is an agent's was not judged; where it is, the run may be given a secret, or a token that may write.",
        ),
        (
            Unjudged::Code(BTreeSet::from([
                CodeStart::Deployment,
                CodeStart::Package,
                CodeStart::Release,
                CodeStart::ByHand,
                CodeStart::Queue,
            ])),
            "The workflow `.github/workflows/build.yml` starts on a deployment, with the code that is deployed (`deployment` or `deployment_status`), a published package, with the code that it was published from (`registry_package`), a release, with the code that is released (`release`), a run by hand, with the code of the branch that is picked (`workflow_dispatch`) and a merge queue, with the code of the pull requests in it (`merge_group`). Its file does not say whose code that is, so whether it is an agent's was not judged; where it is, the run may be given a secret, or a token that may write.",
        ),
        (
            Unjudged::Files,
            "The workflow `.github/workflows/build.yml` starts by the files that are changed, and those that it names were not made out; each warning here that says that an agent's branch starts it holds of a branch that changes a file that starts it.",
        ),
        (
            Unjudged::Checkout(job_name("test"), BTreeSet::from([OutsiderStart::Comment])),
            "What the job `test` of the workflow `.github/workflows/build.yml` checks out is known only as the job runs, so whether it is the code of a pull request was not judged, and people who may not write to the repository can start it.",
        ),
        (
            Unjudged::Checkout(
                job_name("test"),
                BTreeSet::from([OutsiderStart::RunOfAnother]),
            ),
            "What the job `test` of the workflow `.github/workflows/build.yml` checks out is known only as the job runs, so whether it is the code of a pull request was not judged, and people who may not write to the repository can start it where they can start the workflow that it follows, and what starts that one was not judged.",
        ),
        (
            Unjudged::Called(job_name("release")),
            "The job `release` of the workflow `.github/workflows/build.yml` calls another workflow, and what that one does with what it is given was not judged.",
        ),
    ] {
        assert_eq!(unjudged(what).words(), said);
    }
}
