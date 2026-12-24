// SPDX-License-Identifier: Apache-2.0
//! Evidence keeps the verdict monotone: a change that may merge still may once one more named status of one of its pulls has passed, whatever its other statuses, its touches and its sign-off.

use firstorder_landing_domain::{SignOff, Verdict};
use proptest::prelude::*;
use proptest::sample::{Index, subsequence};
use serde_json::json;
use wire::landing::{PullRead, PullRef, StatusRun};
use wire::policy::Repositories;

use super::protected::{Whole, judged, pool, with_files};
use super::{CORE, SITE, both, changes, passed};
use crate::fixtures::{number, pull, read, table};

/// Returns a run of `name` in `state`, finished at `at`.
fn run(name: &str, state: &str, at: &str) -> StatusRun {
    read(json!({"name": name, "state": state, "at": at}))
}

/// The runs that the property draws beside a change's own: `ci-ok`, which the table requires, passed at eight and failed at seven; `lint`, which nothing requires, failed at eight and passed at half past seven; and `design`, pending.
fn runs() -> Vec<StatusRun> {
    vec![
        run("ci-ok", "passed", "2026-12-20T08:00:00Z"),
        run("ci-ok", "failed", "2026-12-20T07:00:00Z"),
        run("lint", "failed", "2026-12-20T08:00:00Z"),
        run("lint", "passed", "2026-12-20T07:30:00Z"),
        read(json!({"name": "design", "state": "pending"})),
    ]
}

/// Returns the table that names [`CORE`], applied by the statuses that begin `apply/`, and then [`SITE`], each requiring `ci-ok` and merging directly.
fn applied() -> Repositories {
    table(&json!([
        {"name": CORE, "required": ["ci-ok"], "merge": "direct", "applied_by": "apply/"},
        {"name": SITE, "required": ["ci-ok"], "merge": "direct"},
    ]))
}

/// The changes that the property draws, each with its table: the five of [`changes`], under [`both`], of which the first may merge its first repository's pull; and two that may merge their second repository's pull, `multistable/site`'s, whose `ci-ok` passed: one whose first repository's pull merged, under [`both`], and one whose first repository's pull merged and was applied, `apply/one` passed on its commit at eight, under [`applied`].
fn drawn_changes() -> Vec<(Vec<PullRead>, Vec<PullRef>, Repositories)> {
    let applied_merge = pull(
        CORE,
        1,
        "merged",
        &json!({"statuses": [{"name": "apply/one", "state": "passed", "at": "2026-12-20T08:00:00Z"}]}),
    );
    changes()
        .into_iter()
        .map(|(reads, unread)| (reads, unread, both()))
        .chain([
            (
                vec![pull(CORE, 1, "merged", &json!({})), passed(SITE, 2)],
                Vec::new(),
                both(),
            ),
            (vec![applied_merge, passed(SITE, 2)], Vec::new(), applied()),
        ])
        .collect()
}

/// Returns `reads` with `runs` after the statuses of each pull as read that holds statuses: an open pull's, and a merged pull's of its merge's commit.
fn with_runs(reads: Vec<PullRead>, runs: &[StatusRun]) -> Vec<PullRead> {
    reads.into_iter().map(|read| ran(read, runs)).collect()
}

/// Returns `read` with `runs` after its statuses, where it holds statuses.
fn ran(read: PullRead, runs: &[StatusRun]) -> PullRead {
    match read {
        PullRead::Open(mut open) => {
            open.statuses.extend(runs.iter().cloned());
            PullRead::Open(open)
        }
        PullRead::Merged { pull, mut statuses } => {
            statuses.extend(runs.iter().cloned());
            PullRead::Merged { pull, statuses }
        }
        PullRead::Closed { pull } => PullRead::Closed { pull },
    }
}

/// Of the changes that the property draws, three may merge as they stand, each of another shape: the first repository's pull, beside a closed one; the second repository's, once the first's merged; and the second repository's, once the first's merged and was applied.
///
/// Scenario: each change that the property draws is judged with no run, file or sign-off drawn: its sign-off not given and nothing lifted.
///
/// Expected behavior:
/// - the first may merge `multistable/firstorder`'s pull 1, the sixth and the seventh `multistable/site`'s pull 2, and the other four do not.
#[test]
fn the_property_draws_three_changes_that_may_merge_each_of_another_shape() {
    let merging: Vec<Option<PullRef>> = drawn_changes()
        .into_iter()
        .map(|(reads, unread, repositories)| {
            match judged(&reads, &unread, &repositories, &[], SignOff::NotGiven, &[]) {
                Verdict::MayMerge {
                    pull,
                    latest: _,
                    unrequired: _,
                } => Some(pull),
                Verdict::Waits {
                    kept: _,
                    unrequired: _,
                }
                | Verdict::Ended {
                    ended: _,
                    unrequired: _,
                } => None,
            }
        })
        .collect();

    assert_eq!(
        merging,
        [
            Some(number(CORE, 1)),
            None,
            None,
            None,
            None,
            Some(number(SITE, 2)),
            Some(number(SITE, 2)),
        ]
    );
}

proptest! {
    /// A change that may merge still may, of the same pull at the same commit, once one more named status of one of its pulls has passed, at any time, whatever else holds.
    ///
    /// Scenario: each of seven changes, one that may merge its first repository's pull, one that waits on a status, one with a draft, one whose first repository's pulls are unread, one that ended merged, and two that may merge their second repository's pull once the first's merged, one of them applied, has its pulls hold a drawn part of `ci-ok` passed and failed, `lint` failed and passed, and `design` pending; its open pulls change a drawn part of a lockfile, a binary file, a plain file and a file not shown, listed whole or in part; and its sign-off is drawn given or not. Then one of its pulls as read gains a passed run of `ci-ok`, `lint`, `design` or `apply/one`, at seven or at nine.
    ///
    /// Expected behavior:
    /// - where the change may merge before the run, it may merge the same pull at the same commit after it.
    #[test]
    fn a_change_that_may_merge_still_may_once_one_more_status_has_passed(
        at in 0..drawn_changes().len(),
        before in subsequence(runs(), 0..=5),
        listed in subsequence(pool(), 0..=4),
        whole in prop_oneof![Just(Whole::Listed), Just(Whole::InPart)],
        sign_off in prop_oneof![Just(SignOff::Given), Just(SignOff::NotGiven)],
        which in any::<Index>(),
        name in prop_oneof![Just("ci-ok"), Just("lint"), Just("design"), Just("apply/one")],
        when in prop_oneof![Just("2026-12-20T07:00:00Z"), Just("2026-12-20T09:00:00Z")],
    ) {
        let (reads, unread, repositories) = drawn_changes().swap_remove(at);
        let drawn = with_files(&with_runs(reads, &before), &listed, whole);
        let mut more = drawn.clone();
        if !more.is_empty() {
            let one = which.index(more.len());
            let passed = [run(name, "passed", when)];
            more = more
                .into_iter()
                .enumerate()
                .map(|(index, read)| if index == one { ran(read, &passed) } else { read })
                .collect();
        }
        let judged_now = judged(&drawn, &unread, &repositories, &[], sign_off, &[]);
        let judged_after = judged(&more, &unread, &repositories, &[], sign_off, &[]);

        match (&judged_now, &judged_after) {
            (
                Verdict::MayMerge { pull, latest, unrequired: _ },
                Verdict::MayMerge { pull: still, latest: at_commit, unrequired: _ },
            ) => {
                prop_assert_eq!(still, pull);
                prop_assert_eq!(at_commit, latest);
            }
            (
                Verdict::MayMerge { pull: _, latest: _, unrequired: _ },
                Verdict::Waits { kept: _, unrequired: _ } | Verdict::Ended { ended: _, unrequired: _ },
            ) => prop_assert!(false, "{judged_now:?} became {judged_after:?}"),
            (
                Verdict::Waits { kept: _, unrequired: _ } | Verdict::Ended { ended: _, unrequired: _ },
                Verdict::MayMerge { pull: _, latest: _, unrequired: _ }
                | Verdict::Waits { kept: _, unrequired: _ }
                | Verdict::Ended { ended: _, unrequired: _ },
            ) => {}
        }
    }
}
