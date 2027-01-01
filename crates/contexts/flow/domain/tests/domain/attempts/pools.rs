// SPDX-License-Identifier: Apache-2.0
//! Which runner (of a pool) is its pool's active one, by whose `claim`s and `return`s alone the pool's attempts are to move, as law 35 says; and whom a token that proves a pool is for, as law 127 says.

use firstorder_flow_domain::{KeptPool, Pool, Proof, Slots, pool_audience};
use wire::flow::RunnerId;

/// The audience of a pool's token names the pool's organisation and the pool, so that no two pools have one.
///
/// Scenario: the audience is asked for of the pool `main` of `acme`, of the pool `spare` of it, and of the pool `main` of `other`.
///
/// Expected behavior:
/// - each is the three words that this test writes out, and no two are alike.
#[test]
fn a_pools_audience_names_its_organisation_and_itself() {
    let said = [("acme", "main"), ("acme", "spare"), ("other", "main")]
        .map(|(org, pool)| pool_audience(&org.parse().unwrap(), &pool.parse().unwrap()));

    assert_eq!(
        said,
        [
            "firstorder:acme/pool/main",
            "firstorder:acme/pool/spare",
            "firstorder:other/pool/main",
        ]
    );
}

/// A pool tells its active runner (of a pool) from any other, and where it has none, no runner (of a pool) is.
///
/// Scenario: each of the runners `one` and `two` is asked of three pools: one whose active runner (of a pool) is `one`, one whose active one is `two`, and one that has none, as before any registered and as after the active one retired.
///
/// Expected behavior:
/// - of the first pool `one` alone is active, and of the second `two` alone;
/// - of the third neither is.
#[test]
fn a_pool_tells_its_active_runner_from_any_other() {
    let [one, two] = ["one", "two"].map(|id| id.parse::<RunnerId>().unwrap());
    let kept = |active: Option<&RunnerId>| KeptPool {
        pool: Pool {
            id: "main".parse().unwrap(),
            slots: Slots::default(),
            proof: Proof::PoolToken,
        },
        active: active.cloned(),
    };

    let told = [Some(&one), Some(&two), None].map(|active| {
        let pool = kept(active);
        [pool.is_active(&one), pool.is_active(&two)]
    });

    assert_eq!(told, [[true, false], [false, true], [false, false]]);
}
