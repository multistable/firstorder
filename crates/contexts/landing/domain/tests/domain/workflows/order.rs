// SPDX-License-Identifier: Apache-2.0
//! The order in which the warnings of a repository come, and what was not judged, which no order of the files, of the starts or of the jobs changes.

use std::collections::BTreeSet;

use firstorder_landing_domain::workflows::{
    BranchFilter, CacheAccess, Job, NotJudged, OutsiderStart, Start, TokenRights, Unjudged, Warned,
    Warning, Workflow, WorkflowRead, Writes,
};
use proptest::prelude::*;

use super::{given, job, job_name, path, secrets, workflow};

/// Returns a repository of four files: two workflows that are each warned of at the workflow and at two jobs, one whose branches did not read, and one file that did not read.
fn repository() -> Vec<WorkflowRead> {
    let jobs = [
        Job {
            token: TokenRights::WritesEverything,
            secrets: secrets(&["DEPLOY_KEY"]),
            calls: true,
            ..job("deploy")
        },
        Job {
            takes_pull: true,
            cache: CacheAccess::Filled,
            ..job("test")
        },
    ];
    let open = |name: &str, starts: &[Start]| {
        WorkflowRead::Whole(Workflow {
            path: path(name),
            token: TokenRights::NotSaid,
            ..workflow(starts, &jobs)
        })
    };
    let issue = Start::Outsiders(OutsiderStart::Issue);
    let comment = Start::Outsiders(OutsiderStart::Comment);
    let unread = Start::Push(BranchFilter::Unread);
    vec![
        open("a.yml", &[Start::Pull, issue.clone(), comment.clone()]),
        open("b.yml", &[comment, Start::Pull, issue]),
        open("c.yml", &[unread, Start::Other]),
        WorkflowRead::Unread(path("d.yml")),
    ]
}

/// The warnings of a repository come by the workflow's path, what holds of a whole workflow before its jobs, then by the job's name, and then in the order of the kinds of warning; and what was not judged by the path, and then in the order of its own kinds.
///
/// Scenario: a repository with one workflow that a pull request and an outsider's issue start, whose token is not said and whose jobs are each warned of twice, given in the order `b.yml`, `a.yml`, and with files that could not be judged.
///
/// Expected behavior:
/// - each workflow's warnings come whole, `a.yml`'s first: at the workflow, that outsiders can start it, and then its token; at `deploy`, its token and then its secret; and at `test`, the pull request's code and then the cache;
/// - what was not judged comes `a.yml`, `b.yml`, `c.yml`'s branches and then its call, and `d.yml`.
#[test]
fn the_warnings_come_in_one_order() {
    let mut read = repository();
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
                Warning::SecretReached(secrets(&["DEPLOY_KEY"])),
            ),
            (Some("test"), Warning::OutsidersCode),
            (Some("test"), Warning::CacheFilled),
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
    let mut read = repository();
    let WorkflowRead::Whole(first) = read.remove(0) else {
        panic!("the first file is a workflow");
    };
    let starts = Just(first.starts.clone()).prop_shuffle();
    let jobs = Just(first.jobs.clone()).prop_shuffle();
    (starts, jobs).prop_flat_map(move |(starts, jobs)| {
        let mut all = read.clone();
        all.push(WorkflowRead::Whole(Workflow {
            starts,
            jobs,
            ..first.clone()
        }));
        Just(all).prop_shuffle()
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
        prop_assert_eq!(given(&read), given(&repository()));
    }
}
