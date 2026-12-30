// SPDX-License-Identifier: Apache-2.0
//! The clauses of what the store keeps of an object beside the policy: that it is kept anew by each write, under its collection and its id alone, that it is read with the policy of the same moment, and that a collection's are read together.

use std::collections::BTreeMap;
use std::str::FromStr;

use serde_json::Value;
use wire::Open;
use wire::object::{Generation, Id, ManagedBy, Manager, ManagerId};

use crate::suite::Stores;
use crate::suite::given::{kept_policy, policy, sure};
use crate::{Failure, KeptObject, Store};

/// The collection of the object that the clauses keep.
const SETTINGS: &str = "settings";

/// What the store keeps of an object is read with the last policy, by its collection and its id: the first generation and no manager where it keeps nothing, and else what the last unit that finished kept of it, a manager that a newer program wrote among it.
///
/// Scenario: the object `settings` of the collection `settings` is read before any policy, and after a first. One unit keeps a second policy and the object at generation 2, managed by the Terraform workspace `infra`; another the object at generation 3, managed by hand; another at generation 4, by a manager of the kind `pulumi`, which this program does not know; and one at generation 9 is dropped. The object is read after each. Then `other` of `settings`, and `settings` of the collection `boards`, are read; one unit keeps the first at generation 5 and the second at 6; and the three are read.
///
/// Expected behavior:
/// - no policy and no object is read before the first policy;
/// - with the first, the object is at generation 1 with no manager;
/// - after each unit that finished, it is as that unit kept it, with the policy 2;
/// - the dropped unit changes nothing;
/// - each of the two others is at generation 1 with no manager before the unit that keeps them;
/// - after it, each of the three is at its own generation, 4, 5 and 6, the first's manager as it was.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_object_is_read_as_the_last_unit_kept_it_with_the_last_policy<S: Stores>(
    stores: &S,
) {
    let store = stores.store();
    let (settings, other) = (id("settings"), id("other"));
    let managed = |generation, manager| KeptObject {
        generation: self::generation(generation),
        manager: Some(ManagedBy {
            manager,
            id: sure(ManagerId::from_str("infra"), "a manager's id"),
        }),
    };
    let by_terraform = managed(2, Open::Known(Manager::Terraform));
    let unmanaged = |n| KeptObject {
        generation: generation(n),
        manager: None,
    };
    let by_hand = unmanaged(3);
    let by_a_newer = managed(4, Open::Unknown(Value::from("pulumi")));

    let before = read(&store, SETTINGS, &settings).await;
    kept_policy(&store, &policy(&["main"])).await;
    let unwritten = read(&store, SETTINGS, &settings).await;
    let unit = sure(store.begin().await, "begin");
    let unit = sure(store.lock_policy(unit).await, "lock_policy");
    let second = policy(&["main", "other"]);
    let (unit, _) = sure(store.keep_policy(unit, &second).await, "keep_policy");
    let kept = store
        .keep_object(unit, SETTINGS, &settings, &by_terraform)
        .await;
    sure(store.finish(sure(kept, "keep_object")).await, "finish");
    let mut after = vec![read(&store, SETTINGS, &settings).await];
    for object in [&by_hand, &by_a_newer] {
        let unit = keeping(&store, &settings, object).await;
        sure(store.finish(unit).await, "finish");
        after.push(read(&store, SETTINGS, &settings).await);
    }
    drop(keeping(&store, &settings, &unmanaged(9)).await);
    after.push(read(&store, SETTINGS, &settings).await);
    let others = [(SETTINGS, &other), ("boards", &settings)];
    let mut unwritten_others = Vec::new();
    for (collection, id) in others {
        unwritten_others.push(read(&store, collection, id).await);
    }
    let unit = sure(store.begin().await, "begin");
    let mut unit = sure(store.lock_policy(unit).await, "lock_policy");
    let apart = [5, 6].map(unmanaged);
    for ((collection, id), object) in others.into_iter().zip(&apart) {
        let kept = store.keep_object(unit, collection, id, object).await;
        unit = sure(kept, "keep_object");
    }
    sure(store.finish(unit).await, "finish");
    let mut three = Vec::new();
    for (collection, id) in [(SETTINGS, &settings)].into_iter().chain(others) {
        three.push(read(&store, collection, id).await);
    }

    assert_eq!(before, None);
    assert_eq!(unwritten, Some((1, KeptObject::UNWRITTEN)));
    assert_eq!(
        after,
        [
            by_terraform,
            by_hand,
            by_a_newer.clone(),
            by_a_newer.clone()
        ]
        .map(|object| Some((2, object)))
    );
    assert_eq!(
        unwritten_others,
        [2, 2].map(|n| Some((n, KeptObject::UNWRITTEN)))
    );
    let [fifth, sixth] = apart;
    assert_eq!(
        three,
        [by_a_newer, fifth, sixth].map(|object| Some((2, object)))
    );
}

/// A policy is read with what the store keeps of every object of one collection, each by its id, and with nothing of another collection's.
///
/// Scenario: the collection `tags` is read before any policy, and after a first. Then one unit keeps a second policy, `night` of `tags` at generation 2, managed by the Terraform workspace `infra`, `paused` of `tags` at 3, managed by hand, and `settings` of `settings` at 4; and one that keeps `night` at generation 9 is dropped. Then the collections `tags`, `settings` and `boards` are read.
///
/// Expected behavior:
/// - no policy and no object is read before the first policy;
/// - with the first, no object is;
/// - with the second, `tags` holds `night` and `paused` as that unit kept them, `settings` holds its one, and `boards` none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_policy_is_read_with_one_collections_objects<S: Stores>(stores: &S) {
    let store = stores.store();
    let kept = |n, manager| KeptObject {
        generation: generation(n),
        manager,
    };
    let infra = ManagedBy {
        manager: Open::Known(Manager::Terraform),
        id: sure(ManagerId::from_str("infra"), "a manager's id"),
    };
    let night = (id("night"), kept(2, Some(infra)));
    let paused = (id("paused"), kept(3, None));
    let settings = (id("settings"), kept(4, None));

    let mut read = vec![read_all(&store, "tags").await];
    kept_policy(&store, &policy(&["main"])).await;
    read.push(read_all(&store, "tags").await);
    let unit = sure(store.begin().await, "begin");
    let unit = sure(store.lock_policy(unit).await, "lock_policy");
    let second = policy(&["main", "other"]);
    let (mut unit, _) = sure(store.keep_policy(unit, &second).await, "keep_policy");
    for (collection, (id, object)) in [("tags", &night), ("tags", &paused), (SETTINGS, &settings)] {
        let keeping = store.keep_object(unit, collection, id, object).await;
        unit = sure(keeping, "keep_object");
    }
    sure(store.finish(unit).await, "finish");
    let unit = sure(store.begin().await, "begin");
    let unit = sure(store.lock_policy(unit).await, "lock_policy");
    let ninth = kept(9, None);
    let dropped = store.keep_object(unit, "tags", &night.0, &ninth).await;
    drop(sure(dropped, "keep_object"));
    for collection in ["tags", SETTINGS, "boards"] {
        read.push(read_all(&store, collection).await);
    }

    assert_eq!(
        read,
        [
            None,
            Some((1, BTreeMap::new())),
            Some((2, BTreeMap::from([night, paused]))),
            Some((2, BTreeMap::from([settings]))),
            Some((2, BTreeMap::new())),
        ]
    );
}

/// How many policies the writer of [`a_policy_and_an_object_are_read_at_one_moment`] keeps after the first.
const WRITES: u64 = 20;

/// The last policy and what is kept of an object are read at one moment: a read beside a writer never answers the one of an earlier unit with the other of a later.
///
/// Scenario: a policy is kept. Then, at once, a writer keeps twenty more, each in a unit of its own that keeps the settings at the generation of the policy's number; and a reader reads the last policy with the settings, again and again, until it reads the last of them, or has read a thousand times.
///
/// Expected behavior:
/// - in every read, the settings' generation is the policy's number;
/// - the reader reads the last policy.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_policy_and_an_object_are_read_at_one_moment<S: Stores>(stores: &S) {
    let store = stores.store();
    let settings = id("settings");
    let files = policy(&["main"]);
    kept_policy(&store, &files).await;
    let last = WRITES + 1;

    let writing = async {
        for number in 2..=last {
            let unit = store.lock_policy(store.begin().await?).await?;
            let (unit, _) = store.keep_policy(unit, &files).await?;
            let object = KeptObject {
                generation: generation(number),
                manager: None,
            };
            let unit = store
                .keep_object(unit, SETTINGS, &settings, &object)
                .await?;
            store.finish(unit).await?;
        }
        Ok::<(), Failure>(())
    };
    let reading = async {
        let mut apart = Vec::new();
        for _ in 0..1000 {
            let Some((number, object)) = read(&store, SETTINGS, &settings).await else {
                break;
            };
            if object.generation != generation(number.into()) {
                apart.push((number, object.generation));
            }
            if u64::from(number) == last {
                return (apart, true);
            }
        }
        (apart, false)
    };
    let (written, (apart, reached)) = stores.both(writing, reading).await;

    assert_eq!(written, Ok(()));
    assert_eq!(apart, Vec::new());
    assert!(reached, "the reader never read the policy {last}");
}

/// Returns the object's id `text`.
fn id(text: &str) -> Id {
    sure(Id::from_str(text), "an object's id")
}

/// Returns the generation `n`.
fn generation(n: u64) -> Generation {
    sure(Generation::try_from(n), "a generation")
}

/// Returns the number of the last policy and what is kept of the object `id` of `collection`, read in a unit that is then dropped.
async fn read<S: Store>(store: &S, collection: &str, id: &Id) -> Option<(u32, KeptObject)> {
    let unit = sure(store.begin().await, "begin");
    let (_, read) = sure(
        store.policy_and_object(unit, collection, id).await,
        "policy_and_object",
    );
    read.map(|kept| (kept.policy.number.get().get(), kept.object))
}

/// Returns the number of the last policy and what is kept of each object of `collection`, read in a unit that is then dropped.
async fn read_all<S: Store>(
    store: &S,
    collection: &str,
) -> Option<(u32, BTreeMap<Id, KeptObject>)> {
    let unit = sure(store.begin().await, "begin");
    let (_, read) = sure(
        store.policy_and_objects(unit, collection).await,
        "policy_and_objects",
    );
    read.map(|kept| (kept.policy.number.get().get(), kept.objects))
}

/// Returns a unit of `store`, still open, that locked the policy and kept `object` of the settings `id`.
async fn keeping<S: Store>(store: &S, id: &Id, object: &KeptObject) -> S::Unit {
    let unit = sure(store.begin().await, "begin");
    let unit = sure(store.lock_policy(unit).await, "lock_policy");
    let kept = store.keep_object(unit, SETTINGS, id, object).await;
    sure(kept, "keep_object")
}
