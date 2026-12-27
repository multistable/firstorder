// SPDX-License-Identifier: Apache-2.0
//! The use cases of an organisation's pools: a pool made, its runner (of a pool) registered, and the organisation paused and resumed, each in a unit of the board's store that the test begins and finishes, as their caller does.

use board_ports::Store as _;
use flow_application::{
    KeptPool, Making, Pause, Pausing, Pool, Pools as _, Proof, Registering, Resuming, Runner,
    Slots, make_pool, pause, register, resume,
};
use wire::board::ActorId;

use super::{Both, at};

/// Returns the pool `id`, with `build` slots of a build, which a pool token proves.
fn pool(id: &str, build: u16) -> Pool {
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
fn runner(id: &str) -> Runner {
    Runner {
        id: id.parse().unwrap(),
        version: "1.2.3".parse().unwrap(),
        build: "a".parse().unwrap(),
    }
}

/// Makes `pool` in a unit at 1 s, keeps the unit where the pool is made, and returns what was made.
async fn made(both: &Both, pool: &Pool) -> Option<KeptPool> {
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

/// Registers the runner (of a pool) `id` with the pool `pool`, in a unit at `seconds`, keeps the unit where it is registered, and returns whether it was.
async fn registered(both: &Both, seconds: u32, pool: &str, id: &str) -> bool {
    let board = both.board(seconds);
    let unit = board.begin().await.unwrap();
    let pool = pool.parse().unwrap();
    let registering = register(&board, &both.pools(), unit, &pool, &runner(id)).await;
    match registering.unwrap() {
        Registering::Active(unit) => {
            board.finish(unit).await.unwrap();
            true
        }
        Registering::NoSuchPool => false,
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
    made(&both, &pool("main", 2)).await.unwrap();

    let first = registered(&both, 2, "main", "one").await;
    let after_first = kept(&both, "main").await.unwrap().active;
    let second = registered(&both, 3, "main", "two").await;
    let nowhere = registered(&both, 4, "spare", "one").await;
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
