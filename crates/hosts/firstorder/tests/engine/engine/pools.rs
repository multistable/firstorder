// SPDX-License-Identifier: Apache-2.0
//! The use cases of an organisation's pools: a pool made, its runner (of a pool) registered and retired, and the organisation paused and resumed, each in a unit of the board's store that the test begins and finishes, as their caller does. A pool made for a caller who asks for it is in `making`.

mod making;

use std::sync::Mutex;

use board_ports::Store as _;
use flow_application::{
    ClaimedAttempt, KeptPool, Making, Pause, Pausing, Pool, Pools, Proof, Registering, Resuming,
    Retiring, Runner, Slots, make_pool, pause, register, resume, retire,
};
use flow_infrastructure::PostgresPools;
use flow_ports::{ClaimedOrder, Failure};
use wire::Time;
use wire::board::ActorId;
use wire::flow::{AttemptRef, RunnerId};
use wire::object::Id;

use super::{Both, at};

/// The unit that the board's store and the pools' share.
type Unit = <PostgresPools as Pools>::Unit;

/// Returns the pool `id`, with `build` slots of a build, which a pool token proves.
pub(super) fn pool(id: &str, build: u16) -> Pool {
    Pool {
        id: id.parse().unwrap(),
        slots: Slots {
            build,
            investigate: 1,
        },
        proof: Proof::PoolToken,
    }
}

/// Returns the runner (of a pool) `id`.
pub(super) fn runner(id: &str) -> Runner {
    Runner {
        id: id.parse().unwrap(),
        version: "1.2.3".parse().unwrap(),
        build: "a".parse().unwrap(),
    }
}

/// Makes `pool` in a unit at 1 s, keeps the unit where the pool is made, and returns what was made.
pub(super) async fn made(both: &Both, pool: &Pool) -> Option<KeptPool> {
    let board = both.board(1);
    let unit = board.begin().await.unwrap();
    match make_pool(&both.pools(), unit, pool).await.unwrap() {
        Making::Made(unit, made) => {
            board.finish(unit).await.unwrap();
            Some(made)
        }
        Making::Kept => None,
    }
}

/// The store of the pools that passes every call to the real one, and notes the time that each `keep_active` is given.
struct Noted {
    /// The real store.
    real: PostgresPools,
    /// The times given, in the order of the calls.
    times: Mutex<Vec<Time>>,
}

impl Pools for Noted {
    type Unit = Unit;

    async fn keep_pool(&self, unit: Unit, pool: &Pool) -> Result<Option<Unit>, Failure> {
        self.real.keep_pool(unit, pool).await
    }

    async fn has_pool(&self, unit: Unit) -> Result<(Unit, bool), Failure> {
        self.real.has_pool(unit).await
    }

    async fn lock_pool(&self, unit: Unit, id: &Id) -> Result<(Unit, Option<KeptPool>), Failure> {
        self.real.lock_pool(unit, id).await
    }

    async fn keep_active(
        &self,
        unit: Unit,
        id: &Id,
        runner: &Runner,
        at: Time,
    ) -> Result<Unit, Failure> {
        self.times.lock().unwrap().push(at);
        self.real.keep_active(unit, id, runner, at).await
    }

    async fn keep_none_active(&self, unit: Unit, id: &Id) -> Result<Unit, Failure> {
        self.real.keep_none_active(unit, id).await
    }

    async fn lock_organisation(&self, unit: Unit) -> Result<(Unit, Option<Pause>), Failure> {
        self.real.lock_organisation(unit).await
    }

    async fn share_organisation(&self, unit: Unit) -> Result<(Unit, Option<Pause>), Failure> {
        self.real.share_organisation(unit).await
    }

    async fn keep_heard(
        &self,
        unit: Unit,
        id: &Id,
        runner: &Runner,
        at: Time,
    ) -> Result<Unit, Failure> {
        self.real.keep_heard(unit, id, runner, at).await
    }

    async fn lock_claims(
        &self,
        unit: Unit,
        id: &Id,
    ) -> Result<(Unit, Vec<ClaimedAttempt>), Failure> {
        self.real.lock_claims(unit, id).await
    }

    async fn lock_offers(
        &self,
        unit: Unit,
        id: &Id,
        free: Slots,
    ) -> Result<(Unit, Vec<AttemptRef>), Failure> {
        self.real.lock_offers(unit, id, free).await
    }

    async fn keep_claim(
        &self,
        unit: Unit,
        id: &Id,
        attempt: AttemptRef,
        runner: &RunnerId,
        at: Time,
    ) -> Result<(Unit, ClaimedOrder), Failure> {
        self.real.keep_claim(unit, id, attempt, runner, at).await
    }

    async fn keep_listed(
        &self,
        unit: Unit,
        id: &Id,
        attempts: &[AttemptRef],
        at: Time,
    ) -> Result<Unit, Failure> {
        self.real.keep_listed(unit, id, attempts, at).await
    }

    async fn keep_pause(&self, unit: Unit, pause: Option<&Pause>) -> Result<Unit, Failure> {
        self.real.keep_pause(unit, pause).await
    }

    async fn could_claim(&self, id: &Id) -> Result<bool, Failure> {
        self.real.could_claim(id).await
    }
}

/// Registers the runner (of a pool) `id` with the pool `pool`, by the store `pools`, in a unit at `seconds`, keeps the unit where it is registered, and returns whether it was.
pub(super) async fn registered(
    both: &Both,
    pools: &impl Pools<Unit = Unit>,
    seconds: u32,
    pool: &str,
    id: &str,
) -> bool {
    let board = both.board(seconds);
    let unit = board.begin().await.unwrap();
    let pool = pool.parse().unwrap();
    let registering = register(&board, pools, unit, &pool, &runner(id)).await;
    match registering.unwrap() {
        Registering::Active(unit) => {
            board.finish(unit).await.unwrap();
            true
        }
        Registering::NoSuchPool => false,
    }
}

/// Retires the runner (of a pool) `id` of the pool `pool`, in a unit at `seconds`, keeps the unit where it is retired, and returns the word for what was done.
async fn retired(both: &Both, seconds: u32, pool: &str, id: &str) -> &'static str {
    let board = both.board(seconds);
    let unit = board.begin().await.unwrap();
    let (pool, id) = (pool.parse().unwrap(), runner(id).id);
    match retire(&both.pools(), unit, &pool, &id).await.unwrap() {
        Retiring::Retired(unit) => {
            board.finish(unit).await.unwrap();
            "retired"
        }
        Retiring::NotActive => "not active",
        Retiring::NoSuchPool => "no such pool",
    }
}

/// Returns the pool `id` as the store keeps it.
async fn kept(both: &Both, id: &str) -> Option<KeptPool> {
    let unit = both.board(9).begin().await.unwrap();
    let locked = both.pools().lock_pool(unit, &id.parse().unwrap()).await;
    locked.unwrap().1
}

/// A pool is made once by its id, and its maker is answered what was made; a second of the id is answered as kept already, and changes nothing.
///
/// Scenario: the pool `main` is made with 2 slots of a build; then a pool `main` with 5.
///
/// Expected behavior:
/// - the first is answered as it was given, with no active runner (of a pool), and is kept so after both;
/// - the second is answered as kept already.
#[tokio::test]
async fn a_pool_is_made_once_and_answers_what_was_made() {
    let both = Both::create().await;

    let first = made(&both, &pool("main", 2)).await;
    let second = made(&both, &pool("main", 5)).await;
    let read = kept(&both, "main").await;
    both.remove().await;

    let main = Some(KeptPool {
        pool: pool("main", 2),
        active: None,
    });
    assert_eq!((first, second), (main.clone(), None));
    assert_eq!(read, main);
}

/// The runner (of a pool) that registers last is its pool's active one, and one that names no pool of the organisation's is answered so, and keeps nothing.
///
/// Scenario: the pool `main` is made; the runner `one` registers with it at 2 s, and `two` at 3 s; `one` registers with the pool `spare`, which was not made, at 4 s. `main` is read after the first and last, and `spare` last.
///
/// Expected behavior:
/// - `one` is active, then `two`;
/// - the last call answers that there is no such pool, and there is none after it.
#[tokio::test]
async fn the_last_runner_that_registers_is_active_and_no_pool_is_no_failure() {
    let both = Both::create().await;
    let pools = both.pools();
    made(&both, &pool("main", 2)).await.unwrap();

    let first = registered(&both, &pools, 2, "main", "one").await;
    let after_first = kept(&both, "main").await.unwrap().active;
    let second = registered(&both, &pools, 3, "main", "two").await;
    let nowhere = registered(&both, &pools, 4, "spare", "one").await;
    let last = kept(&both, "main").await.unwrap().active;
    let spare = kept(&both, "spare").await;
    both.remove().await;

    assert_eq!([first, second, nowhere], [true, true, false]);
    assert_eq!(
        [after_first, last],
        [Some(runner("one").id), Some(runner("two").id)]
    );
    assert_eq!(spare, None);
}

/// A registration gives the store its unit's own time as when the runner (of a pool) was last heard, whichever time it gave before.
///
/// Scenario: the pool `main` is made; the runner `one` registers with it in a unit at 2 s, and again in a unit at 3 s, each by a store that notes the time that it is given for the pool's active runner.
///
/// Expected behavior:
/// - each registers, and the store is given 2 s, then 3 s.
#[tokio::test]
async fn a_registration_gives_the_store_its_units_own_time() {
    let both = Both::create().await;
    made(&both, &pool("main", 2)).await.unwrap();
    let noted = Noted {
        real: both.pools(),
        times: Mutex::default(),
    };

    let first = registered(&both, &noted, 2, "main", "one").await;
    let second = registered(&both, &noted, 3, "main", "one").await;
    both.remove().await;

    assert_eq!([first, second], [true, true]);
    assert_eq!(noted.times.into_inner().unwrap(), [at(2), at(3)]);
}

/// The active runner (of a pool) that retires leaves its pool with none, until one registers, itself among them; a `retire` of any other changes nothing, one that retired already among them, and one that names no pool of the organisation's is answered so.
///
/// Scenario: the pool `main` is made; the runner `one` registers with it, and then `two`. Then `one` retires, then `two`, and `two` again; `two` retires of the pool `spare`, which was not made; and `two` registers with `main` again, as where the program acts late on a call that it gave up. `main` is read after each but the one of `spare`, and `spare` last.
///
/// Expected behavior:
/// - `one` is answered as not active, and `two` is active still;
/// - `two` is retired, and the pool has none;
/// - `two` is not active when it retires again, and the pool has none still;
/// - that of `spare` answers that there is no such pool, and there is none after it;
/// - `two` is active once it registered again.
#[tokio::test]
async fn the_active_runner_that_retires_leaves_its_pool_with_none_and_another_changes_nothing() {
    let both = Both::create().await;
    let pools = both.pools();
    made(&both, &pool("main", 2)).await.unwrap();
    for (seconds, id) in [(2, "one"), (3, "two")] {
        assert!(registered(&both, &pools, seconds, "main", id).await, "{id}");
    }

    let mut seen = Vec::new();
    for (seconds, id) in [(4, "one"), (5, "two"), (6, "two")] {
        let answered = retired(&both, seconds, "main", id).await;
        seen.push((answered, kept(&both, "main").await.unwrap().active));
    }
    let nowhere = retired(&both, 7, "spare", "two").await;
    let spare = kept(&both, "spare").await;
    let again = registered(&both, &pools, 8, "main", "two").await;
    let last = kept(&both, "main").await.unwrap().active;
    both.remove().await;

    let two = Some(runner("two").id);
    assert_eq!(
        seen,
        [
            ("not active", two.clone()),
            ("retired", None),
            ("not active", None),
        ]
    );
    assert_eq!((nowhere, spare), ("no such pool", None));
    assert_eq!((again, last), (true, two));
}

/// A pause stands as it was first given, with its unit's time, until it is resumed: a second one changes nothing, and a pause is resumed once.
///
/// Scenario: the actor 1 pauses the organisation at 5 s, and the actor 2 at 6 s, for another reason; the organisation is resumed, and resumed again.
///
/// Expected behavior:
/// - the first pause is answered, by the actor 1, for their reason, since 5 s;
/// - the second is answered with the first, which stands;
/// - resumed, the first is answered; resumed again, that the organisation is not paused.
#[tokio::test]
async fn a_pause_stands_until_it_is_resumed_and_a_second_changes_nothing() {
    let both = Both::create().await;
    let pools = both.pools();
    let mut answered = Vec::new();

    for (seconds, actor, why) in [(5, 1, "The bill is being read."), (6, 2, "Another.")] {
        let board = both.board(seconds);
        let unit = board.begin().await.unwrap();
        let by = ActorId::numbered(actor);
        answered.push(match pause(&board, &pools, unit, by, why).await.unwrap() {
            Pausing::Paused(unit, pause) => {
                board.finish(unit).await.unwrap();
                ("paused", Some(pause))
            }
            Pausing::Already(pause) => ("already", Some(pause)),
        });
    }
    for seconds in [7, 8] {
        let board = both.board(seconds);
        let unit = board.begin().await.unwrap();
        answered.push(match resume(&pools, unit).await.unwrap() {
            Resuming::Resumed(unit, pause) => {
                board.finish(unit).await.unwrap();
                ("resumed", Some(pause))
            }
            Resuming::NotPaused => ("not paused", None),
        });
    }
    both.remove().await;

    let first = Some(Pause {
        since: at(5),
        by: ActorId::numbered(1),
        why: "The bill is being read.".to_owned(),
    });
    assert_eq!(
        answered,
        [
            ("paused", first.clone()),
            ("already", first.clone()),
            ("resumed", first),
            ("not paused", None),
        ]
    );
}
