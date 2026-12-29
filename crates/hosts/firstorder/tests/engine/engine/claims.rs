// SPDX-License-Identifier: Apache-2.0
//! The use cases of a pool's `claim` and `return`, each in a unit of the board's store that the test begins and finishes, as those that answer a pool's calls whole do, which `answered` holds, over attempts that the engine's use cases offer and stop. No use case lapses a claim or drops the row of an attempt that is gone yet: a test does both by hand.

mod answered;
mod meeting;
mod walk;

use board_ports::Store as _;
use flow_application::{
    Attempts as _, ClaimedAttempt, Claiming, GoneAttempt, Judged, LeaseNumber, Offering,
    Pools as _, Returning, Runner, Store as _, claim, offer, return_attempt, stop,
};
use pg::{TestDatabase, Timeouts};
use wire::Sample;
use wire::access::Kind;
use wire::flow::{AttemptRef, Loss, ReturnedLoss, WorkOrder};

use super::pools::{made, pool, registered, runner};
use super::{Both, card};

/// The pool that every order here is for, with the runner `one`.
const POOL: &str = "main";

/// Lapses every claim.
const LAPSE: &str = "UPDATE attempts SET lapsed_at = heard_at WHERE runner IS NOT NULL";

/// Drops the row of every attempt that a pool claimed, as the engine is to once it is gone.
const DROP: &str = "DELETE FROM attempts WHERE runner IS NOT NULL";

/// Reads the row of the one runner (of a pool) and that of the one attempt, and fails, with what it read as the failure's words, since the host's tests name no driver that could read a row: the runner's version and build, the second at which it was last heard, and the one at which the attempt's claim was, or `-` where it has none.
const HEARD: &str = "DO $$ BEGIN
    RAISE EXCEPTION '%', (
        SELECT concat_ws(' ', runners.version, runners.build,
            extract(epoch FROM runners.heard_at - timestamptz '2027-01-01 00:00:00+00')::int,
            coalesce(extract(epoch FROM attempts.heard_at - timestamptz '2027-01-01 00:00:00+00')::int::text, '-'))
        FROM runners, attempts
    );
END $$";

/// Returns the work order of the attempt `a` of the turn 1 of the card `n`, a build for the pool `main`.
fn order(both: &Both, n: u32, a: u32) -> WorkOrder {
    let mut order = WorkOrder::samples().swap_remove(0);
    order.org = both.organisation.clone();
    order.card = card(n);
    order.kind = Kind::Build.into();
    order.pool = POOL.parse().unwrap();
    for _ in 1..a {
        order.attempt = order.attempt.next();
    }
    order
}

/// Returns the attempt that `order` names.
fn named(order: &WorkOrder) -> AttemptRef {
    AttemptRef {
        card: order.card,
        turn: order.turn,
        attempt: order.attempt,
    }
}

/// Begins as [`begun_with`] does, on a database whose units wait for a lock and sit idle as every test's do.
async fn begun(slots: u16) -> (Both, LeaseNumber) {
    begun_with(TestDatabase::TIMEOUTS, slots).await
}

/// Makes the program's database, whose units wait for a lock and sit idle as `timeouts` say, with the pool `main` of `slots` slots of a build and its active runner `one`, and a lease of the engine's, and returns them.
async fn begun_with(timeouts: Timeouts, slots: u16) -> (Both, LeaseNumber) {
    let both = Both::create_with(timeouts).await;
    let lease = both.hold(0, None).await.unwrap().number;
    made(&both, &pool(POOL, slots)).await.unwrap();
    assert!(registered(&both, &both.pools(), 1, POOL, "one").await);
    (both, lease)
}

/// Offers `order`'s attempt in a unit at `seconds`, as the engine is to, keeps the unit where it is offered, and returns whether it was.
async fn offered(both: &Both, seconds: u32, lease: LeaseNumber, order: &WorkOrder) -> bool {
    let (board, attempts) = (both.board(seconds), both.attempts());
    let unit = both.locked(seconds, &[order.card]).await;
    let (unit, _) = attempts.lock_attempts(unit, order.card).await.unwrap();
    let unit = both.flow().fence(unit, lease).await.unwrap();
    match offer(&board, &attempts, unit, order).await.unwrap() {
        Offering::Offered(unit) => {
            board.finish(unit).await.unwrap();
            true
        }
        Offering::Stands => false,
    }
}

/// Stops the one attempt of the card `n` in a unit at `seconds`, as the engine is to, and keeps the unit.
async fn stopped(both: &Both, seconds: u32, lease: LeaseNumber, n: u32) {
    let (board, attempts) = (both.board(seconds), both.attempts());
    let unit = both.locked(seconds, &[card(n)]).await;
    let (unit, kept) = attempts.lock_attempts(unit, card(n)).await.unwrap();
    let unit = both.flow().fence(unit, lease).await.unwrap();
    let after = stop(&board, &attempts, unit, &kept[0]).await.unwrap();
    let (flow_application::AfterStop::Withdrawn(unit)
    | flow_application::AfterStop::Leaving(unit, _)) = after;
    board.finish(unit).await.unwrap();
}

/// Calls `claim` as the runner `id`, as [`calls`] does.
async fn claims(
    both: &Both,
    seconds: u32,
    id: &str,
    names: Option<&[AttemptRef]>,
) -> Result<Judged, &'static str> {
    calls(both, seconds, &runner(id), names).await
}

/// Calls `claim` as `by` in a unit at `seconds`, which names `names`, keeps the unit where the call was judged, and returns its answer; or the word for why it was not.
async fn calls(
    both: &Both,
    seconds: u32,
    by: &Runner,
    names: Option<&[AttemptRef]>,
) -> Result<Judged, &'static str> {
    let board = both.board(seconds);
    let unit = board.begin().await.unwrap();
    let main = POOL.parse().unwrap();
    match claim(&board, &both.pools(), unit, &main, by, names)
        .await
        .unwrap()
    {
        Claiming::Judged(unit, judged) => {
            board.finish(unit).await.unwrap();
            Ok(judged)
        }
        Claiming::NotActive => Err("not active"),
        Claiming::NoSuchPool => Err("no such pool"),
    }
}

/// Calls `return` as the runner `id` in a unit at `seconds`, of `attempt`, crashed, keeps the unit where the attempt is gone, and returns that; or the word for why it is not.
async fn returns(
    both: &Both,
    seconds: u32,
    id: &str,
    attempt: AttemptRef,
) -> Result<GoneAttempt, &'static str> {
    let board = both.board(seconds);
    let unit = board.begin().await.unwrap();
    let (main, by, how) = (POOL.parse().unwrap(), runner(id).id, ReturnedLoss::Crashed);
    match return_attempt(&board, &both.pools(), unit, &main, &by, attempt, how)
        .await
        .unwrap()
    {
        Returning::Gone(unit, gone) => {
            board.finish(unit).await.unwrap();
            Ok(gone)
        }
        Returning::NotClaimed => Err("not claimed"),
        Returning::NotActive => Err("not active"),
        Returning::NoSuchPool => Err("no such pool"),
    }
}

/// Returns what the pool `main` claimed, as the store keeps it, once the unit that locked it to read it has ended.
async fn held(both: &Both) -> Vec<ClaimedAttempt> {
    let (board, pools, main) = (both.board(9), both.pools(), POOL.parse().unwrap());
    let unit = board.begin().await.unwrap();
    let (unit, _) = pools.lock_pool(unit, &main).await.unwrap();
    let (unit, claims) = pools.lock_claims(unit, &main).await.unwrap();
    board.finish(unit).await.unwrap();
    claims
}

/// Returns what [`HEARD`] reads.
async fn heard(both: &Both) -> String {
    let Err(pg::Failure::Reported { code: _, words }) = both.empty.kept(HEARD).await else {
        panic!("the two rows were not read");
    };
    words
}

/// Returns the attempts that `judged` hands out, by those claimed and those handed again, each with its order as this program reads it, which names the attempt.
fn handed(judged: &Judged) -> [Vec<AttemptRef>; 2] {
    [&judged.claimed, &judged.again].map(|all| {
        let each = all.iter().map(|handed| {
            assert_eq!(named(&handed.order.read().unwrap()), handed.attempt);
            handed.attempt
        });
        each.collect()
    })
}

/// Returns that `attempt` is gone, taken as `how` says.
const fn gone(attempt: AttemptRef, how: Loss) -> GoneAttempt {
    GoneAttempt {
        attempt,
        how: Some(how),
    }
}

/// The calls of a runner (of a pool) that is not its pool's active one claim and return nothing, and every attempt stays as it was; those of the active one are acted on, whichever runner (of a pool) claimed the attempt.
///
/// Scenario: two attempts are offered to a pool of 1 slot, and the runner `one` claims the first. The runner `two` registers. `one` then claims, naming the first, and returns it; `two` claims, naming it, and returns it. `one` claims for the pool `main` of another organisation, which has none, and returns the attempt there. What the pool claimed is read before `one`'s two calls and after.
///
/// Expected behavior:
/// - `one`'s two calls are answered as not active, and what the pool claimed is as it was, not listed;
/// - `two`'s claim lists the attempt, and its return finds it gone, crashed;
/// - where there is no such pool, each call says so.
#[tokio::test]
async fn a_runner_that_is_not_active_claims_and_returns_nothing() {
    let (mut both, lease) = begun(1).await;
    let [first, second] = [1, 2].map(|n| order(&both, n, 1));
    assert!(offered(&both, 2, lease, &first).await);
    assert!(offered(&both, 3, lease, &second).await);
    let judged = claims(&both, 4, "one", Some(&[])).await.unwrap();
    assert!(registered(&both, &both.pools(), 5, POOL, "two").await);
    let names = [named(&first)];

    let before = held(&both).await;
    let mut ones = vec![claims(&both, 6, "one", Some(&names)).await.err()];
    ones.push(returns(&both, 7, "one", names[0]).await.err());
    let after = held(&both).await;
    let listed = claims(&both, 8, "two", Some(&names)).await;
    let listing = held(&both).await[0].listing;
    let crashed = returns(&both, 9, "two", names[0]).await;
    both.within("beta");
    let mut nowhere = vec![claims(&both, 10, "one", Some(&names)).await.err()];
    nowhere.push(returns(&both, 11, "one", names[0]).await.err());
    both.remove().await;

    assert_eq!(handed(&judged), [names.to_vec(), vec![]]);
    assert_eq!(ones, [Some("not active"); 2]);
    assert_eq!(before.len(), 1);
    assert_eq!(after, before);
    assert_eq!(listed, Ok(Judged::default()));
    assert_eq!(listing, flow_domain::Listing::Listed);
    assert_eq!(crashed, Ok(gone(names[0], Loss::Crashed)));
    assert_eq!(nowhere, [Some("no such pool"); 2]);
}

/// A claim whose answer was lost is handed out again, with the same order, by a call that names every attempt that the pool holds, and not it; one that a call named is not, and is gone once a call leaves it out. A call that names nothing moves none of this, and what became of one card's attempt is none of another's, though their numbers are the same.
///
/// Scenario: the attempts of two cards' first turns are offered to a pool of 2 slots, and a claim takes both. A call names nothing, since the pool could not be read; one says that the pool holds none; one names the first card's; one leaves both out, twice.
///
/// Expected behavior:
/// - the first call is handed both, claimed; the second, nothing; the third, both again, with their orders;
/// - the fourth lists the first card's, and is handed the second's again;
/// - the fifth and the sixth each find the first card's gone, vanished, and hand the second's again.
#[tokio::test]
async fn a_claim_that_never_reached_its_pool_is_handed_again_until_a_call_names_it() {
    let (both, lease) = begun(2).await;
    let [first, second] = [1, 2].map(|n| order(&both, n, 1));
    assert!(offered(&both, 2, lease, &first).await);
    assert!(offered(&both, 3, lease, &second).await);
    let (one, two) = (named(&first), named(&second));

    let mut answered = Vec::new();
    for (seconds, names) in [
        (4, Some([].as_slice())),
        (5, None),
        (6, Some(&[])),
        (7, Some(&[one])),
        (8, Some(&[])),
        (9, Some(&[])),
    ] {
        let judged = claims(&both, seconds, "one", names).await.unwrap();
        answered.push((handed(&judged), judged.gone));
    }
    both.remove().await;

    let vanished = vec![gone(one, Loss::Vanished)];
    assert_eq!(
        answered,
        [
            ([vec![one, two], vec![]], vec![]),
            ([vec![], vec![]], vec![]),
            ([vec![], vec![one, two]], vec![]),
            ([vec![], vec![two]], vec![]),
            ([vec![], vec![two]], vanished.clone()),
            ([vec![], vec![two]], vanished),
        ]
    );
}

/// A runner (of a pool) is heard at each of its claims, one that names nothing among them, with the release and the build that it says then, and not at a return; a claim is heard of when it is claimed, handed out again, listed or returned, and not at a call that names nothing.
///
/// Scenario: the runner `one`, which registered at 1 s with the version 1.2.3 and the build `a`, calls with 1.2.4 and `b` from then on. An attempt is offered to its pool of 1 slot. A call claims it at 3 s; one names nothing at 4 s, since the pool could not be read; one says that the pool holds none at 5 s, and is handed it again; one names it at 6 s; and it is returned at 7 s. The runner's row and the attempt's are read before the first call and after each.
///
/// Expected behavior:
/// - the runner's row says 1.2.3, `a` and 1 s before the first call, and 1.2.4, `b` and the call's own second after each claim; the return leaves it at 6 s;
/// - the attempt's says no time before it is claimed, then 3 s, still 3 s after the call that names nothing, and then 5 s, 6 s and 7 s.
#[tokio::test]
async fn a_runner_is_heard_at_each_claim_and_a_claim_where_it_is_handed_listed_or_returned() {
    let (both, lease) = begun(1).await;
    let first = order(&both, 1, 1);
    assert!(offered(&both, 2, lease, &first).await);
    let one = named(&first);
    let newer = Runner {
        version: "1.2.4".parse().unwrap(),
        build: "b".parse().unwrap(),
        ..runner("one")
    };

    let mut read = vec![heard(&both).await];
    for (seconds, names) in [
        (3, Some([].as_slice())),
        (4, None),
        (5, Some(&[])),
        (6, Some(&[one])),
    ] {
        calls(&both, seconds, &newer, names).await.unwrap();
        read.push(heard(&both).await);
    }
    returns(&both, 7, "one", one).await.unwrap();
    read.push(heard(&both).await);
    both.remove().await;

    assert_eq!(
        read,
        [
            "1.2.3 a 1 -",
            "1.2.4 b 3 3",
            "1.2.4 b 4 3",
            "1.2.4 b 5 5",
            "1.2.4 b 6 6",
            "1.2.4 b 6 7",
        ]
    );
}

/// A turn's next attempt is offered only once the row of the one before is dropped, whatever became of it; and a pool's slot is free only then.
///
/// Scenario: an attempt is offered to a pool of 1 slot, and one of another card after it. It is claimed, then listed, then stopped, then its claim lapses, and then it is returned; before the claim, and after each, a unit is asked to offer the turn's next attempt, and after each but the claim a call asks for claims. Then its row is dropped, the next is offered, and a call that says that the pool holds none asks again.
///
/// Expected behavior:
/// - the next is refused while the row stands, six times, and each call after the claim is handed nothing;
/// - once the row is dropped, the next is offered, and the call is handed the other card's, which was offered first.
#[tokio::test]
async fn a_turns_next_attempt_waits_until_the_row_of_the_one_before_is_dropped() {
    let (both, lease) = begun(1).await;
    let [first, next, other] = [(1, 1), (1, 2), (2, 1)].map(|(n, a)| order(&both, n, a));
    assert!(offered(&both, 2, lease, &first).await);
    assert!(offered(&both, 3, lease, &other).await);
    let names = [named(&first)];

    let mut offers = vec![offered(&both, 4, lease, &next).await];
    let judged = claims(&both, 5, "one", Some(&[])).await.unwrap();
    offers.push(offered(&both, 6, lease, &next).await);
    let mut taken = vec![claims(&both, 7, "one", Some(&names)).await.unwrap()];
    offers.push(offered(&both, 8, lease, &next).await);
    stopped(&both, 9, lease, 1).await;
    offers.push(offered(&both, 10, lease, &next).await);
    taken.push(claims(&both, 11, "one", Some(&names)).await.unwrap());
    both.empty.kept(LAPSE).await.unwrap();
    offers.push(offered(&both, 12, lease, &next).await);
    taken.push(claims(&both, 13, "one", Some(&names)).await.unwrap());
    returns(&both, 14, "one", names[0]).await.unwrap();
    offers.push(offered(&both, 15, lease, &next).await);
    taken.push(claims(&both, 16, "one", Some(&[])).await.unwrap());
    both.empty.kept(DROP).await.unwrap();
    let at_last = offered(&both, 17, lease, &next).await;
    let last = claims(&both, 18, "one", Some(&[])).await.unwrap();
    both.remove().await;

    assert_eq!(handed(&judged), [names.to_vec(), vec![]]);
    assert_eq!(offers, [false; 6]);
    for judged in &taken {
        assert_eq!(handed(judged), [vec![], vec![]]);
    }
    assert!(at_last, "the turn's next attempt was refused");
    assert_eq!(handed(&last), [vec![named(&other)], vec![]]);
}

/// A return keeps the attempt as one that reached its pool, so that a claim right after it is handed nothing again; and a return of an attempt that the pool has not claimed changes nothing.
///
/// Scenario: an attempt is offered to a pool of 1 slot, and returned before it is claimed. It is claimed, and returned with no call that listed it; a call says that the pool holds none; and it is returned again. Its row is dropped, and it is returned once more.
///
/// Expected behavior:
/// - the first return and the last are answered as of an attempt that is not claimed, and the first leaves the offer to be claimed;
/// - each other finds it gone, crashed;
/// - the call between them is handed nothing, and finds it gone, vanished.
#[tokio::test]
async fn a_claim_right_after_a_return_is_handed_nothing_again() {
    let (both, lease) = begun(1).await;
    let first = order(&both, 1, 1);
    assert!(offered(&both, 2, lease, &first).await);
    let one = named(&first);

    let mut returned = vec![returns(&both, 3, "one", one).await];
    let judged = claims(&both, 4, "one", Some(&[])).await.unwrap();
    returned.push(returns(&both, 5, "one", one).await);
    let after = claims(&both, 6, "one", Some(&[])).await.unwrap();
    returned.push(returns(&both, 7, "one", one).await);
    both.empty.kept(DROP).await.unwrap();
    returned.push(returns(&both, 8, "one", one).await);
    both.remove().await;

    let crashed = Ok(gone(one, Loss::Crashed));
    assert_eq!(handed(&judged), [vec![one], vec![]]);
    assert_eq!(
        returned,
        [Err("not claimed"), crashed, crashed, Err("not claimed")]
    );
    assert_eq!(
        after,
        Judged {
            gone: vec![gone(one, Loss::Vanished)],
            ..Judged::default()
        }
    );
}
