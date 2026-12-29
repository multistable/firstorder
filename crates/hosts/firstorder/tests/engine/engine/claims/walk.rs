// SPDX-License-Identifier: Apache-2.0
//! A pool whose runner keeps the protocol, played over the use cases in every order of a claim, a lost answer, a lapse and a return.

use std::collections::BTreeSet;

use flow_application::{Judged, LeaseNumber};
use wire::flow::AttemptRef;

use super::{Both, DROP, LAPSE, begun, claims, offered, order, returns};

/// One thing that happens to the pool or in the program.
#[derive(Clone, Copy, Debug)]
enum Happens {
    /// The runner claims, naming each Job that stands, and does what it is answered.
    Claims,
    /// The runner claims, and its answer is lost.
    ClaimsInVain,
    /// The program finds the claim of the attempt lapsed.
    Lapses,
    /// The Job that stands ends, and the runner returns its attempt and removes it.
    Returns,
}

/// Returns every order of `rest`, each after `before`.
fn orders(before: &[Happens], rest: &[Happens]) -> Vec<Vec<Happens>> {
    if rest.is_empty() {
        return vec![before.to_vec()];
    }
    let mut all = Vec::new();
    for place in 0..rest.len() {
        let (mut before, mut rest) = (before.to_vec(), rest.to_vec());
        before.push(rest.remove(place));
        all.extend(orders(&before, &rest));
    }
    all
}

/// The pool, and the engine that offers the attempts of the card 1's turn 1.
struct Walk {
    /// The program's database.
    both: Both,
    /// The engine's lease.
    lease: LeaseNumber,
    /// The number of the turn's attempt that is offered or claimed.
    a: u32,
    /// The Jobs that stand in the pool, each a pod at work.
    jobs: BTreeSet<AttemptRef>,
    /// The seconds of the next unit.
    seconds: u32,
}

impl Walk {
    /// Returns the seconds of a unit after every one before.
    const fn next(&mut self) -> u32 {
        self.seconds += 1;
        self.seconds
    }

    /// Drops the row of the turn's attempt, which is gone, and offers the next, as the engine is to.
    async fn goes_on(&mut self) {
        self.both.empty.kept(DROP).await.unwrap();
        self.a += 1;
        let next = order(&self.both, 1, self.a);
        let seconds = self.next();
        assert!(
            offered(
                &self.both,
                &self.both.attempts(),
                seconds,
                self.lease,
                &next
            )
            .await
        );
    }

    /// Calls `claim`, naming `names`, and returns its answer, once the engine went on from an attempt that it shows to be gone.
    async fn claims(&mut self, names: &[AttemptRef]) -> Judged {
        let seconds = self.next();
        let judged = claims(&self.both, seconds, "one", Some(names)).await;
        let judged = judged.unwrap();
        if !judged.gone.is_empty() {
            self.goes_on().await;
        }
        judged
    }

    /// Plays `happens`, in the program and in the pool.
    async fn play(&mut self, happens: Happens) {
        let names: Vec<_> = self.jobs.iter().copied().collect();
        match happens {
            Happens::Claims => {
                let judged = self.claims(&names).await;
                for attempt in judged.stopped.iter().chain(&judged.lapsed) {
                    self.jobs.remove(attempt);
                }
                let handed = judged.claimed.into_iter().chain(judged.again);
                self.jobs.extend(handed.map(|handed| handed.attempt));
            }
            Happens::ClaimsInVain => drop(self.claims(&names).await),
            Happens::Lapses => self.both.empty.kept(LAPSE).await.unwrap(),
            Happens::Returns => {
                for attempt in names {
                    let seconds = self.next();
                    let returned = returns(&self.both, seconds, "one", attempt).await;
                    self.jobs.remove(&attempt);
                    if returned.is_ok() {
                        self.goes_on().await;
                    }
                }
            }
        }
    }
}

/// The four things that happen in each order: a claim, a claim whose answer is lost, a lapse and a return.
const FOUR: [Happens; 4] = [
    Happens::Claims,
    Happens::ClaimsInVain,
    Happens::Lapses,
    Happens::Returns,
];

/// Plays each of the six orders of [`FOUR`] that the one at `first` begins, and returns how many it played and each fault that it found: a time at which two Jobs stood, and an order after which the turn's attempt was not at work within three more claims, or another was.
///
/// In each order the first attempt of a turn is offered to a pool of 2 slots, and the four happen; the runner then claims until the turn's attempt is at work, three times at most. Each time that an attempt is gone, its row is dropped and the turn's next is offered. The 24 orders are parted by what begins them, so that each test does a quarter of their work.
async fn walked(first: usize) -> (usize, Vec<String>) {
    let (both, lease) = begun(2).await;
    let mut walk = Walk {
        both,
        lease,
        a: 1,
        jobs: BTreeSet::new(),
        seconds: 1,
    };
    let mut rest = FOUR.to_vec();
    let first = rest.remove(first);
    let played = orders(&[first], &rest);
    let mut faults = Vec::new();
    for all in &played {
        walk.both.empty.kept("DELETE FROM attempts").await.unwrap();
        (walk.a, walk.jobs) = (0, BTreeSet::new());
        walk.goes_on().await;
        for happens in all {
            walk.play(*happens).await;
            if walk.jobs.len() > 1 {
                faults.push(format!("{all:?}: {:?} after {happens:?}", walk.jobs));
            }
        }
        let mut works = false;
        for _ in 0..3 {
            walk.play(Happens::Claims).await;
            works = walk.jobs == [order(&walk.both, 1, walk.a).attempt_ref()].into();
            if works {
                break;
            }
        }
        if !works {
            faults.push(format!("{all:?}: {:?} at the end", walk.jobs));
        }
    }
    walk.both.remove().await;
    (played.len(), faults)
}

/// Two attempts of a turn are never at work at once, in whatever order its pool's calls and a lapse come, where a runner's claim begins the order; and the turn's attempt is at work within three more claims.
///
/// Scenario: of the 24 orders of a claim, a claim whose answer is lost, a lapse and a return, the six that begin with the claim, of an attempt that is offered, are played, as [`walked`] says.
///
/// Expected behavior:
/// - six orders are played; after each thing that happens at most one Job stands, and after the last claim the Job of the turn's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_turn_are_never_at_work_in_an_order_that_a_claim_begins() {
    let walked = walked(0).await;

    assert_eq!(walked, (6, vec![]));
}

/// Two attempts of a turn are never at work at once, in whatever order its pool's calls and a lapse come, where a claim whose answer is lost begins the order; and the turn's attempt is at work within three more claims.
///
/// Scenario: of the 24 orders of a claim, a claim whose answer is lost, a lapse and a return, the six that begin with the claim whose answer is lost are played, as [`walked`] says.
///
/// Expected behavior:
/// - six orders are played; after each thing that happens at most one Job stands, and after the last claim the Job of the turn's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_turn_are_never_at_work_in_an_order_that_a_lost_answer_begins() {
    let walked = walked(1).await;

    assert_eq!(walked, (6, vec![]));
}

/// Two attempts of a turn are never at work at once, in whatever order its pool's calls and a lapse come, where a lapse begins the order; and the turn's attempt is at work within three more claims.
///
/// Scenario: of the 24 orders of a claim, a claim whose answer is lost, a lapse and a return, the six that begin with the lapse, which finds no claim yet, are played, as [`walked`] says.
///
/// Expected behavior:
/// - six orders are played; after each thing that happens at most one Job stands, and after the last claim the Job of the turn's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_turn_are_never_at_work_in_an_order_that_a_lapse_begins() {
    let walked = walked(2).await;

    assert_eq!(walked, (6, vec![]));
}

/// Two attempts of a turn are never at work at once, in whatever order its pool's calls and a lapse come, where a return begins the order; and the turn's attempt is at work within three more claims.
///
/// Scenario: of the 24 orders of a claim, a claim whose answer is lost, a lapse and a return, the six that begin with the return, which finds no Job yet, are played, as [`walked`] says.
///
/// Expected behavior:
/// - six orders are played; after each thing that happens at most one Job stands, and after the last claim the Job of the turn's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_turn_are_never_at_work_in_an_order_that_a_return_begins() {
    let walked = walked(3).await;

    assert_eq!(walked, (6, vec![]));
}
