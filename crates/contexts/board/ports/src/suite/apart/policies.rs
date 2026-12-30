// SPDX-License-Identifier: Apache-2.0
//! The clause of an organisation's policy and of what is kept of its objects: each organisation's are its own, and so is the lock under which it keeps them.

use std::collections::BTreeMap;
use std::str::FromStr;

use wire::object::{Generation, Id};

use crate::suite::Stores;
use crate::suite::given::{OTHER, organisation, policy, sure};
use crate::{Failure, KeptObject, Store};

/// Each organisation keeps its policy, and what is kept of its objects, under a lock of its own: a unit of one that holds it keeps no unit of another from locking, keeping and reading its own.
///
/// Scenario: on one database, a unit of the store's organisation locks its policy, keeps one of the board `main` and the settings at generation 2, and holds its lock; while it holds it, a unit of `beta` locks its own policy, keeps two, each of the board `side`, and the settings at generation 3, and finishes; then the store's own unit finishes. Then each reads its last policy with its settings, and with every object of the collection `settings`.
///
/// Expected behavior:
/// - `beta`'s unit is kept while the store's own still holds its lock, where a wait for that lock would end `Busy`;
/// - the store's own unit is then kept;
/// - the store's own reads its policy 1, of `main`, and generation 2, and `beta` its policy 2, of `side`, and generation 3;
/// - of the collection, each reads its own settings and no other's.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_organisations_policy_and_objects_wait_for_its_own_lock_alone<S: Stores>(
    stores: &S,
) {
    let (ours, theirs) = (stores.store(), stores.store_of(&organisation(OTHER)));
    let (main, side) = (policy(&["main"]), policy(&["side"]));
    let settings = sure(Id::from_str("settings"), "an object's id");
    let at = |generation| KeptObject {
        generation: sure(Generation::try_from(generation), "a generation"),
        manager: None,
    };

    let unit = sure(ours.begin().await, "begin");
    let unit = sure(ours.lock_policy(unit).await, "lock_policy");
    let (unit, _) = sure(ours.keep_policy(unit, &main).await, "keep_policy");
    let holding = sure(
        ours.keep_object(unit, "settings", &settings, &at(2)).await,
        "keep_object",
    );
    let other = async {
        let unit = theirs.lock_policy(theirs.begin().await?).await?;
        let (unit, _) = theirs.keep_policy(unit, &side).await?;
        let (unit, _) = theirs.keep_policy(unit, &side).await?;
        let unit = theirs
            .keep_object(unit, "settings", &settings, &at(3))
            .await?;
        theirs.finish(unit).await
    }
    .await;
    let held = ours.finish(holding).await;
    let (mut read, mut collections) = (Vec::new(), Vec::new());
    for store in [&ours, &theirs] {
        let unit = sure(store.begin().await, "begin");
        let (unit, kept) = sure(
            store.policy_and_object(unit, "settings", &settings).await,
            "policy_and_object",
        );
        read.push(kept.map(|kept| {
            let policy = kept.policy;
            (policy.number.get().get(), policy.files, kept.object)
        }));
        let (_, all) = sure(
            store.policy_and_objects(unit, "settings").await,
            "policy_and_objects",
        );
        collections.push(all.map(|all| all.objects));
    }

    assert_eq!(other, Ok::<(), Failure>(()));
    assert_eq!(held, Ok(()));
    assert_eq!(read, [Some((1, main, at(2))), Some((2, side, at(3)))]);
    assert_eq!(
        collections,
        [2, 3].map(|generation| Some(BTreeMap::from([(settings.clone(), at(generation))])))
    );
}
