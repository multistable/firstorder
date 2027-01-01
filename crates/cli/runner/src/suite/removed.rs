// SPDX-License-Identifier: Apache-2.0
//! The suite's clauses on removals: what a removal takes off the list, what one that failed leaves there, that nothing of an attempt runs once one returned, and what those that are asked for together say of each attempt.

use super::{
    Fault, PoolUnderTest, assert_holds, assert_removes, assert_run, assert_starts, attempt,
    four_attempts,
};
use crate::{Launcher as _, Removed};

/// A removal takes its attempt off the list and leaves the others on it, and an attempt that the pool does not hold is removed already.
///
/// Four attempts are started, of which each after the first differs from the first in one alone of its card, its turn and its number; the first is removed twice, and card 3's, which was never started, once. Each removal succeeds, and after each the pool holds the other three alone, and each of them runs.
///
/// # Panics
///
/// Where the launcher does otherwise, as an assertion fails.
pub fn a_removal_takes_an_attempt_off_the_list_and_one_not_held_is_removed_already(
    pool: &impl PoolUnderTest,
) {
    let four = four_attempts();
    let ([removed, others @ ..], never_held) = (four, attempt(3));
    for attempt in four {
        assert_starts(pool, attempt);
    }

    for attempt in [removed, removed, never_held] {
        assert_removes(pool, attempt);

        assert_holds(pool.launcher(), &others);
        assert_run(pool, &others);
    }
}

/// An attempt whose removal failed is held still, until a removal of it succeeds.
///
/// Card 1's attempt is started, and cannot be removed; it is removed; then it can be, and it is removed again. The first removal fails, and the pool holds the attempt; the second succeeds, and the pool holds nothing.
///
/// # Panics
///
/// Where the launcher does otherwise, as an assertion fails.
pub fn a_removal_that_failed_leaves_the_attempt_held(pool: &impl PoolUnderTest) {
    let kept = attempt(1);
    assert_starts(pool, kept);
    pool.fail_at(vec![Fault::Removing(kept)]);

    let removal = pool.launcher().remove(kept);

    assert!(removal.is_err(), "a removal that failed says so");
    assert_holds(pool.launcher(), &[kept]);
    pool.fail_at(Vec::new());
    assert_removes(pool, kept);
    assert_holds(pool.launcher(), &[]);
}

/// Once a removal returned, nothing of its attempt runs, and what runs of another attempt runs on.
///
/// Four attempts are started, of which each after the first differs from the first in one alone of its card, its turn and its number, and the first is removed. All four ran before; at the moment that the removal returns, nothing of the first runs, and each of the other three does; and the pool holds those three.
///
/// It claims this of what [`PoolUnderTest::runs`] can see where the pool runs turns, and no more. No test sees the whole of that place: a process that left its attempt's group is not seen, nor is one on a machine that no longer answers.
///
/// # Panics
///
/// Where the launcher does otherwise, as an assertion fails.
pub fn nothing_of_an_attempt_runs_once_its_removal_returned(pool: &impl PoolUnderTest) {
    let four = four_attempts();
    let [removed, others @ ..] = four;
    for attempt in four {
        assert_starts(pool, attempt);
    }
    assert_run(pool, &four);

    assert_removes(pool, removed);

    assert!(!pool.runs(removed), "nothing of the removed attempt runs");
    assert_run(pool, &others);
    assert_holds(pool.launcher(), &others);
}

/// Attempts that are removed together are each told as gone only where nothing of it runs: one whose removal failed is held still, and holds back no other, and so is each that was not asked for, since nothing more was to begin.
///
/// Four attempts are started, of which each after the first differs from the first in one alone of its card, its turn and its number, and card 2's cannot be removed. The four are removed together where the time to begin anything is over: none is gone and none failed, the pool holds the four, and each runs. Then they are removed together in time, with card 3's, which was never started: card 2's alone failed, and the other four are gone, of none of which anything runs as the launcher returns; and the pool holds card 2's alone.
///
/// # Panics
///
/// Where the launcher does otherwise, as an assertion fails.
pub fn attempts_removed_together_are_gone_only_where_nothing_of_them_runs(
    pool: &impl PoolUnderTest,
) {
    let four = four_attempts();
    let [first, kept, third, fourth] = four;
    for attempt in four {
        assert_starts(pool, attempt);
    }
    pool.fail_at(vec![Fault::Removing(kept)]);

    let too_late = pool.launcher().remove_all(&four, || false);

    assert_eq!(
        too_late,
        Removed::default(),
        "nothing is asked for too late"
    );
    assert_holds(pool.launcher(), &four);
    assert_run(pool, &four);

    let asked = [first, kept, third, fourth, attempt(3)];
    let Removed {
        mut gone,
        unremoved,
    } = pool.launcher().remove_all(&asked, || true);

    for removed in [first, third, fourth] {
        assert!(!pool.runs(removed), "nothing of {removed:?} runs");
    }
    let failed: Vec<_> = unremoved.iter().map(|one| one.attempt).collect();
    assert_eq!(failed, [kept], "what failed");
    let mut expected = [first, third, fourth, attempt(3)];
    expected.sort_unstable();
    gone.sort_unstable();
    assert_eq!(gone, expected, "what is gone");
    assert_holds(pool.launcher(), &[kept]);
}
