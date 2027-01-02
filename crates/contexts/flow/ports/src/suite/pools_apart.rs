// SPDX-License-Identifier: Apache-2.0
//! The clauses of the units that keep pools: each organisation's pools and its pause are its own, a unit bound to another or to none is misused, and so is a call out of the unit's order.

use flow_domain::KeptPool;
use wire::flow::{AttemptNumber, AttemptRef};

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, a_pause, active, at, by_token, card, case, in_pool, keep, organisation,
    paused, pool_id, runner, sure, turn,
};
use crate::{Failure, NOT_THE_POOLS_ORGANISATIONS, Pools};

/// One id names a pool in each of two organisations, each with its own slots and its own active runner (of a pool), and each organisation's pause is its own.
///
/// Scenario: `acme` keeps the pool `main` with 1 slot of a build, and `beta` the pool `main` with 2; `beta` keeps the runner `theirs` as its `main`'s active one, and a pause; then `acme` keeps `ours` as its own `main`'s. Each organisation's `main` and pause are read.
///
/// Expected behavior:
/// - `acme`'s `main` has 1 slot and `ours` active, and `acme` is not paused;
/// - `beta`'s has 2 and `theirs`, and `beta` is paused.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn one_pools_id_is_kept_in_each_of_two_organisations_apart<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let (ours, theirs) = (runner("ours", "a"), runner("theirs", "a"));
    keep(stores, &acme, &by_token("main", 1)).await;
    keep(stores, &beta, &by_token("main", 2)).await;
    active(stores, &beta, "main", &theirs, at(1, 0)).await;
    let keeping = stores.pools_of(&beta);
    let unit = stores.begin_in(beta.clone(), at(1, 0)).await;
    let (unit, _) = sure(keeping.lock_organisation(unit).await, "lock_organisation");
    let unit = sure(
        keeping.keep_pause(unit, Some(&a_pause())).await,
        "keep_pause",
    );
    stores.finish(unit).await;
    active(stores, &acme, "main", &ours, at(2, 0)).await;

    let in_acme = (
        in_pool(stores, &acme, "main").await,
        paused(stores, &acme).await,
    );
    let in_beta = (
        in_pool(stores, &beta, "main").await,
        paused(stores, &beta).await,
    );

    let main = |slots, active| {
        Some(KeptPool {
            pool: by_token("main", slots),
            active: Some(active),
        })
    };
    assert_eq!(in_acme, (main(1, ours.id), None));
    assert_eq!(in_beta, (main(2, theirs.id), Some(a_pause())));
}

/// An organisation has a pool once one is kept in it, as the unit that keeps it reads too, and another organisation's is none of its.
///
/// Scenario: `beta` keeps the pool `main`. A unit of `acme` reads whether it has a pool, keeps the pool `main`, reads again, and is dropped; another reads, keeps `main`, and is kept; and a last one reads.
///
/// Expected behavior:
/// - `acme` has none before each keeps it, the first's dropped, and has one in the unit that keeps it and once that unit is kept.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_organisation_has_a_pool_once_one_is_kept_in_it<S: Stores>(stores: &S) {
    let main = by_token("main", 1);
    keep(stores, &organisation(OTHER), &main).await;
    let pools = stores.pools();

    let mut read = Vec::new();
    for dropped in [true, false] {
        let (unit, before) = sure(
            pools.has_pool(stores.begin(at(1, 0)).await).await,
            "has_pool",
        );
        let kept = sure(pools.keep_pool(unit, &main).await, "keep_pool");
        let unit = sure(kept.ok_or("kept already"), "keep_pool");
        let (unit, within) = sure(pools.has_pool(unit).await, "has_pool");
        if dropped {
            drop(unit);
        } else {
            stores.finish(unit).await;
        }
        read.push((before, within));
    }
    let (_, last) = sure(
        pools.has_pool(stores.begin(at(2, 0)).await).await,
        "has_pool",
    );

    assert_eq!((read, last), (vec![(false, true); 2], true));
}

/// A unit bound to another organisation than the store's, or to none, is misused by each call of the pools' side, by the port's one sentence for it, and keeps nothing.
///
/// Scenario: `acme` and `beta` each keep the pool `main`. `acme`'s store is handed a unit of `beta` for each of its fourteen calls, then a unit bound to none for each: to keep the pool `other`, to lock `main`, to keep its active runner (of a pool), to keep it with none, to lock the organisation's row, to share it, to keep a pause and to read whether it has a pool; and to keep that a runner (of a pool) of `main` was heard, to lock what it claimed, to read its queue (of offers), to lock its offers, to claim one and to list one. None of the units took a lock, so that nine of the calls would refuse one for its order too, were its organisation not asked first. Last, each organisation's pools `main` and `other` and its pause are read.
///
/// Expected behavior:
/// - each of the 28 calls is `Misused` of [`NOT_THE_POOLS_ORGANISATIONS`], the whole failure compared, so that a refusal for the unit's order is no answer;
/// - neither organisation has a pool `other`, an active runner (of a pool) or a pause.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_that_is_not_the_pools_organisations_is_misused<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    keep(stores, &acme, &by_token("main", 1)).await;
    keep(stores, &beta, &by_token("main", 1)).await;
    let pools = stores.pools_of(&acme);
    let (id, other, ours) = (pool_id("main"), by_token("other", 1), runner("ours", "a"));

    let (pause, time, slots) = (a_pause(), at(1, 0), other.slots);
    let attempt = AttemptRef {
        card: card(1),
        turn: turn(1),
        attempt: AttemptNumber::FIRST,
    };
    let mut met = Vec::new();
    for bound in [true, false] {
        let begun = async || {
            if bound {
                stores.begin_in(beta.clone(), time).await
            } else {
                stores.unbound().await
            }
        };
        met.push(pools.keep_pool(begun().await, &other).await.err());
        met.push(pools.lock_pool(begun().await, &id).await.err());
        let kept = pools.keep_active(begun().await, &id, &ours, time).await;
        met.push(kept.err());
        met.push(pools.keep_none_active(begun().await, &id).await.err());
        met.push(pools.lock_organisation(begun().await).await.err());
        met.push(pools.share_organisation(begun().await).await.err());
        met.push(pools.keep_pause(begun().await, Some(&pause)).await.err());
        met.push(pools.has_pool(begun().await).await.err());
        let heard = pools.keep_heard(begun().await, &id, &ours, time).await;
        met.push(heard.err());
        met.push(pools.lock_claims(begun().await, &id).await.err());
        met.push(pools.queue(begun().await, &id).await.err());
        let unit = begun().await;
        let locked = pools.lock_offers(unit, &id, slots, &[attempt]).await;
        met.push(locked.err());
        let claim = pools.keep_claim(begun().await, &id, attempt, &ours.id, time);
        met.push(claim.await.err());
        let unit = begun().await;
        met.push(pools.keep_listed(unit, &id, &[attempt], time).await.err());
    }
    let mut read = Vec::new();
    for org in [&acme, &beta] {
        read.push((
            in_pool(stores, org, "main").await,
            in_pool(stores, org, "other").await,
            paused(stores, org).await,
        ));
    }

    let refused = Some(Failure::Misused(NOT_THE_POOLS_ORGANISATIONS));
    assert_eq!(met, vec![refused; 28]);
    let main = KeptPool {
        pool: by_token("main", 1),
        active: None,
    };
    assert_eq!(read, vec![(Some(main), None, None); 2]);
}

/// A call of the pools' side out of the unit's order is `Misused`, and the order that the port states is not.
///
/// Scenario: the pools `main` and `spare` are kept. Fresh units each make one call without the lock that it needs: a runner (of a pool) kept as `main`'s active one with no pool locked, and with `spare` alone locked; one kept as that of the pool `none`, which is not kept, after its lock; `main` kept with no active one, and then `none`, in the same three ways; and a pause kept without the organisation's row. Fresh units then each take two locks out of order: `spare` then `main`, and the organisation's row, then `main`, or then a new pool. Last, one unit locks `main`, `spare` and the organisation's row, and keeps `main`'s active runner (of a pool), `spare` with none, and a pause.
///
/// Expected behavior:
/// - each call out of order is `Misused`;
/// - each call of the last unit is done.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_call_of_the_pools_out_of_order_is_misused<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    keep(stores, &ours, &by_token("main", 1)).await;
    keep(stores, &ours, &by_token("spare", 1)).await;
    let pools = stores.pools();
    let (main, spare, none) = (pool_id("main"), pool_id("spare"), pool_id("none"));
    let (one, pause) = (runner("one", "a"), a_pause());
    let begun = || stores.begin(at(1, 0));
    let with = |id| {
        let pools = &pools;
        async move { sure(pools.lock_pool(begun().await, id).await, "lock_pool").0 }
    };
    let with_row = || async {
        let locked = pools.lock_organisation(begun().await).await;
        sure(locked, "lock_organisation").0
    };

    let met = [
        pools
            .keep_active(begun().await, &main, &one, at(1, 0))
            .await
            .err(),
        pools
            .keep_active(with(&spare).await, &main, &one, at(1, 0))
            .await
            .err(),
        pools
            .keep_active(with(&none).await, &none, &one, at(1, 0))
            .await
            .err(),
        pools.keep_none_active(begun().await, &main).await.err(),
        pools
            .keep_none_active(with(&spare).await, &main)
            .await
            .err(),
        pools.keep_none_active(with(&none).await, &none).await.err(),
        pools.keep_pause(begun().await, Some(&pause)).await.err(),
        pools.lock_pool(with(&spare).await, &main).await.err(),
        pools.lock_pool(with_row().await, &main).await.err(),
        pools
            .keep_pool(with_row().await, &by_token("new", 1))
            .await
            .err(),
    ];
    let unit = with(&main).await;
    let (unit, _) = sure(pools.lock_pool(unit, &spare).await, "lock_pool");
    let (unit, _) = sure(pools.lock_organisation(unit).await, "lock_organisation");
    let unit = sure(
        pools.keep_active(unit, &main, &one, at(1, 0)).await,
        "keep_active",
    );
    let unit = sure(
        pools.keep_none_active(unit, &spare).await,
        "keep_none_active",
    );
    let unit = sure(pools.keep_pause(unit, Some(&pause)).await, "keep_pause");
    stores.finish(unit).await;

    let cases: Vec<_> = met.iter().map(|met| case(met.as_ref())).collect();
    assert_eq!(cases, [Some("Misused"); 10], "{met:?}");
}
