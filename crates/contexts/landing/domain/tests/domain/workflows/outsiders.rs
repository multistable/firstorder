// SPDX-License-Identifier: Apache-2.0
//! What a repository's workflows hand to people who may not write to the repository: the workflow that they start, the pull request's code that a job of it takes, and the cache that it asks to fill.

use std::collections::BTreeSet;

use firstorder_landing_domain::workflows::{
    BranchFilter, CacheAccess, Checkout, CodeStart, Job, OutsiderStart, Start, Warning, Workflow,
};

use super::{PULL, at, job, judged, push, workflow};

/// A workflow that people who may not write to the repository can start is warned of once, by each start that lets them, and one that a pull request starts as the pull request has it is not.
///
/// Scenario: a workflow whose token may write nothing and whose one job reads nothing, started by each of the nine starts that are open to them, by two of these named twice, and by a pull request, a push, a branch that was made and something else.
///
/// Expected behavior:
/// - each of the nine gives the one warning, with that start;
/// - the two together give one warning, with both, each once;
/// - none of the others gives a warning.
#[test]
fn a_workflow_that_outsiders_can_start_is_warned_of_by_each_such_start() {
    use OutsiderStart::{
        Comment, Discussion, DiscussionComment, Fork, Issue, Pull, RunOfAnother, Star, WikiPage,
    };
    let warned = |starts: &[OutsiderStart]| {
        let starts: Vec<Start> = starts.iter().copied().map(Start::Outsiders).collect();
        judged(workflow(&starts, &[job("label")])).0
    };
    let opened = |starts: &[OutsiderStart]| {
        let starts = starts.iter().copied().collect();
        vec![at(None, Warning::OutsidersStart(starts))]
    };

    for start in [
        Pull,
        RunOfAnother,
        Comment,
        Issue,
        Discussion,
        DiscussionComment,
        Fork,
        Star,
        WikiPage,
    ] {
        assert_eq!(warned(&[start]), opened(&[start]), "{start:?}");
    }
    assert_eq!(
        warned(&[Comment, Pull, Comment, Pull]),
        opened(&[Pull, Comment])
    );
    for start in [
        PULL,
        push(BranchFilter::Every),
        Start::BranchMade,
        Start::OfCode(CodeStart::ByHand),
        Start::Other,
    ] {
        let (none, _) = judged(workflow(std::slice::from_ref(&start), &[job("label")]));
        assert_eq!(none, Vec::new(), "{start:?}");
    }
}

/// A job that checks out a pull request's code is warned of beside its workflow, where people who may not write to the repository can start it, and nowhere else.
///
/// Scenario: a workflow with a job that takes the pull request's code and one that does not, started by an outsider's pull request, and then by a pull request that runs as the pull request has the repository.
///
/// Expected behavior:
/// - the first gives the workflow's warning, and then the stronger one at the job that takes the code;
/// - the second gives none.
#[test]
fn a_pull_requests_code_in_a_workflow_that_outsiders_can_start_is_a_warning_of_its_own() {
    let jobs = [
        Job {
            checkout: Checkout::Pull,
            ..job("test")
        },
        job("label"),
    ];
    let opened = BTreeSet::from([OutsiderStart::Pull]);

    let (outsiders, _) = judged(workflow(&[Start::Outsiders(OutsiderStart::Pull)], &jobs));
    let (own, _) = judged(workflow(&[PULL], &jobs));

    assert_eq!(
        outsiders,
        vec![
            at(None, Warning::OutsidersStart(opened.clone())),
            at(Some("test"), Warning::OutsidersCode(opened)),
        ]
    );
    assert_eq!(own, Vec::new());
}

/// The repository's cache is warned of where a workflow that people who may not write to the repository can start asks for the right to fill it, and a job's own word takes the place of its workflow's.
///
/// Scenario: a workflow with one job, started by the run of another workflow: neither says anything of the cache; the workflow asks to fill it; so does the job; the workflow asks and the job asks not to; the workflow asks, with a second job that asks not to beside the silent one; and then the workflow and the job both ask, started by a pull request and a push to any branch.
///
/// Expected behavior:
/// - where neither says, only that outsiders can start it is warned of;
/// - where the workflow asks and the job is silent, the cache is warned of at the workflow, and where the job asks, at the job;
/// - where the job asks not to, the cache is not warned of;
/// - with the two jobs, the cache is warned of at the workflow, since one of them says nothing of its own;
/// - nor is it where only a branch starts the workflow.
#[test]
fn the_cache_is_warned_of_only_where_outsiders_may_fill_it() {
    use CacheAccess::{Filled, NotFilled, NotSaid};
    let warned = |own: CacheAccess, its: CacheAccess, starts: &[Start]| {
        let test = Job {
            cache: its,
            ..job("test")
        };
        judged(Workflow {
            cache: own,
            ..workflow(starts, &[test])
        })
        .0
    };
    let after = [Start::Outsiders(OutsiderStart::RunOfAnother)];
    let branches = [PULL, push(BranchFilter::Every)];
    let another = BTreeSet::from([OutsiderStart::RunOfAnother]);
    let opened = at(None, Warning::OutsidersStart(another.clone()));
    let cache = |job: Option<&str>| at(job, Warning::CacheFilled(another.clone()));

    assert_eq!(warned(NotSaid, NotSaid, &after), vec![opened.clone()]);
    assert_eq!(
        warned(Filled, NotSaid, &after),
        vec![opened.clone(), cache(None)]
    );
    assert_eq!(
        warned(NotSaid, Filled, &after),
        vec![opened.clone(), cache(Some("test"))]
    );
    assert_eq!(warned(Filled, NotFilled, &after), vec![opened.clone()]);
    let two = [
        job("test"),
        Job {
            cache: NotFilled,
            ..job("lint")
        },
    ];
    let (beside, _) = judged(Workflow {
        cache: Filled,
        ..workflow(&after, &two)
    });
    assert_eq!(beside, vec![opened, cache(None)]);
    assert_eq!(warned(Filled, Filled, &branches), Vec::new());
}
