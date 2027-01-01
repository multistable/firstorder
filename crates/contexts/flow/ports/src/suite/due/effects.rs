// SPDX-License-Identifier: Apache-2.0
//! The clauses of the effects (acts owed outside): one is kept as its tries leave it until it is removed, of two units on one the second waits for the first, those due by a time are read as their next try may begin, the cell's side finds who owes one, and each organisation's are its own.

use std::num::NonZeroU16;

use flow_domain::{EffectId, EffectKey, KeptEffect};
use wire::Time;
use wire::access::OrganisationId;

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, at, card, case, engine, fenced, fenced_in, organisation, sure,
};
use crate::{Cell, Effects, Failure, NOT_THE_EFFECTS_ORGANISATIONS, Store};

/// An effect is kept as it is given, to the microsecond, in a row whose id names it until it is removed; a unit dropped keeps nothing, and an effect owed anew has another id.
///
/// Scenario: the card 1's effect is read before any is owed. It is owed, due at 5.000001 s. A unit keeps it tried twice, due at 900 s, its try ending at 1000.000002 s and failing since 3.000003 s; another keeps it settled, with neither time, and is dropped. It is read by its id and by its key. It is then removed, read both ways again, and owed anew.
///
/// Expected behavior:
/// - before it is owed, there is none;
/// - as it is owed, it has no try, no end of one and no failing since, and is due at 5.000001 s;
/// - once kept, both reads give what the first unit kept, under the same id;
/// - once removed, both reads give none, and the one owed anew has another id and no try.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_effect_is_kept_as_its_tries_leave_it_until_it_is_removed<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let effects = stores.effects_of(&ours);
    let before = of_key(stores, &ours, key(1)).await;
    let first = owed(stores, &ours, key(1), at(5, 1)).await;
    let tried = KeptEffect {
        tries: 2,
        due: at(900, 0),
        ends: Some(at(1_000, 2)),
        failing_since: Some(at(3, 3)),
        ..first
    };
    keep(stores, &ours, &tried).await;
    let settled = KeptEffect {
        ends: None,
        failing_since: None,
        ..tried
    };
    let unit = locked(stores, &ours, key(1)).await;
    drop(sure(
        effects.keep_effect(unit, &settled).await,
        "keep_effect",
    ));

    let kept = both_ways(stores, &ours, &first).await;
    let unit = locked(stores, &ours, key(1)).await;
    let unit = effects.remove_effect(unit, &tried).await;
    stores.finish(sure(unit, "remove_effect")).await;
    let removed = both_ways(stores, &ours, &first).await;
    let anew = owed(stores, &ours, key(1), at(6, 0)).await;

    assert_eq!(before, None);
    let owed = KeptEffect {
        id: first.id,
        key: key(1),
        tries: 0,
        due: at(5, 1),
        ends: None,
        failing_since: None,
    };
    assert_eq!(first, owed);
    assert_eq!(kept, [Some(tried), Some(tried)]);
    assert_eq!(removed, [None, None]);
    assert_ne!(anew.id, first.id);
    assert_eq!((anew.tries, anew.due), (0, at(6, 0)));
}

/// A unit that locks an effect which another unit has locked waits until that one ends, and then reads the effect as that one kept it, and not as it was when it asked: so that of two units that would begin a try of it, or a unit that begins one and a unit that settles one, each goes by what the other did.
///
/// Scenario: the card 1 owes an effect, due at 1 s. A first unit locks it and keeps a try of it, the first, which ends at 182 s; before it ends, a second unit locks the effect of the card 1, and waits; and then the first ends.
///
/// Expected behavior:
/// - the second reads the effect with its one try, as the first kept it.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_second_unit_waits_for_an_effect_and_reads_what_the_first_kept<S: Stores>(
    stores: &S,
) {
    let ours = organisation(ORGANISATION);
    let effect = owed(stores, &ours, key(1), at(1, 0)).await;
    let tried = KeptEffect {
        tries: 1,
        ends: Some(at(182, 0)),
        ..effect
    };
    let first = locked(stores, &ours, key(1)).await;
    let kept = stores.effects_of(&ours).keep_effect(first, &tried).await;
    let first = sure(kept, "keep_effect");

    let (second, ()) = stores
        .both(of_key(stores, &ours, key(1)), async {
            stores.waiting().await;
            stores.finish(first).await;
        })
        .await;

    assert_eq!(second, Some(tried));
}

/// The effects due by a time are those whose next try may begin by then, which a try that runs puts off to its end: the earliest first and, among those of one time, by ascending id, as many as the limit allows.
///
/// Scenario: the cards 1 to 4 each owe an effect: the card 1's due at 5 s; the card 2's due at 1 s, while a try of it ends at 8 s; the card 3's due at 10 s, whose try ended at 2 s; the card 4's due at 5 s. Those due are read by 4.999999 s, by 5 s, by 7.999999 s, by 8 s, by 20 s with a limit of 3, and by 20 s.
///
/// Expected behavior:
/// - by 4.999999 s: none;
/// - by 5 s and by 7.999999 s: the cards 1's and 4's, in the order of their ids;
/// - by 8 s, and by 20 s with a limit of 3: those, then the card 2's;
/// - by 20 s: those, then the card 3's.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_effects_due_by_a_time_are_read_as_their_next_try_may_begin<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let mut first = [
        owed(stores, &ours, key(1), at(5, 0)).await,
        owed(stores, &ours, key(4), at(5, 0)).await,
    ];
    first.sort_by_key(|effect| effect.id);
    let mut later = Vec::new();
    for (n, due, ends) in [(2, 1, 8), (3, 10, 2)] {
        let effect = owed(stores, &ours, key(n), at(due, 0)).await;
        let tried = KeptEffect {
            tries: 1,
            ends: Some(at(ends, 0)),
            ..effect
        };
        keep(stores, &ours, &tried).await;
        later.push(tried);
    }

    let effects = stores.effects_of(&ours);
    let mut read = Vec::new();
    for (by, limit) in [
        (at(4, 999_999), 10),
        (at(5, 0), 10),
        (at(7, 999_999), 10),
        (at(8, 0), 10),
        (at(20, 0), 3),
        (at(20, 0), 10),
    ] {
        let limit = sure(NonZeroU16::new(limit).ok_or("zero"), "a limit");
        let due = effects.due_effects(by, None, limit).await;
        read.push(sure(due, "due_effects"));
    }

    let all: Vec<_> = first.into_iter().chain(later).collect();
    let numbers: Vec<_> = read.iter().map(Vec::len).collect();
    assert_eq!(numbers, [0, 2, 2, 3, 3, 4]);
    for read in read {
        assert_eq!(
            read,
            all.iter().take(read.len()).copied().collect::<Vec<_>>()
        );
    }
}

/// The cell's side finds each organisation that owes an effect whose next try may begin, though no card of it is due, beside those that hold a card due, each once; and, while the forge rests, those that hold a card due alone.
///
/// Scenario: `acme` owes an effect due at 5 s and holds no card due; `beta` holds its card 1 due at 5 s and owes none; `gamma` holds its card 1 due at 5 s and owes an effect due then too. The cell's side reads which organisations hold what is due at 4.999999 s and at 5 s; and at 5 s again once a try of `acme`'s effect runs until 8 s, and at 8 s, with no rest, with one that ends a microsecond later and with one that ends then.
///
/// Expected behavior:
/// - before 5 s, none; at 5 s, `acme`, `beta` and `gamma`, each once;
/// - while the try runs, `beta` and `gamma`; at its end, the three again;
/// - while the forge rests, `beta` and `gamma`, which hold a card due; once the rest ended, the three again.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_cells_side_finds_an_organisation_that_owes_an_effect_alone<S: Stores>(stores: &S) {
    let (acme, beta, gamma) = (
        organisation(ORGANISATION),
        organisation(OTHER),
        organisation("gamma"),
    );
    let number = engine(stores, at(0, 0)).await;
    let ours = owed(stores, &acme, key(1), at(5, 0)).await;
    owed(stores, &gamma, key(1), at(5, 0)).await;
    for id in [&beta, &gamma] {
        let unit = fenced_in(stores, id, at(1, 0), number).await;
        let store = stores.store_of(id);
        let kept = store.keep_due(unit, card(1), Some(at(5, 0))).await;
        stores.finish(sure(kept, "keep_due")).await;
    }

    let before = due(stores, at(4, 999_999), None).await;
    let all = due(stores, at(5, 0), None).await;
    let tried = KeptEffect {
        tries: 1,
        ends: Some(at(8, 0)),
        ..ours
    };
    keep(stores, &acme, &tried).await;
    let running = due(stores, at(5, 0), None).await;
    let ended = due(stores, at(8, 0), None).await;
    let resting = due(stores, at(8, 0), Some(at(8, 1))).await;
    let rested = due(stores, at(8, 0), Some(at(8, 0))).await;

    let three = vec![acme, beta.clone(), gamma.clone()];
    assert_eq!(before, []);
    assert_eq!(all, three);
    let two = [beta, gamma];
    assert_eq!((running, resting), (two.to_vec(), two.to_vec()));
    assert_eq!((ended, rested), (three.clone(), three));
}

/// One card's id owes an effect of a kind in each of two organisations: what is done of the one changes nothing of the other, and neither reads the other's.
///
/// Scenario: the card 1 of `acme` and that of `beta` each owe an effect, due at 1 s and at 2 s. `acme`'s store reads `beta`'s by its id, and those due by 20 s. `acme`'s is then removed.
///
/// Expected behavior:
/// - `acme`'s store reads none by `beta`'s id, and its own alone as due;
/// - `beta`'s stays as it was once `acme`'s is removed.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn one_card_owes_an_effect_in_each_of_two_organisations_apart<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let ours = owed(stores, &acme, key(1), at(1, 0)).await;
    let theirs = owed(stores, &beta, key(1), at(2, 0)).await;
    let effects = stores.effects_of(&acme);

    let unit = stores.begin_in(acme.clone(), at(3, 0)).await;
    let (_, by_id) = sure(effects.effect(unit, theirs.id).await, "effect");
    let ten = sure(NonZeroU16::new(10).ok_or("zero"), "a limit");
    let due = effects.due_effects(at(20, 0), None, ten).await;
    let due = sure(due, "due_effects");
    let unit = locked(stores, &acme, key(1)).await;
    let unit = effects.remove_effect(unit, &ours).await;
    stores.finish(sure(unit, "remove_effect")).await;

    assert_eq!(by_id, None);
    assert_eq!(due, [ours]);
    assert_eq!(of_key(stores, &acme, key(1)).await, None);
    assert_eq!(of_key(stores, &beta, key(1)).await, Some(theirs));
}

/// A unit bound to another organisation than the store's, or to none, is misused by each call of the effects' side, by the port's one sentence for it, and keeps nothing.
///
/// Scenario: the card 1 of `acme` and that of `beta` each owe an effect. `acme`'s store is handed a unit of `beta` for each of its five calls that take one, then a unit bound to none for each: to read its effect by its id, to lock it, to owe one for the card 2, to keep a try of its own and to remove it. None of the units took a lock, so that three of the calls would refuse one for its order too, were its organisation not asked first. Last, each organisation's effect is read.
///
/// Expected behavior:
/// - each of the ten calls is `Misused` of [`NOT_THE_EFFECTS_ORGANISATIONS`], the whole failure compared;
/// - each organisation's effect is as it was.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_that_is_not_the_effects_organisations_is_misused<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let ours = owed(stores, &acme, key(1), at(1, 0)).await;
    let theirs = owed(stores, &beta, key(1), at(1, 0)).await;
    let effects = stores.effects_of(&acme);
    let tried = KeptEffect { tries: 1, ..ours };

    let mut met = Vec::new();
    for bound in [true, false] {
        let begun = || async {
            if bound {
                stores.begin_in(beta.clone(), at(2, 0)).await
            } else {
                stores.unbound().await
            }
        };
        met.push(effects.effect(begun().await, ours.id).await.err());
        let lock = effects.lock_effect(begun().await, key(1));
        met.push(lock.await.err());
        let owe = effects.owe(begun().await, key(2), at(2, 0));
        met.push(owe.await.err());
        met.push(effects.keep_effect(begun().await, &tried).await.err());
        met.push(effects.remove_effect(begun().await, &ours).await.err());
    }

    let refused = Some(Failure::Misused(NOT_THE_EFFECTS_ORGANISATIONS));
    assert_eq!(met, vec![refused; 10]);
    assert_eq!(of_key(stores, &acme, key(1)).await, Some(ours));
    assert_eq!(of_key(stores, &beta, key(1)).await, Some(theirs));
}

/// A call of the effects' side out of the unit's order, or of what the store does not keep so, is `Misused`, and the order that the port states is not, in a unit that was never fenced.
///
/// Scenario: the card 1 owes an effect. A fresh unit that locked nothing, then one that locked the card 2's alone, each owes one for the card 1, keeps a try of its own and removes it. Fresh units lock the card 1's after the card 2's, and after the fence. Fresh units that locked the card 1's then owe it another, and keep and remove one of an id that the store does not keep. Last, one unit that is not fenced locks the card 1's twice, then the card 2's, keeps a try of the one and owes the other.
///
/// Expected behavior:
/// - each call but the last unit's is `Misused`;
/// - each call of the last unit is done.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_call_of_the_effects_out_of_order_is_misused<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let effects = stores.effects_of(&ours);
    let effect = owed(stores, &ours, key(1), at(1, 0)).await;
    let tried = KeptEffect { tries: 1, ..effect };
    let unknown = KeptEffect {
        id: EffectId::numbered(1),
        ..effect
    };
    let number = engine(stores, at(0, 0)).await;

    let mut met = Vec::new();
    for other_locked in [false, true] {
        let begun = || async {
            if other_locked {
                locked(stores, &ours, key(2)).await
            } else {
                stores.begin(at(2, 0)).await
            }
        };
        let owe = effects.owe(begun().await, key(1), at(2, 0));
        met.push(owe.await.err());
        met.push(effects.keep_effect(begun().await, &tried).await.err());
        met.push(effects.remove_effect(begun().await, &effect).await.err());
    }
    for unit in [
        locked(stores, &ours, key(2)).await,
        fenced(stores, at(2, 0), number).await,
    ] {
        met.push(effects.lock_effect(unit, key(1)).await.err());
    }
    let whole = || locked(stores, &ours, key(1));
    let owe = effects.owe(whole().await, key(1), at(2, 0));
    met.push(owe.await.err());
    met.push(effects.keep_effect(whole().await, &unknown).await.err());
    met.push(effects.remove_effect(whole().await, &unknown).await.err());

    let mut unit = whole().await;
    for n in [1, 2] {
        let lock = effects.lock_effect(unit, key(n)).await;
        unit = sure(lock, "lock_effect").0;
    }
    let unit = sure(effects.keep_effect(unit, &tried).await, "keep_effect");
    let unit = sure(effects.owe(unit, key(2), at(2, 0)).await, "owe");
    stores.finish(unit).await;

    let cases: Vec<_> = met.iter().map(|met| case(met.as_ref())).collect();
    assert_eq!(cases, [Some("Misused"); 11], "{met:?}");
}

/// Returns the key of the reading of the pulls of the card numbered `n`.
fn key(n: u8) -> EffectKey {
    EffectKey::ReadPulls(card(n))
}

/// Begins a unit of the organisation `id` that locks the effect known by `key`.
pub(super) async fn locked<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    key: EffectKey,
) -> <S::Store as Store>::Unit {
    let unit = stores.begin_in(id.clone(), at(2, 0)).await;
    let locked = stores.effects_of(id).lock_effect(unit, key).await;
    sure(locked, "lock_effect").0
}

/// Keeps that the organisation `id` owes the effect known by `key`, due at `due`, and returns it as the store keeps it.
pub(super) async fn owed<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    key: EffectKey,
    due: Time,
) -> KeptEffect {
    let unit = locked(stores, id, key).await;
    let unit = stores.effects_of(id).owe(unit, key, due).await;
    stores.finish(sure(unit, "owe")).await;
    sure(of_key(stores, id, key).await.ok_or("no effect"), "owe")
}

/// Keeps `effect` of the organisation `id` as it is given.
async fn keep<S: Stores>(stores: &S, id: &OrganisationId, effect: &KeptEffect) {
    let unit = locked(stores, id, effect.key).await;
    let unit = stores.effects_of(id).keep_effect(unit, effect).await;
    stores.finish(sure(unit, "keep_effect")).await;
}

/// Returns the effect known by `key` that the organisation `id` owes, as a unit that writes nothing locks and reads it.
async fn of_key<S: Stores>(stores: &S, id: &OrganisationId, key: EffectKey) -> Option<KeptEffect> {
    let unit = stores.begin_in(id.clone(), at(9, 0)).await;
    let read = stores.effects_of(id).lock_effect(unit, key).await;
    sure(read, "lock_effect").1
}

/// Returns `effect` of the organisation `id` as the store keeps it now, read by its id, and then by its key.
pub(super) async fn both_ways<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    effect: &KeptEffect,
) -> [Option<KeptEffect>; 2] {
    let unit = stores.begin_in(id.clone(), at(9, 0)).await;
    let (_, by_id) = sure(
        stores.effects_of(id).effect(unit, effect.id).await,
        "effect",
    );
    [by_id, of_key(stores, id, effect.key).await]
}

/// Returns which organisations the cell's side finds due at `at`, with the forge resting until `rest`, where it rests.
pub(super) async fn due<S: Stores>(
    stores: &S,
    at: Time,
    rest: Option<Time>,
) -> Vec<OrganisationId> {
    let read = stores.cell(at).organisations_due(rest).await;
    sure(read, "organisations_due")
}
