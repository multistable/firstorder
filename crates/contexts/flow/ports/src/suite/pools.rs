// SPDX-License-Identifier: Apache-2.0
//! The clauses of an organisation's pools and of its pause: a pool is kept once by its id, its active runner (of a pool) is the last kept, or none once it is kept with none, a pause stands until it is resumed, and a second unit waits for the first's lock. The clause of how a pool proves itself is in `proof`, and those of its queue (of offers) are in `queue`.

pub(super) mod proof;
pub(super) mod queue;

use std::future::Future;

use flow_domain::{KeptPool, Pause, Pool, Proof, Slots};

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, a_pause, active, at, by_token, in_pool, keep, organisation, paused, pool_id,
    runner, seq, sure,
};
use crate::{Pools, Store};

/// A pool is kept once by its id, as its maker said it, and a later one of the id changes nothing; a unit dropped keeps none.
///
/// Scenario: a unit keeps the pool `main`, with 4 slots of a build and 2 of an investigation, which an issuer proves, and another the pool `spare`, with 65535 and none, which a pool token proves. A unit at 2 s is asked to keep another pool `main`, with 1 and none, which a pool token proves. A unit at 3 s keeps the pool `dropped`, and is dropped. Last, each of the three is locked and read.
///
/// Expected behavior:
/// - the first two are kept, and the second `main` is answered as none;
/// - `main` and `spare` read as they were first said, each with no active runner (of a pool);
/// - there is no pool `dropped`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_pool_is_kept_once_by_its_id<S: Stores>(stores: &S) {
    let pools = stores.pools();
    let main = Pool {
        id: pool_id("main"),
        slots: Slots {
            build: 4,
            investigate: 2,
        },
        proof: Proof::Issued {
            issuer: "https://issuer.test/cluster".to_owned(),
            subject: "system:serviceaccount:turns:runner".to_owned(),
        },
    };
    let spare = by_token("spare", u16::MAX);
    let ours = organisation(ORGANISATION);
    keep(stores, &ours, &main).await;
    keep(stores, &ours, &spare).await;

    let unit = stores.begin(at(2, 0)).await;
    let again = by_token("main", 1);
    let again = sure(pools.keep_pool(unit, &again).await, "keep_pool").is_some();
    let unit = stores.begin(at(3, 0)).await;
    let dropped = by_token("dropped", 1);
    drop(sure(pools.keep_pool(unit, &dropped).await, "keep_pool"));
    let mut read = Vec::new();
    for id in ["main", "spare", "dropped"] {
        read.push(in_pool(stores, &ours, id).await);
    }

    let kept = |pool: Pool| Some(KeptPool { pool, active: None });
    assert!(!again, "a second pool of the id `main` was kept");
    assert_eq!(read, [kept(main), kept(spare), None]);
}

/// The runner (of a pool) kept last is its pool's active one, whichever was before it, one that was active before among them, and no other pool's.
///
/// Scenario: the pools `main` and `spare` are kept. The runner `one` is kept as `main`'s active one at 1 s, then `two` at 2 s, then `one` again, of another build, at 3 s. A unit at 4 s keeps `two`, and is dropped. `main` is read after each, and `spare` last.
///
/// Expected behavior:
/// - `main`'s active runner (of a pool) is `one`, then `two`, then `one`, and `one` still after the unit dropped;
/// - `spare` has none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_runner_kept_last_is_its_pools_active_one<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let pools = stores.pools();
    keep(stores, &ours, &by_token("main", 1)).await;
    keep(stores, &ours, &by_token("spare", 1)).await;

    let mut read = Vec::new();
    for (id, build, seconds) in [("one", "a", 1), ("two", "a", 2), ("one", "b", 3)] {
        active(stores, &ours, "main", &runner(id, build), at(seconds, 0)).await;
        read.push(in_pool(stores, &ours, "main").await);
    }
    let main = pool_id("main");
    let unit = stores.begin(at(4, 0)).await;
    let (unit, _) = sure(pools.lock_pool(unit, &main).await, "lock_pool");
    let two = runner("two", "a");
    let kept = pools.keep_active(unit, &main, &two, at(4, 0)).await;
    drop(sure(kept, "keep_active"));
    read.push(in_pool(stores, &ours, "main").await);
    let spare = in_pool(stores, &ours, "spare").await;

    let of = |id: &str| {
        Some(KeptPool {
            pool: by_token("main", 1),
            active: Some(runner(id, "a").id),
        })
    };
    assert_eq!(read, [of("one"), of("two"), of("one"), of("one")]);
    let none = Some(KeptPool {
        pool: by_token("spare", 1),
        active: None,
    });
    assert_eq!(spare, none);
}

/// A pool kept with no active runner (of a pool) has none until one is kept, one that was active before among them, and no other pool's changes; and a unit dropped changes nothing.
///
/// Scenario: the pools `main` and `spare` are kept, each with the runner `one` as its active one at 1 s. A unit at 2 s keeps `main` with none, and is dropped; units at 3 s and 4 s each keep it with none; then `one` is kept as `main`'s active one again, at 5 s. `main` is read after each, and `spare` last.
///
/// Expected behavior:
/// - `main`'s active runner (of a pool) is `one` still after the unit dropped, then none, twice, then `one`;
/// - `spare`'s is `one`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_pool_kept_with_none_active_has_none_until_one_is_kept<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let pools = stores.pools();
    let (main, one) = (pool_id("main"), runner("one", "a"));
    for id in ["main", "spare"] {
        keep(stores, &ours, &by_token(id, 1)).await;
        active(stores, &ours, id, &one, at(1, 0)).await;
    }

    let mut read = Vec::new();
    for (seconds, dropped) in [(2, true), (3, false), (4, false)] {
        let unit = stores.begin(at(seconds, 0)).await;
        let (unit, _) = sure(pools.lock_pool(unit, &main).await, "lock_pool");
        let kept = pools.keep_none_active(unit, &main).await;
        let unit = sure(kept, "keep_none_active");
        if dropped {
            drop(unit);
        } else {
            stores.finish(unit).await;
        }
        read.push(in_pool(stores, &ours, "main").await);
    }
    active(stores, &ours, "main", &one, at(5, 0)).await;
    read.push(in_pool(stores, &ours, "main").await);
    let spare = in_pool(stores, &ours, "spare").await;

    let with = |id: &str, active: Option<&str>| {
        Some(KeptPool {
            pool: by_token(id, 1),
            active: active.map(|id| runner(id, "a").id),
        })
    };
    let (some, none) = (with("main", Some("one")), with("main", None));
    assert_eq!(read, [some.clone(), none.clone(), none, some]);
    assert_eq!(spare, with("spare", Some("one")));
}

/// A pause is kept whole, who, why, since when to the microsecond and by which line, until it is resumed, in an organisation that has no pool as in one that has; one that gives no reason says none; and a unit dropped changes none.
///
/// Scenario: the organisation's row is locked where no pool was kept. A unit at 1 s keeps a pause since 1 s and 7 µs, and a unit at 2 s, dropped, resumes the organisation. The pool `main` is kept. A unit at 3 s resumes the organisation, and one at 4 s keeps a pause with no reason, whose line is numbered 43. The pause is read after each.
///
/// Expected behavior:
/// - none stands at first;
/// - the pause reads as it was kept, after the unit dropped and after the pool too;
/// - none stands once the organisation is resumed;
/// - the second pause reads as it was kept, with no reason.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_pause_is_kept_whole_until_it_is_resumed<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let pools = stores.pools();
    let pause = a_pause();

    let mut read = vec![paused(stores, &ours).await];
    let unit = stores.begin(at(1, 7)).await;
    let (unit, _) = sure(pools.lock_organisation(unit).await, "lock_organisation");
    let unit = sure(pools.keep_pause(unit, Some(&pause)).await, "keep_pause");
    stores.finish(unit).await;
    read.push(paused(stores, &ours).await);
    let unit = stores.begin(at(2, 0)).await;
    let (unit, _) = sure(pools.lock_organisation(unit).await, "lock_organisation");
    drop(sure(pools.keep_pause(unit, None).await, "keep_pause"));
    read.push(paused(stores, &ours).await);
    keep(stores, &ours, &by_token("main", 1)).await;
    read.push(paused(stores, &ours).await);
    let unit = stores.begin(at(3, 0)).await;
    let (unit, _) = sure(pools.lock_organisation(unit).await, "lock_organisation");
    stores
        .finish(sure(pools.keep_pause(unit, None).await, "keep_pause"))
        .await;
    read.push(paused(stores, &ours).await);
    let silent = Pause {
        since: at(4, 0),
        why: None,
        line: seq(43),
        ..pause.clone()
    };
    let unit = stores.begin(at(4, 0)).await;
    let (unit, _) = sure(pools.lock_organisation(unit).await, "lock_organisation");
    let unit = sure(pools.keep_pause(unit, Some(&silent)).await, "keep_pause");
    stores.finish(unit).await;
    read.push(paused(stores, &ours).await);

    let stands = Some(pause);
    let (again, once_more) = (stands.clone(), stands.clone());
    let expected = [None, stands, again, once_more, None, Some(silent)];
    assert_eq!(read, expected);
}

/// A unit that locks a pool, or the organisation's row, that another holds waits until the other ends, though the other has changed nothing of it yet, then reads what it kept; and of two units that make a pool of one id at once, the second waits for the first, and makes none.
///
/// Scenario: a unit at 1 s keeps the pool `main` and does not end; a unit at 2 s is asked to keep a pool `main`, and the first is kept once it waits. A unit at 3 s locks `main`, and changes nothing; a unit at 4 s locks `main`, and once it waits, the first keeps the runner `one` as the active one, and is kept. A unit at 5 s locks the organisation's row, which stands since `main` was made, and changes nothing; a unit at 6 s locks it, and once it waits, the first keeps a pause, and is kept.
///
/// Expected behavior:
/// - each second unit waits, which the store's tests see: the last two for the first's lock alone, since it has written nothing that a second unit could wait for;
/// - the second `main` is answered as none, the lock of the pool reads `one` as active, and that of the organisation's row the pause.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_second_unit_waits_for_the_pools_locks<S: Stores>(stores: &S) {
    let (pools, other) = (stores.pools(), stores.pools());
    let (id, main) = (pool_id("main"), by_token("main", 1));
    let making = stores.begin(at(1, 0)).await;
    let making = sure(pools.keep_pool(making, &main).await, "keep_pool");
    let second = stores.begin(at(2, 0)).await;
    let made = freed(stores, other.keep_pool(second, &main), async {
        sure(making.ok_or("kept already"), "main")
    });
    let made = sure(made.await, "keep_pool").is_some();

    let unit = stores.begin(at(3, 0)).await;
    let (unit, _) = sure(pools.lock_pool(unit, &id).await, "lock_pool");
    let one = runner("one", "a");
    let registering = async {
        let kept = pools.keep_active(unit, &id, &one, at(3, 0)).await;
        sure(kept, "keep_active")
    };
    let second = stores.begin(at(4, 0)).await;
    let locked = freed(stores, other.lock_pool(second, &id), registering).await;
    let (unit, pool) = sure(locked, "lock_pool");
    drop(unit);

    let unit = stores.begin(at(5, 0)).await;
    let (unit, _) = sure(pools.lock_organisation(unit).await, "lock_organisation");
    let pause = a_pause();
    let pausing = async { sure(pools.keep_pause(unit, Some(&pause)).await, "keep_pause") };
    let second = stores.begin(at(6, 0)).await;
    let locked = freed(stores, other.lock_organisation(second), pausing).await;
    let (_, standing) = sure(locked, "lock_organisation");

    assert!(!made, "a second pool of the id `main` was kept");
    let read = pool.map(|kept| (kept.pool, kept.active));
    assert_eq!(read, Some((main, Some(one.id))));
    assert_eq!(standing, Some(pause));
}

/// Runs `call`, whose unit waits for a lock that another holds, lets `holding` write what the other has left to write once it waits, keeps the unit that `holding` gives back, and returns what `call` answered.
async fn freed<S: Stores, C: Future, H: Future<Output = <S::Store as Store>::Unit>>(
    stores: &S,
    call: C,
    holding: H,
) -> C::Output {
    let (answered, ()) = stores
        .both(call, async {
            stores.waiting().await;
            stores.finish(holding.await).await;
        })
        .await;
    answered
}
