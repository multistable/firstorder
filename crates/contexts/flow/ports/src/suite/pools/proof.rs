// SPDX-License-Identifier: Apache-2.0
//! The clause of how a pool proves itself: it is read by the pool's id, in no unit, with the store's time.

use flow_domain::{Pool, Proof, Slots};

use crate::Pools;
use crate::suite::Stores;
use crate::suite::given::{ORGANISATION, OTHER, at, by_token, keep, organisation, pool_id, sure};

/// How a pool proves itself is read by its id, in its own organisation alone, with the store's time, and in no unit of the caller's.
///
/// Scenario: the suite's organisation keeps the pool `main`, which an issuer proves, and the pool `spare`, which a pool token proves; another organisation keeps a pool `main` too, which another issuer proves. A unit that makes the pool `late` stands open. The store of the first is asked how each of `main`, `spare`, `late` and `none` proves itself. Then the open unit is finished, and `late` is asked after again, then the other organisation's `main` by its own store, and last the first's `main`.
///
/// Expected behavior:
/// - `main` of each organisation reads as its own was said, issuer and subject alike, and `spare` as one of a pool token;
/// - `none` reads as none, and so does `late` until its unit is kept, and as one of a pool token then, with no wait for that unit;
/// - each time read is no earlier than the one before it, and the last is later than the first.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_pools_proof_is_read_by_itself_with_the_time<S: Stores>(stores: &S) {
    let (ours, others) = (organisation(ORGANISATION), organisation(OTHER));
    let issued = |issuer: &str, subject: &str| Proof::Issued {
        issuer: issuer.to_owned(),
        subject: subject.to_owned(),
    };
    let first = issued("https://issuer.test/one", "system:serviceaccount:turns:one");
    let second = issued("https://issuer.test/two", "system:serviceaccount:turns:two");
    let main = |proof: &Proof| Pool {
        id: pool_id("main"),
        slots: Slots::default(),
        proof: proof.clone(),
    };
    keep(stores, &ours, &main(&first)).await;
    keep(stores, &ours, &by_token("spare", 1)).await;
    keep(stores, &others, &main(&second)).await;
    let pools = stores.pools();
    let unit = stores.begin(at(2, 0)).await;
    let late = by_token("late", 1);
    let unit = sure(pools.keep_pool(unit, &late).await, "keep_pool");
    let unit = sure(unit.ok_or("kept already"), "a pool to make");

    let mut proofs = Vec::new();
    let mut times = Vec::new();
    for id in ["main", "spare", "late", "none"] {
        let (proof, time) = sure(pools.proof(&pool_id(id)).await, "proof");
        proofs.push(proof);
        times.push(time);
    }
    stores.finish(unit).await;
    for (of, id) in [(&ours, "late"), (&others, "main"), (&ours, "main")] {
        let (proof, time) = sure(stores.pools_of(of).proof(&pool_id(id)).await, "proof");
        proofs.push(proof);
        times.push(time);
    }

    assert_eq!(
        proofs,
        [
            Some(first.clone()),
            Some(Proof::PoolToken),
            None,
            None,
            Some(Proof::PoolToken),
            Some(second),
            Some(first),
        ]
    );
    assert!(
        times.is_sorted() && times.first() < times.last(),
        "the store's time did not pass: {times:?}"
    );
}
