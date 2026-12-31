// SPDX-License-Identifier: Apache-2.0
//! The clauses of organisations kept apart: a store keeps and reads the engine's place and the cards' due times of its own organisation alone, in units bound to it alone, so that one card's id may be due in each of two organisations and the engine has a place in each.

use std::num::{NonZeroU16, NonZeroU64};

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, at, card, case, engine, fenced_in, kept_in, organisation, seq, sure, taken,
};
use crate::{Failure, NOT_ITS_ORGANISATIONS, Store};

/// One card's id is due in each of two organisations at its own time: each organisation's store keeps, reads and reads by a time its own due times alone, and a due time kept in one leaves the other's as it was.
///
/// Scenario: a lease is claimed at 0 s. A unit of `beta` at 1 s keeps the card 1 due at 5 s and the card 2 due at 7 s; a unit of `acme` at 2 s makes the card 1 due at 10 s through the line 1. Each organisation's cards due by 6 s, then by 20 s, are read, and each reads when its cards 1 and 2 are due. Then a unit of `acme` at 3 s keeps its card 1 due at no time, and each reads when its card 1 is due.
///
/// Expected behavior:
/// - by 6 s, `acme` has no card due, and `beta` its card 1;
/// - by 20 s, `acme` has its card 1 due, and `beta` its cards 1 and 2, in that order;
/// - `acme`'s card 1 is due at 10 s and its card 2 at no time; `beta`'s card 1 at 5 s and its card 2 at 7 s;
/// - once `acme` keeps its card 1 due at no time, `beta`'s card 1 is still due at 5 s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn one_cards_id_is_due_in_each_of_two_organisations_at_its_own_time<S: Stores>(
    stores: &S,
) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let (ours, theirs) = (stores.store_of(&acme), stores.store_of(&beta));
    let number = engine(stores, at(0, 0)).await;
    let unit = fenced_in(stores, &beta, at(1, 0), number).await;
    let unit = sure(
        theirs.keep_due(unit, card(1), Some(at(5, 0))).await,
        "keep_due",
    );
    let unit = sure(
        theirs.keep_due(unit, card(2), Some(at(7, 0))).await,
        "keep_due",
    );
    stores.finish(unit).await;
    let unit = fenced_in(stores, &acme, at(2, 0), number).await;
    let unit = sure(
        ours.mark_due(unit, &[card(1)], at(10, 0), seq(1)).await,
        "mark_due",
    );
    stores.finish(unit).await;

    let ten = sure(NonZeroU16::new(10).ok_or("zero"), "a limit");
    let early = (
        sure(ours.due(at(6, 0), ten).await, "due"),
        sure(theirs.due(at(6, 0), ten).await, "due"),
    );
    let late = (
        sure(ours.due(at(20, 0), ten).await, "due"),
        sure(theirs.due(at(20, 0), ten).await, "due"),
    );
    let cards = [card(1), card(2)];
    let (_, in_acme) = kept_in(stores, &acme, at(2, 0), number, &cards).await;
    let (_, in_beta) = kept_in(stores, &beta, at(2, 0), number, &cards).await;
    let unit = fenced_in(stores, &acme, at(3, 0), number).await;
    let unit = sure(ours.keep_due(unit, card(1), None).await, "keep_due");
    stores.finish(unit).await;
    let (_, acme_after) = kept_in(stores, &acme, at(4, 0), number, &[card(1)]).await;
    let (_, beta_after) = kept_in(stores, &beta, at(4, 0), number, &[card(1)]).await;

    assert_eq!(early, (Vec::new(), vec![card(1)]));
    assert_eq!(late, (vec![card(1)], vec![card(1), card(2)]));
    assert_eq!(in_acme, [Some(at(10, 0)), None]);
    assert_eq!(in_beta, [Some(at(5, 0)), Some(at(7, 0))]);
    assert_eq!((acme_after, beta_after), (vec![None], vec![Some(at(5, 0))]));
}

/// The engine has a place of its own in each organisation's log: each stands at none until its own first move, and each moves only forward, whatever the other's.
///
/// Scenario: a lease is claimed at 0 s. A unit of `acme` at 1 s reads its place, and makes the card 1 due at 1 s through the line 3. A unit of `beta` at 2 s reads its place, and makes the card 1 due at 2 s through the line 1. A unit of `acme` at 3 s makes the card 2 due at 3 s through the line 2. A unit of `beta` at 4 s makes the card 2 due at 4 s through the line 2. Last, each reads its place and when its cards 1 and 2 are due.
///
/// Expected behavior:
/// - each organisation's place is none before its own first move, `beta`'s after `acme`'s moved to the line 3;
/// - `beta`'s move through the line 1, behind `acme`'s place, is kept, and `acme`'s through the line 2, behind its own, is `Misused`;
/// - at the end, `acme`'s place is the line 3, its card 1 due at 1 s and its card 2 at no time; `beta`'s place is the line 2, its card 1 due at 2 s and its card 2 at 4 s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_engine_has_a_place_of_its_own_in_each_organisation<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let (ours, theirs) = (stores.store_of(&acme), stores.store_of(&beta));
    let number = engine(stores, at(0, 0)).await;
    let unit = fenced_in(stores, &acme, at(1, 0), number).await;
    let (unit, acme_before) = sure(ours.place(unit).await, "place");
    let unit = sure(
        ours.mark_due(unit, &[card(1)], at(1, 0), seq(3)).await,
        "mark_due",
    );
    stores.finish(unit).await;
    let unit = fenced_in(stores, &beta, at(2, 0), number).await;
    let (unit, beta_before) = sure(theirs.place(unit).await, "place");
    let unit = sure(
        theirs.mark_due(unit, &[card(1)], at(2, 0), seq(1)).await,
        "mark_due",
    );
    stores.finish(unit).await;
    let unit = fenced_in(stores, &acme, at(3, 0), number).await;
    let back = ours
        .mark_due(unit, &[card(2)], at(3, 0), seq(2))
        .await
        .err();
    let unit = fenced_in(stores, &beta, at(4, 0), number).await;
    let unit = sure(
        theirs.mark_due(unit, &[card(2)], at(4, 0), seq(2)).await,
        "mark_due",
    );
    stores.finish(unit).await;

    let cards = [card(1), card(2)];
    let in_acme = kept_in(stores, &acme, at(5, 0), number, &cards).await;
    let in_beta = kept_in(stores, &beta, at(5, 0), number, &cards).await;

    assert_eq!((acme_before, beta_before), (None, None));
    assert_eq!(case(back.as_ref()), Some("Misused"));
    assert_eq!(in_acme, (Some(seq(3)), vec![Some(at(1, 0)), None]));
    assert_eq!(
        in_beta,
        (Some(seq(2)), vec![Some(at(2, 0)), Some(at(4, 0))])
    );
}

/// The engine's place in an organisation that a unit makes is there before any line, with no fence, and is none; making it again leaves it where it is.
///
/// Scenario: a unit of `acme` at 0 s that nothing fenced makes the place, twice; a lease is claimed at 0 s, and a unit at 1 s reads the place and makes the card 1 due through the line 1; a unit at 2 s that nothing fenced makes the place once more.
///
/// Expected behavior:
/// - the place is none until its first move, and the line 1 after it, whatever makes it again.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_place_made_before_any_line_is_none_until_its_first_move<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);
    let store = stores.store_of(&acme);
    let unit = stores.begin_in(acme.clone(), at(0, 0)).await;
    let unit = sure(store.make_place(unit).await, "make_place");
    let unit = sure(store.make_place(unit).await, "make_place");
    stores.finish(unit).await;
    let number = engine(stores, at(0, 0)).await;
    let unit = fenced_in(stores, &acme, at(1, 0), number).await;
    let (unit, before) = sure(store.place(unit).await, "place");
    let unit = sure(
        store.mark_due(unit, &[card(1)], at(1, 0), seq(1)).await,
        "mark_due",
    );
    stores.finish(unit).await;
    let unit = stores.begin_in(acme.clone(), at(2, 0)).await;
    let unit = sure(store.make_place(unit).await, "make_place");
    stores.finish(unit).await;
    let (after, _) = kept_in(stores, &acme, at(3, 0), number, &[]).await;

    assert_eq!((before, after), (None, Some(seq(1))));
}

/// A unit bound to another organisation than the store's, or to none, is misused by each call of a unit, by the port's one sentence for it, and keeps nothing.
///
/// Scenario: a lease is claimed at 0 s. `acme`'s store is handed units of `beta` at 1 s, one for each call: to be fenced for the lease, to make the place and to read what is taken, each a unit that nothing fenced; and to read the place, to keep the arrival 1 as the last taken, to count a failure of it, to make the card 1 due through the line 1 and through none, to read when the card 1 is due and to keep it due, to read since when it has failed and to keep it so, and to keep that it waits for a pool, each a unit that `beta`'s store fenced for the lease. It is then handed units bound to none, one for each of the same thirteen calls; these cannot be fenced, so that each call after the fence would refuse one for its order too, were its organisation not asked first. Last, each organisation reads its place and when its card 1 is due, fenced for the lease claimed at 0 s.
///
/// Expected behavior:
/// - each of the twenty-six calls is `Misused` of [`NOT_ITS_ORGANISATIONS`], the whole failure compared, so that a refusal for the unit's order is no answer;
/// - each organisation's place is none, and its card 1 due at no time, and the lease claimed at 0 s is still the last claimed.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_of_another_organisation_or_of_none_is_misused<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let store = stores.store_of(&acme);
    let number = engine(stores, at(0, 0)).await;
    let other = stores.begin_in(beta.clone(), at(1, 0)).await;
    let unfenced = stores.begin_in(beta.clone(), at(1, 0)).await;
    let reading = stores.begin_in(beta.clone(), at(1, 0)).await;
    let fenced = || fenced_in(stores, &beta, at(1, 0), number);

    let mut met = vec![
        store.fence(other, number).await.err(),
        store.make_place(unfenced).await.err(),
        store.taken(reading).await.err(),
        store.place(fenced().await).await.err(),
        store.take_to(fenced().await, taken(1)).await.err(),
        store
            .count_failure(fenced().await, NonZeroU64::MIN)
            .await
            .err(),
        store
            .mark_due(fenced().await, &[card(1)], at(1, 0), seq(1))
            .await
            .err(),
        store
            .make_due(fenced().await, &[card(1)], at(1, 0))
            .await
            .err(),
        store.due_at(fenced().await, card(1)).await.err(),
        store
            .keep_due(fenced().await, card(1), Some(at(1, 0)))
            .await
            .err(),
        store.failing_since(fenced().await, card(1)).await.err(),
        store
            .keep_failing(fenced().await, card(1), at(1, 0), at(11, 0))
            .await
            .err(),
    ];
    met.extend([
        store.fence(stores.unbound().await, number).await.err(),
        store.make_place(stores.unbound().await).await.err(),
        store.taken(stores.unbound().await).await.err(),
        store.place(stores.unbound().await).await.err(),
        store.take_to(stores.unbound().await, taken(1)).await.err(),
        store
            .count_failure(stores.unbound().await, NonZeroU64::MIN)
            .await
            .err(),
        store
            .mark_due(stores.unbound().await, &[card(1)], at(1, 0), seq(1))
            .await
            .err(),
        store
            .make_due(stores.unbound().await, &[card(1)], at(1, 0))
            .await
            .err(),
        store.due_at(stores.unbound().await, card(1)).await.err(),
        store
            .keep_due(stores.unbound().await, card(1), Some(at(1, 0)))
            .await
            .err(),
        store
            .failing_since(stores.unbound().await, card(1))
            .await
            .err(),
        store
            .keep_failing(stores.unbound().await, card(1), at(1, 0), at(11, 0))
            .await
            .err(),
    ]);
    for unit in [fenced().await, stores.unbound().await] {
        met.push(store.await_pool(unit, card(1), at(1, 0), None).await.err());
    }
    let in_acme = kept_in(stores, &acme, at(2, 0), number, &[card(1)]).await;
    let in_beta = kept_in(stores, &beta, at(2, 0), number, &[card(1)]).await;

    let refused = Some(Failure::Misused(NOT_ITS_ORGANISATIONS));
    assert_eq!(met, vec![refused; 26]);
    assert_eq!((in_acme, in_beta), ((None, vec![None]), (None, vec![None])));
}
