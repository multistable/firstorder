// SPDX-License-Identifier: Apache-2.0
//! Evidence keeps the verdict monotone: a change that may merge still may once one more named status of one of its pulls has passed, whatever its other statuses, its touches and its sign-off.

use firstorder_landing_domain::{SignOff, Verdict};
use proptest::prelude::*;
use proptest::sample::{Index, subsequence};
use serde_json::json;
use wire::landing::{PullRead, StatusRun};

use super::protected::{Whole, judged, pool, with_files};
use super::{both, changes};
use crate::fixtures::read;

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

proptest! {
    /// A change that may merge still may, of the same pull at the same commit, once one more named status of one of its pulls has passed, at any time, whatever else holds.
    ///
    /// Scenario: each of five changes, one that may merge, one that waits on a status, one with a draft, one whose first repository's pulls are unread, and one that ended merged, has its pulls hold a drawn part of `ci-ok` passed and failed, `lint` failed and passed, and `design` pending; its open pulls change a drawn part of a lockfile, a binary file, a plain file and a file not shown, listed whole or in part; and its sign-off is drawn given or not. Then one of its pulls as read gains a passed run of `ci-ok`, `lint` or `design`, at seven or at nine.
    ///
    /// Expected behavior:
    /// - where the change may merge before the run, it may merge the same pull at the same commit after it.
    #[test]
    fn a_change_that_may_merge_still_may_once_one_more_status_has_passed(
        at in 0..changes().len(),
        before in subsequence(runs(), 0..=5),
        listed in subsequence(pool(), 0..=4),
        whole in prop_oneof![Just(Whole::Listed), Just(Whole::InPart)],
        sign_off in prop_oneof![Just(SignOff::Given), Just(SignOff::NotGiven)],
        which in any::<Index>(),
        name in prop_oneof![Just("ci-ok"), Just("lint"), Just("design")],
        when in prop_oneof![Just("2026-12-20T07:00:00Z"), Just("2026-12-20T09:00:00Z")],
    ) {
        let (reads, unread) = changes().swap_remove(at);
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
        let judged_now = judged(&drawn, &unread, &both(), &[], sign_off, &[]);
        let judged_after = judged(&more, &unread, &both(), &[], sign_off, &[]);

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
