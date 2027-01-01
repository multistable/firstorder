// SPDX-License-Identifier: Apache-2.0
//! The stand-in for where a pool runs turns, held to each clause of the launchers' suite, as every launcher is.

use firstorder_runner::suite::{self, End, Fault, PoolUnderTest};
use firstorder_runner::testing::{Act, LauncherInMemory};
use wire::flow::{AttemptRef, AttemptToken, HandedClaim, HandedOrder, ReturnedLoss};

/// What the stand-in's tests hand the suite: a launcher in memory, whose clones share its pool.
#[derive(Default)]
struct InMemory(LauncherInMemory);

impl InMemory {
    /// Returns each claim from which the launcher started `attempt`, in order.
    fn claims_started(&self, attempt: AttemptRef) -> Vec<HandedClaim> {
        self.0
            .acts()
            .into_iter()
            .filter_map(|act| match act {
                Act::Started(claim) => (claim.attempt_ref() == attempt).then_some(claim),
                Act::Removed(_) => None,
            })
            .collect()
    }
}

impl PoolUnderTest for InMemory {
    type Launcher = LauncherInMemory;

    fn launcher(&self) -> &LauncherInMemory {
        &self.0
    }

    fn made_anew(&self) -> LauncherInMemory {
        self.0.clone()
    }

    fn fail_at(&self, faults: Vec<Fault>) {
        self.0.fail_at(faults);
    }

    fn end(&self, attempt: AttemptRef, how: End) {
        match how {
            End::Well => self.0.end(attempt),
            End::Crashed => self.0.lose(attempt, ReturnedLoss::Crashed),
        }
    }

    fn started(&self, attempt: AttemptRef) -> usize {
        self.claims_started(attempt).len()
    }

    fn started_from(&self, attempt: AttemptRef) -> Option<(HandedOrder, AttemptToken)> {
        let last = self.claims_started(attempt).pop()?;
        Some((last.work_order, last.attempt_token))
    }

    fn runs(&self, attempt: AttemptRef) -> bool {
        self.0.runs(attempt)
    }
}

/// An attempt is started from its claim's work order as it came, and from its claim's token.
///
/// Scenario: the suite's clause of that name, on the launcher in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn an_attempt_is_started_from_its_order_as_it_came_and_its_token() {
    suite::an_attempt_is_started_from_its_order_as_it_came_and_its_token(&InMemory::default());
}

/// A claim whose attempt the pool holds already is left as it is, however often it is handed.
///
/// Scenario: the suite's clause of that name, on the launcher in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_claim_handed_again_is_started_once() {
    suite::a_claim_handed_again_is_started_once(&InMemory::default());
}

/// An attempt that ended by itself is held until it is removed.
///
/// Scenario: the suite's clause of that name, on the launcher in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn an_attempt_that_ended_is_held_until_its_removal() {
    suite::an_attempt_that_ended_is_held_until_its_removal(&InMemory::default());
}

/// How each attempt stands is told with it.
///
/// Scenario: the suite's clause of that name, on the launcher in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn how_each_attempt_stands_is_told_with_it() {
    suite::how_each_attempt_stands_is_told_with_it(&InMemory::default());
}

/// Of an attempt that it did not hold, the pool holds nothing once its start failed, and the same claim can be started afterwards.
///
/// Scenario: the suite's clause of that name, on the launcher in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_start_that_failed_holds_nothing_and_can_be_made_again() {
    suite::a_start_that_failed_holds_nothing_and_can_be_made_again(&InMemory::default());
}

/// The list of what the pool holds is every attempt that it holds, or a failure.
///
/// Scenario: the suite's clause of that name, on the launcher in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn the_list_is_every_attempt_held_or_a_failure() {
    suite::the_list_is_every_attempt_held_or_a_failure(&InMemory::default());
}

/// A pool that cannot be read is never taken for one that holds nothing.
///
/// Scenario: the suite's clause of that name, on the launcher in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_pool_that_cannot_be_read_is_not_taken_for_an_empty_one() {
    suite::a_pool_that_cannot_be_read_is_not_taken_for_an_empty_one(&InMemory::default());
}

/// A removal takes its attempt off the list, and an attempt that is not held is removed already.
///
/// Scenario: the suite's clause of that name, on the launcher in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_removal_takes_an_attempt_off_the_list_and_one_not_held_is_removed_already() {
    suite::a_removal_takes_an_attempt_off_the_list_and_one_not_held_is_removed_already(
        &InMemory::default(),
    );
}

/// An attempt whose removal failed is held still.
///
/// Scenario: the suite's clause of that name, on the launcher in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_removal_that_failed_leaves_the_attempt_held() {
    suite::a_removal_that_failed_leaves_the_attempt_held(&InMemory::default());
}

/// Once a removal returned, nothing of its attempt runs.
///
/// Scenario: the suite's clause of that name, on the launcher in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn nothing_of_an_attempt_runs_once_its_removal_returned() {
    suite::nothing_of_an_attempt_runs_once_its_removal_returned(&InMemory::default());
}

/// What the pool holds is known from the pool alone.
///
/// Scenario: the suite's clause of that name, on the launcher in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_launcher_made_anew_knows_what_the_pool_holds() {
    suite::a_launcher_made_anew_knows_what_the_pool_holds(&InMemory::default());
}

/// An attempt that the pool holds is held still once a start of it failed.
///
/// Scenario: the suite's clause of that name, on the launcher in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn an_attempt_that_is_held_is_held_still_once_a_start_of_it_failed() {
    suite::an_attempt_that_is_held_is_held_still_once_a_start_of_it_failed(&InMemory::default());
}

/// Attempts that are removed together are each told as gone only where nothing of it runs.
///
/// Scenario: the suite's clause of that name, on the launcher in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn attempts_removed_together_are_gone_only_where_nothing_of_them_runs() {
    suite::attempts_removed_together_are_gone_only_where_nothing_of_them_runs(&InMemory::default());
}
