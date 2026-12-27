// SPDX-License-Identifier: Apache-2.0
//! The order in which the warnings of a repository come, and what was not judged, which no order of the files, of the starts or of the jobs changes.

use std::collections::BTreeSet;

use firstorder_landing_domain::workflows::{
    BranchFilter, CacheAccess, Checkout, Job, NotJudged, OutsiderStart, Start, TokenRights,
    Unjudged, Warned, Warning, Workflow, WorkflowRead, Writes,
};
use proptest::prelude::*;

use super::{PULL, given, job, job_name, path, push, secrets, workflow};

/// Returns the workflow at `name`, which `starts` start: its token's rights are not said, one job of it is warned of for its token and its secret and calls another workflow, and the other takes a pull request's code and asks to fill the cache.
fn open(name: &str, starts: &[Start]) -> Workflow {
    let jobs = [
        Job {
            token: TokenRights::WritesEverything,
            secrets: secrets(&["DEPLOY_KEY"]),
            calls: true,
            ..job("deploy")
        },
        Job {
            checkout: Checkout::Pull,
            cache: CacheAccess::Filled,
            ..job("test")
        },
    ];
    Workflow {
        path: path(name),
        token: TokenRights::NotSaid,
        ..workflow(starts, &jobs)
    }
}

/// Returns the workflow `a.yml`, which a pull request and two things that outsiders can do start.
fn first() -> Workflow {
    let issue = Start::Outsiders(OutsiderStart::Issue);
    let comment = Start::Outsiders(OutsiderStart::Comment);
    open("a.yml", &[PULL, issue, comment])
}

/// Returns a repository of four files: `first`; `b.yml`, which the same things start; `c.yml`, whose branches did not read; and `d.yml`, which did not read.
fn repository(first: Workflow) -> Vec<WorkflowRead> {
    let mut starts = first.starts.clone();
    starts.reverse();
    let unread = push(BranchFilter::Unread);
    vec![
        WorkflowRead::Whole(first),
        WorkflowRead::Whole(open("b.yml", &starts)),
        WorkflowRead::Whole(open("c.yml", &[unread, Start::Other])),
        WorkflowRead::Unread(path("d.yml")),
    ]
}

/// The warnings of a repository come by the workflow's path, what holds of a whole workflow before its jobs, then by the job's name, and then in the order of the kinds of warning; and what was not judged by the path, and then in the order of its own kinds.
///
/// Scenario: a repository of two workflows that a pull request, an outsider's issue and an outsider's comment start, whose token is not said and whose two jobs are each warned of twice; one whose branches did not read; and a file that did not read; given from the last to the first.
///
/// Expected behavior:
/// - each workflow's warnings come whole, `a.yml`'s first: at the workflow, that outsiders can start it, and then its token; at `deploy`, its token and then its secret; and at `test`, the pull request's code and then the cache;
/// - what was not judged comes `a.yml`, `b.yml`, `c.yml`'s branches and then its call, and `d.yml`.
#[test]
fn the_warnings_come_in_one_order() {
    let mut read = repository(first());
    read.reverse();
    let (warned, not_judged) = given(&read);

    let opened = BTreeSet::from([OutsiderStart::Comment, OutsiderStart::Issue]);
    let one = |name: &str| {
        [
            (None, Warning::OutsidersStart(opened.clone())),
            (None, Warning::TokenNotSaid),
            (Some("deploy"), Warning::TokenWrites(Writes::Everything)),
            (
                Some("deploy"),
                Warning::SecretHandedOn(secrets(&["DEPLOY_KEY"])),
            ),
            (Some("test"), Warning::OutsidersCode(opened.clone())),
            (Some("test"), Warning::CacheFilled(opened.clone())),
        ]
        .map(|(job, warning)| Warned {
            path: path(name),
            job: job.map(job_name),
            warning,
        })
    };
    let left = |name: &str, what: Unjudged| NotJudged {
        path: path(name),
        what,
    };
    let called = || Unjudged::Called(job_name("deploy"));

    assert_eq!(warned, [one("a.yml"), one("b.yml")].concat());
    assert_eq!(
        not_judged,
        vec![
            left("a.yml", called()),
            left("b.yml", called()),
            left("c.yml", Unjudged::Branches),
            left("c.yml", called()),
            left("d.yml", Unjudged::Whole),
        ]
    );
}

/// Draws [`repository`] with its files in an order of their own, and the starts and the jobs of its first workflow in theirs.
fn shuffled() -> impl Strategy<Value = Vec<WorkflowRead>> {
    let starts = Just(first().starts).prop_shuffle();
    let jobs = Just(first().jobs).prop_shuffle();
    (starts, jobs).prop_flat_map(|(starts, jobs)| {
        let first = Workflow {
            starts,
            jobs,
            ..first()
        };
        Just(repository(first)).prop_shuffle()
    })
}

proptest! {
    /// What is warned of a repository is the same whatever the order of its files, and of a workflow's starts and jobs.
    ///
    /// Scenario: a repository of two workflows that are warned of, one whose branches did not read and one file that did not read, its files shuffled, and the starts and the jobs of one workflow too.
    ///
    /// Expected behavior:
    /// - the warnings, and what was not judged, are those of the repository as written.
    #[test]
    fn the_warnings_are_the_same_in_any_order(read in shuffled()) {
        prop_assert_eq!(given(&read), given(&repository(first())));
    }
}
