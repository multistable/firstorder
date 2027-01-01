// SPDX-License-Identifier: Apache-2.0
//! What is left where a runner dies between two calls of its cluster, and what the next runner over the same pool makes of it: for each call of a start and of a removal, one that dies once the cluster acted on that one, and one whose next call reaches the cluster only after the next runner acted. A runner that is dead asks nothing more, and so its later calls are lost here: what the launcher then says is heard by nobody.

use firstorder_runner::suite::PoolUnderTest as _;
use firstorder_runner::testing::{ClusterInMemory, ClusterPlay};
use firstorder_runner::{ClusterLauncher, Launcher as _};

use super::suite::OverACluster;
use crate::made::{attempt, claim};

/// More calls than a launcher makes of a cluster that answers none.
const NONE_IS_HEARD: usize = 40;

/// Lets a launcher over `cluster` do `act`, whose runner dies once the cluster answered `calls` calls: the one after them meets `last`, and those after that are lost.
fn dies_after(
    calls: usize,
    last: ClusterPlay,
    cluster: &ClusterInMemory,
    act: impl FnOnce(&ClusterLauncher),
) {
    let mut plays = vec![ClusterPlay::Answer; calls];
    plays.push(last);
    plays.extend(vec![ClusterPlay::LoseTheCall; NONE_IS_HEARD]);
    cluster.play(plays);
    act(&OverACluster::over(cluster.clone()).launcher);
    cluster.play(Vec::new());
}

/// Returns a pool of a new cluster whose runner died as it started card 1's claim, as [`dies_after`] says, with the launcher of the next runner.
fn starting(calls: usize, last: ClusterPlay) -> OverACluster {
    let cluster = ClusterInMemory::controlled();
    dies_after(calls, last, &cluster, |launcher| {
        let _ = launcher.start(&claim(1));
    });
    OverACluster::over(cluster)
}

/// Returns the attempts that `pool` holds.
fn held(pool: &OverACluster) -> Vec<wire::flow::AttemptRef> {
    let held = pool.launcher.held().unwrap();
    held.iter().map(|one| one.attempt).collect()
}

/// A start that was cut short is finished by the next start of the claim, or taken away by a removal, and starts nothing twice, wherever it was cut.
///
/// Scenario: a runner dies as it starts card 1's claim: before its first call; once the attempt's Job is made, and before its Secret is; and once both are. Each time the next runner lists its pool, and starts the claim again; and each time, in another cluster, it removes the attempt instead, and then starts the claim.
///
/// Expected behavior:
/// - the pool holds nothing the first time, and the attempt the other two;
/// - after the second start, one session began, and it runs, and there is one Job;
/// - after the removal, nothing is there, and a session had begun only the third time; and the claim starts one more.
#[test]
fn a_start_that_was_cut_short_is_finished_or_taken_away() {
    for made in 0..=2 {
        let pool = starting(made, ClusterPlay::LoseTheCall);
        let listed = held(&pool);
        let start = pool.launcher.start(&claim(1));

        let expected = if made == 0 { vec![] } else { vec![attempt(1)] };
        assert_eq!(listed, expected, "{made}");
        assert_eq!(start, Ok(()), "{made}");
        assert_eq!(pool.started(attempt(1)), 1, "{made}");
        assert!(pool.runs(attempt(1)), "{made}");
        assert_eq!(held(&pool), [attempt(1)], "{made}");

        let pool = starting(made, ClusterPlay::LoseTheCall);
        let removal = pool.launcher.remove(attempt(1));
        let (left, began) = (pool.cluster.paths(), pool.started(attempt(1)));
        let start = pool.launcher.start(&claim(1));

        assert_eq!(removal, Ok(()), "{made}");
        assert_eq!(left, Vec::<String>::new(), "{made}");
        assert_eq!(began, usize::from(made == 2), "{made}");
        assert_eq!(start, Ok(()), "{made}");
        assert_eq!(pool.started(attempt(1)), began + 1, "{made}");
    }
}

/// A call of a dead runner that reaches the cluster late starts nothing twice: its attempt's name is taken by then, or what it makes has no Secret, and never begins.
///
/// Scenario: a runner dies as it starts card 1's claim, and the call that it made last, for the Job the first time and for the Secret the second, is on its way still. The next runner starts the claim, and then the call is acted on. And where that call is for the Job, in another cluster, the next runner starts the claim and removes the attempt before the call is acted on, and then lists its pool.
///
/// Expected behavior:
/// - one session began, before the late call and after it, and it runs;
/// - the last time, the late call leaves a Job of which nothing began: the list names it, so that it can be removed, and its removal leaves nothing.
#[test]
fn a_late_call_of_a_dead_runner_starts_nothing_twice() {
    for made in 0..=1 {
        let pool = starting(made, ClusterPlay::ActLate);
        let start = pool.launcher.start(&claim(1));
        let before = pool.started(attempt(1));
        pool.cluster.act_late();

        assert_eq!(start, Ok(()), "{made}");
        assert_eq!([before, pool.started(attempt(1))], [1, 1], "{made}");
        assert!(pool.runs(attempt(1)), "{made}");
        assert_eq!(held(&pool), [attempt(1)], "{made}");
    }

    let pool = starting(0, ClusterPlay::ActLate);
    pool.launcher.start(&claim(1)).unwrap();
    pool.launcher.remove(attempt(1)).unwrap();
    pool.cluster.act_late();
    let listed = held(&pool);
    let began = pool.started(attempt(1));
    let removal = pool.launcher.remove(attempt(1));

    assert_eq!(listed, [attempt(1)]);
    assert_eq!(began, 1);
    assert_eq!(removal, Ok(()));
    assert_eq!(pool.cluster.paths(), Vec::<String>::new());
}

/// A removal that was cut short is finished by the next one, and at no time is the attempt off the list while something of it runs.
///
/// Scenario: card 1's attempt runs, and its runner dies as it removes it: before its first call, and once each of the next five was answered, the list of the Jobs, that of the pods, the removal, and the two lists again. Each time the next runner lists its pool, and removes the attempt.
///
/// Expected behavior:
/// - each time, the list names the attempt where something of it runs, and only then;
/// - the removal succeeds, nothing of the attempt is there, and one session had begun.
#[test]
fn a_removal_that_was_cut_short_is_finished_by_the_next() {
    for answered in 0..=5 {
        let cluster = ClusterInMemory::controlled();
        let pool = OverACluster::over(cluster.clone());
        pool.launcher.start(&claim(1)).unwrap();
        dies_after(answered, ClusterPlay::LoseTheCall, &cluster, |launcher| {
            let _ = launcher.remove(attempt(1));
        });
        let pool = OverACluster::over(cluster);

        let runs = pool.runs(attempt(1));
        let listed = held(&pool);
        let removal = pool.launcher.remove(attempt(1));

        assert_eq!(listed.contains(&attempt(1)), runs, "{answered}");
        assert_eq!(removal, Ok(()), "{answered}");
        assert_eq!(pool.cluster.paths(), Vec::<String>::new(), "{answered}");
        assert_eq!(pool.started(attempt(1)), 1, "{answered}");
    }
}
