// SPDX-License-Identifier: Apache-2.0
//! What of a repository's workflows is said as not judged, beside the warnings: the branches and the files that a workflow names, whose code a deployment, a published package, a release, a run by hand and a merge queue run, what a job checks out, and what a workflow does that a job calls.

use std::collections::BTreeSet;

use firstorder_landing_domain::workflows::{
    BranchFilter, BranchPattern, Checkout, CodeStart, FileFilter, Job, OutsiderStart, Start,
    Unjudged, Warning,
};

use super::{PULL, at, job, job_name, judged, push, secrets, to_main, unjudged, workflow};

/// Branches that a workflow names in a way that cannot be judged are said wherever something hangs on them, and are never taken for a filter that keeps the branch out.
///
/// Scenario: a workflow whose job reads a secret, started by a push to branches that did not read; the same with a timer starting it too, before the push and after it; the same with a pull request in the timer's place; the same with an outsider's comment there; and the same push starting a workflow with nothing to warn of.
///
/// Expected behavior:
/// - the first gives no warning, and says that whether a branch starts it was not judged;
/// - with the timer, whichever comes first, it is answered the same;
/// - with the pull request, whichever comes first, the secret is warned of and nothing is left unjudged;
/// - with the comment, whichever comes first, outsiders are warned of, and that whether a branch starts it was not judged is said all the same;
/// - where nothing hangs on it, nothing is said.
#[test]
fn branches_that_cannot_be_judged_are_said_where_a_warning_hangs_on_them() {
    let reading = [Job {
        secrets: secrets(&["DEPLOY_KEY"]),
        ..job("deploy")
    }];
    let unread = push(BranchFilter::Unread);
    let reached = at(
        Some("deploy"),
        Warning::SecretReached(secrets(&["DEPLOY_KEY"])),
    );

    for starts in [
        vec![unread.clone()],
        vec![Start::Other, unread.clone()],
        vec![unread.clone(), Start::Other],
    ] {
        assert_eq!(
            judged(workflow(&starts, &reading)),
            (Vec::new(), vec![unjudged(Unjudged::Branches)]),
            "{starts:?}"
        );
    }
    for starts in [[PULL, unread.clone()], [unread.clone(), PULL]] {
        assert_eq!(
            judged(workflow(&starts, &reading)),
            (vec![reached.clone()], Vec::new()),
            "{starts:?}"
        );
    }
    let comment = Start::Outsiders(OutsiderStart::Comment);
    let opened = Warning::OutsidersStart(BTreeSet::from([OutsiderStart::Comment]));
    for starts in [
        [comment.clone(), unread.clone()],
        [unread.clone(), comment.clone()],
    ] {
        assert_eq!(
            judged(workflow(&starts, &reading)),
            (
                vec![at(None, opened.clone())],
                vec![unjudged(Unjudged::Branches)]
            ),
            "{starts:?}"
        );
    }
    assert_eq!(
        judged(workflow(&[unread], &[job("test")])),
        (Vec::new(), Vec::new())
    );
}

/// Whose code a start runs that the workflow's file does not name is said as not judged wherever something hangs on it, and such a start is never taken for one that no branch makes.
///
/// Scenario: a workflow whose job reads a secret, started by each of a deployment, a published package, a release, a run by hand and a merge queue: by it alone; by it twice; by it beside a timer, either way round; by it beside a pull request, either way round; and by it beside a push to branches that did not read and a pull request that is narrowed by files; a workflow with nothing to warn of, started by it; and the first workflow, started by a release and by a run by hand, either way round.
///
/// Expected behavior:
/// - each of the first four gives no warning, and says once that whose code the start runs was not judged;
/// - with the pull request, the secret is warned of and nothing is left unjudged;
/// - with the push and the narrowed pull request, the secret is warned of, and the branches, the start and the files are said as not judged, in this order;
/// - where nothing hangs on it, nothing is said;
/// - two such starts are said as one thing that was not judged, and not as two.
#[test]
fn whose_code_a_start_runs_is_said_as_not_judged_where_a_warning_hangs_on_it() {
    let reading = [Job {
        secrets: secrets(&["DEPLOY_KEY"]),
        ..job("deploy")
    }];
    let reached = at(
        Some("deploy"),
        Warning::SecretReached(secrets(&["DEPLOY_KEY"])),
    );
    let of = |codes: &[CodeStart]| unjudged(Unjudged::Code(codes.iter().copied().collect()));

    for code in [
        CodeStart::Deployment,
        CodeStart::Package,
        CodeStart::Release,
        CodeStart::ByHand,
        CodeStart::Queue,
    ] {
        let start = Start::OfCode(code);
        for starts in [
            vec![start.clone()],
            vec![start.clone(), start.clone()],
            vec![start.clone(), Start::Other],
            vec![Start::Other, start.clone()],
        ] {
            assert_eq!(
                judged(workflow(&starts, &reading)),
                (Vec::new(), vec![of(&[code])]),
                "{starts:?}"
            );
        }
        for starts in [[PULL, start.clone()], [start.clone(), PULL]] {
            assert_eq!(
                judged(workflow(&starts, &reading)),
                (vec![reached.clone()], Vec::new()),
                "{starts:?}"
            );
        }
        let narrowed = Start::Pull(FileFilter::Narrowed);
        let several = [narrowed, start.clone(), push(BranchFilter::Unread)];
        assert_eq!(
            judged(workflow(&several, &reading)),
            (
                vec![reached.clone()],
                vec![
                    unjudged(Unjudged::Branches),
                    of(&[code]),
                    unjudged(Unjudged::Files)
                ]
            ),
            "{code:?}"
        );
        assert_eq!(
            judged(workflow(&[start], &[job("test")])),
            (Vec::new(), Vec::new()),
            "{code:?}"
        );
    }
    let [release, by_hand] = [CodeStart::Release, CodeStart::ByHand].map(Start::OfCode);
    for starts in [
        [release.clone(), by_hand.clone()],
        [by_hand.clone(), release.clone()],
    ] {
        assert_eq!(
            judged(workflow(&starts, &reading)),
            (
                Vec::new(),
                vec![of(&[CodeStart::Release, CodeStart::ByHand])]
            ),
            "{starts:?}"
        );
    }
}

/// A workflow that a branch starts only by changing some files is warned of all the same, and it is said that which files those are was not judged.
///
/// Scenario: a workflow whose job reads a secret, started by a push to any branch and by a pull request, each narrowed by files; by each of these alone; by the one narrowed and the other not, either way round; by a push narrowed by files beside a push to `main` alone; by a push to `main` alone that is narrowed by files; and by a push narrowed by files beside one to branches that did not read, itself narrowed or not, either way round; the first two again, with nothing to warn of; and a pull request narrowed by files beside an outsider's comment, with nothing to warn of for the branch.
///
/// Expected behavior:
/// - where each start that the branch sets off is narrowed, the secret is warned of, and the files are said as not judged, once;
/// - where one is not, the secret is warned of and nothing is left unjudged;
/// - where another start is a push whose branches did not read, those are said as not judged too, before the files;
/// - where the branch sets off none, or there is nothing to warn of, nothing is said;
/// - where outsiders alone are warned of, the files are not said, since no warning hangs on them.
#[test]
fn files_that_narrow_every_start_are_said_beside_the_warnings() {
    use FileFilter::Narrowed;
    let reading = [Job {
        secrets: secrets(&["DEPLOY_KEY"]),
        ..job("deploy")
    }];
    let reached = at(
        Some("deploy"),
        Warning::SecretReached(secrets(&["DEPLOY_KEY"])),
    );
    let pushed = Start::Push(BranchFilter::Every, Narrowed);
    let pulled = Start::Pull(Narrowed);
    let both = [pushed.clone(), pulled.clone()];
    let main = BranchPattern::read("main").unwrap();

    for starts in [
        both.to_vec(),
        vec![pushed.clone()],
        vec![pulled.clone()],
        vec![pushed.clone(), to_main()],
    ] {
        assert_eq!(
            judged(workflow(&starts, &reading)),
            (vec![reached.clone()], vec![unjudged(Unjudged::Files)]),
            "{starts:?}"
        );
    }
    let unread = |files| Start::Push(BranchFilter::Unread, files);
    for starts in [
        [pushed.clone(), unread(FileFilter::Every)],
        [unread(FileFilter::Every), pushed.clone()],
        [pushed.clone(), unread(Narrowed)],
    ] {
        assert_eq!(
            judged(workflow(&starts, &reading)),
            (
                vec![reached.clone()],
                vec![unjudged(Unjudged::Branches), unjudged(Unjudged::Files)]
            ),
            "{starts:?}"
        );
    }
    let comment = Start::Outsiders(OutsiderStart::Comment);
    let opened = Warning::OutsidersStart(BTreeSet::from([OutsiderStart::Comment]));
    assert_eq!(
        judged(workflow(&[comment, pulled.clone()], &[job("test")])),
        (vec![at(None, opened)], Vec::new())
    );
    for starts in [[pushed, PULL], [push(BranchFilter::Every), pulled]] {
        assert_eq!(
            judged(workflow(&starts, &reading)),
            (vec![reached.clone()], Vec::new()),
            "{starts:?}"
        );
    }
    let elsewhere = Start::Push(BranchFilter::Only(vec![main]), Narrowed);
    assert_eq!(
        judged(workflow(&[elsewhere], &reading)),
        (Vec::new(), Vec::new())
    );
    assert_eq!(
        judged(workflow(&both, &[job("test")])),
        (Vec::new(), Vec::new())
    );
}

/// What a job checks out is said as not judged where it is worked out as the job runs and people who may not write to the repository can start the workflow, and never passes there as code that is none of theirs.
///
/// Scenario: a workflow with three jobs, one that calls another workflow, one that checks out code that is worked out as it runs, and one that checks out none of a pull request's, started by an outsider's comment; the second job alone, started by a pull request; and the third alone, started by the comment.
///
/// Expected behavior:
/// - the first gives the warning that outsiders can start it and no other, and says as not judged what the second job checks out, with the comment, and then what the called workflow does;
/// - the second gives no warning, and nothing that was not judged;
/// - the third gives the same warning, and nothing that was not judged.
#[test]
fn a_checkout_that_is_worked_out_is_said_as_not_judged_where_outsiders_can_start_it() {
    let calling = Job {
        calls: true,
        ..job("release")
    };
    let worked_out = Job {
        checkout: Checkout::WorkedOut,
        ..job("test")
    };
    let comment = [Start::Outsiders(OutsiderStart::Comment)];
    let opened = BTreeSet::from([OutsiderStart::Comment]);
    let warned = vec![at(None, Warning::OutsidersStart(opened.clone()))];

    assert_eq!(
        judged(workflow(
            &comment,
            &[calling, worked_out.clone(), job("label")]
        )),
        (
            warned.clone(),
            vec![
                unjudged(Unjudged::Checkout(job_name("test"), opened)),
                unjudged(Unjudged::Called(job_name("release"))),
            ]
        )
    );
    assert_eq!(
        judged(workflow(&[PULL], &[worked_out])),
        (Vec::new(), Vec::new())
    );
    assert_eq!(
        judged(workflow(&comment, &[job("label")])),
        (warned, Vec::new())
    );
}

/// A job that calls another workflow is said as not judged for what that one does, wherever a branch or an outsider may start it.
///
/// Scenario: a workflow with two jobs, one of which calls another workflow, started by a pull request, by a push and by a pull request that are each narrowed by files, by an outsider's issue, by a push to branches that did not read, by a run by hand, and by a push to `main` alone.
///
/// Expected behavior:
/// - by each of the first six, the job that calls is said, and the other is not;
/// - by the last, nothing is.
#[test]
fn what_a_called_workflow_does_is_said_as_not_judged() {
    let jobs = [
        Job {
            calls: true,
            ..job("release")
        },
        job("test"),
    ];
    let called = unjudged(Unjudged::Called(job_name("release")));

    for start in [
        PULL,
        Start::Push(BranchFilter::Every, FileFilter::Narrowed),
        Start::Pull(FileFilter::Narrowed),
        Start::Outsiders(OutsiderStart::Issue),
        push(BranchFilter::Unread),
        Start::OfCode(CodeStart::ByHand),
    ] {
        let (_, not_judged) = judged(workflow(std::slice::from_ref(&start), &jobs));
        assert_eq!(not_judged, vec![called.clone()], "{start:?}");
    }
    assert_eq!(
        judged(workflow(&[to_main()], &jobs)),
        (Vec::new(), Vec::new())
    );
}
