// SPDX-License-Identifier: Apache-2.0
//! The launcher over a cluster, held to each clause of the launchers' suite, as every launcher is: over a cluster in memory that plays itself, by a clock that moves where everything waits.

use std::time::Duration;

use firstorder_runner::suite::{self, End, Fault, PoolUnderTest};
use firstorder_runner::testing::{ClusterInMemory, sessions};
use firstorder_runner::{ClusterLauncher, LauncherFailure};
use serde_json::json;
use tokio::runtime::{Builder, Handle};
use tokio::time::Instant;
use wire::flow::{AttemptRef, AttemptToken, HandedOrder};

use super::pool;

/// A pool in a cluster in memory, and its launcher.
pub(super) struct OverACluster {
    /// The cluster.
    pub(super) cluster: ClusterInMemory,
    /// The launcher.
    pub(super) launcher: ClusterLauncher,
    /// The launcher's runtime, whose clock it goes by.
    clock: Handle,
}

impl OverACluster {
    /// Returns a launcher made anew over `cluster`, as a runner that starts again makes its own.
    pub(super) fn over(cluster: ClusterInMemory) -> Self {
        let runtime = Builder::new_current_thread()
            .enable_time()
            .start_paused(true)
            .build()
            .unwrap();
        let clock = runtime.handle().clone();
        let asked_by = {
            let _within = runtime.enter();
            cluster.asked_by(pool())
        };
        Self {
            launcher: ClusterLauncher::over(runtime, asked_by, sessions()),
            cluster,
            clock,
        }
    }

    /// Returns the time by the launcher's clock.
    pub(super) fn now(&self) -> Instant {
        let _within = self.clock.enter();
        Instant::now()
    }

    /// Lets `long` pass by the launcher's clock.
    pub(super) fn let_pass(&self, long: Duration) {
        self.clock.block_on(tokio::time::advance(long));
    }

    /// Returns what `act` came to, and how long it took by the launcher's clock.
    pub(super) fn timed<T>(
        &self,
        act: impl FnOnce(&ClusterLauncher) -> Result<T, LauncherFailure>,
    ) -> (Result<T, LauncherFailure>, Duration) {
        let began = self.now();
        let done = act(&self.launcher);
        (done, self.now().duration_since(began))
    }
}

impl Default for OverACluster {
    fn default() -> Self {
        Self::over(ClusterInMemory::controlled())
    }
}

impl PoolUnderTest for OverACluster {
    type Launcher = ClusterLauncher;

    fn launcher(&self) -> &ClusterLauncher {
        &self.launcher
    }

    fn made_anew(&self) -> ClusterLauncher {
        Self::over(self.cluster.clone()).launcher
    }

    fn fail_at(&self, faults: Vec<Fault>) {
        self.cluster.fail_at(faults);
    }

    fn end(&self, attempt: AttemptRef, how: End) {
        let (phase, code) = match how {
            End::Well => ("Succeeded", 0),
            End::Crashed => ("Failed", 1),
        };
        let ended = json!({"exitCode": code, "startedAt": "2026-12-19T11:00:00Z"});
        let session = json!({"name": "session", "state": {"terminated": ended}});
        let pod = json!({"phase": phase, "containerStatuses": [session]});
        self.cluster.show(attempt, json!({}), vec![pod]);
    }

    fn started(&self, attempt: AttemptRef) -> usize {
        self.cluster.begun(attempt).len()
    }

    fn started_from(&self, attempt: AttemptRef) -> Option<(HandedOrder, AttemptToken)> {
        let files = self.cluster.begun(attempt).pop()?;
        let order = serde_json::from_slice(&files["order"]).unwrap();
        let token = String::from_utf8(files["token"].clone()).unwrap();
        Some((order, token.try_into().unwrap()))
    }

    fn runs(&self, attempt: AttemptRef) -> bool {
        self.cluster.runs(attempt)
    }
}

/// An attempt is started from its claim's work order as it came, and from its claim's token.
///
/// Scenario: the suite's clause of that name, on the launcher over a cluster.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn an_attempt_is_started_from_its_order_as_it_came_and_its_token() {
    suite::an_attempt_is_started_from_its_order_as_it_came_and_its_token(&OverACluster::default());
}

/// A claim whose attempt the pool holds already is left as it is, however often it is handed.
///
/// Scenario: the suite's clause of that name, on the launcher over a cluster.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_claim_handed_again_is_started_once() {
    suite::a_claim_handed_again_is_started_once(&OverACluster::default());
}

/// An attempt that ended by itself is held until it is removed.
///
/// Scenario: the suite's clause of that name, on the launcher over a cluster.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn an_attempt_that_ended_is_held_until_its_removal() {
    suite::an_attempt_that_ended_is_held_until_its_removal(&OverACluster::default());
}

/// How each attempt stands is told with it.
///
/// Scenario: the suite's clause of that name, on the launcher over a cluster.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn how_each_attempt_stands_is_told_with_it() {
    suite::how_each_attempt_stands_is_told_with_it(&OverACluster::default());
}

/// Of an attempt that it did not hold, the pool holds nothing once its start failed, and the same claim can be started afterwards.
///
/// Scenario: the suite's clause of that name, on the launcher over a cluster, which fails once the attempt's Job is made.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_start_that_failed_holds_nothing_and_can_be_made_again() {
    suite::a_start_that_failed_holds_nothing_and_can_be_made_again(&OverACluster::default());
}

/// The list of what the pool holds is every attempt that it holds, or a failure.
///
/// Scenario: the suite's clause of that name, on the launcher over a cluster, which cannot list the pods once it listed the Jobs.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn the_list_is_every_attempt_held_or_a_failure() {
    suite::the_list_is_every_attempt_held_or_a_failure(&OverACluster::default());
}

/// A pool that cannot be read is never taken for one that holds nothing.
///
/// Scenario: the suite's clause of that name, on the launcher over a cluster, which cannot list the pods once it listed the Jobs.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_pool_that_cannot_be_read_is_not_taken_for_an_empty_one() {
    suite::a_pool_that_cannot_be_read_is_not_taken_for_an_empty_one(&OverACluster::default());
}

/// A removal takes its attempt off the list, and an attempt that is not held is removed already.
///
/// Scenario: the suite's clause of that name, on the launcher over a cluster.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_removal_takes_an_attempt_off_the_list_and_one_not_held_is_removed_already() {
    suite::a_removal_takes_an_attempt_off_the_list_and_one_not_held_is_removed_already(
        &OverACluster::default(),
    );
}

/// An attempt whose removal failed is held still.
///
/// Scenario: the suite's clause of that name, on the launcher over a cluster, where the attempt's pod does not go once it is asked to.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_removal_that_failed_leaves_the_attempt_held() {
    suite::a_removal_that_failed_leaves_the_attempt_held(&OverACluster::default());
}

/// Once a removal returned, nothing of its attempt runs.
///
/// Scenario: the suite's clause of that name, on the launcher over a cluster, where a pod takes a while to go.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn nothing_of_an_attempt_runs_once_its_removal_returned() {
    suite::nothing_of_an_attempt_runs_once_its_removal_returned(&OverACluster::default());
}

/// What the pool holds is known from the pool alone.
///
/// Scenario: the suite's clause of that name, on the launcher over a cluster.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_launcher_made_anew_knows_what_the_pool_holds() {
    suite::a_launcher_made_anew_knows_what_the_pool_holds(&OverACluster::default());
}

/// An attempt that the pool holds is held still once a start of it failed.
///
/// Scenario: the suite's clause of that name, on the launcher over a cluster.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn an_attempt_that_is_held_is_held_still_once_a_start_of_it_failed() {
    suite::an_attempt_that_is_held_is_held_still_once_a_start_of_it_failed(&OverACluster::default());
}

/// Attempts that are removed together are each told as gone only where nothing of it runs.
///
/// Scenario: the suite's clause of that name, on the launcher over a cluster, where one attempt's pod does not go once it is asked to.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn attempts_removed_together_are_gone_only_where_nothing_of_them_runs() {
    suite::attempts_removed_together_are_gone_only_where_nothing_of_them_runs(
        &OverACluster::default(),
    );
}
