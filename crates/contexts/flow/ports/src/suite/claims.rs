// SPDX-License-Identifier: Apache-2.0
//! The clauses of the attempts that a pool claims: the offers (of an attempt) that wait for it are found by their kind and the time of their offer, a claim is kept with whether it was listed, and read with what its attempt reported, whether a pool could claim one is read outside any unit, two organisations' are apart, every kind of session has its slots, a call out of the unit's order is misused, and units that share the organisation's row, where it stands, wait for none but a unit that takes it alone.

use std::iter::successors;

use flow_domain::{Attempt, ClaimedAttempt, KeptAttempt, Listing, Slots};
use wire::access::{Kind, OrganisationId};
use wire::flow::{ReportCall, Spend, UsdMicros, WorkOrder};
use wire::{Open, Time};

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, a_pause, active, at, by_token, case, keep, order, organisation, paused,
    pool_id, runner, sure,
};
use crate::{Attempts, Pools, Store, TurnHosts};

/// The pool that the suite's work orders name.
const POOL: &str = "default";

/// Returns `order`'s attempt as a pool that claimed it holds it, heard of at `heard` and asked to go by nothing.
fn held(order: &WorkOrder, listing: Listing, heard: Time) -> ClaimedAttempt {
    ClaimedAttempt {
        kept: KeptAttempt {
            attempt: order.attempt_ref(),
            is: Attempt::Claimed,
            heard: Some(heard),
            stopped: None,
            spent: None,
        },
        kind: order.kind.clone(),
        listing,
    }
}

/// Begins a unit of the organisation `id` whose time is `at`, which locks the pool `default` and what it claimed, and returns it with those.
async fn locking_claims<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    at: Time,
) -> (<S::Store as Store>::Unit, Vec<ClaimedAttempt>) {
    let (pools, pool) = (stores.pools_of(id), pool_id(POOL));
    let unit = stores.begin_in(id.clone(), at).await;
    let (unit, _) = sure(pools.lock_pool(unit, &pool).await, "lock_pool");
    sure(pools.lock_claims(unit, &pool).await, "lock_claims")
}

/// Begins a unit as [`locking_claims`] does, which locks too the offers (of an attempt) that wait for the pool, up to 9 builds, and returns it.
async fn locking_offers<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    at: Time,
) -> <S::Store as Store>::Unit {
    let (pools, pool) = (stores.pools_of(id), by_token(POOL, 9));
    let (unit, _) = locking_claims(stores, id, at).await;
    let found = pools.lock_offers(unit, &pool.id, pool.slots).await;
    sure(found, "lock_offers").0
}

/// The offers (of an attempt) that wait for a pool are found by their kind, those that were offered first before the rest, and no more than there are free slots; and each that is claimed is held from then on, unlisted until it is listed, with its work order as it was offered. A unit dropped claims none.
///
/// Scenario: the pool `default` is kept, with the runner `one` as its active one. The attempts 1 of the first turns of seven cards are offered, for that pool but where said: builds of the card 1 at 3 s, of the card 2 at 1 s, of the cards 3 and 4 both at 2 s, and of the card 5, for the pool `spare`, at 1 s; an investigation of the card 6 at 9 s; and of the card 7, a session of a kind that this program does not know, at 1 s. A unit asks for the offers of no slot, then of 2 of a build and 4 of an investigation, claims each, and is dropped; another asks and claims the same, and is kept. A third reads what the pool claimed, lists the card 3's, hands the card 2's again, and asks for the offers of 9 slots of each; a last one reads what the pool claimed.
///
/// Expected behavior:
/// - no slot finds none; the two units that ask for the same find the same: the cards 2's and 3's, and the card 6's;
/// - each claimed is answered its work order as it was offered, and so is the card 2's handed again;
/// - the pool holds those three, by their cards, claimed, each of its kind, and heard of when it was last handed or listed; and none is listed, until the card 3's alone is;
/// - the third finds the cards 4's and 1's, and neither the card 5's nor the card 7's.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_pool_claims_the_offers_first_made_of_each_kind<S: Stores>(stores: &S) {
    let (ours, id, one) = (
        organisation(ORGANISATION),
        pool_id(POOL),
        runner("one", "a"),
    );
    keep(stores, &ours, &by_token(POOL, 9)).await;
    active(stores, &ours, POOL, &one, at(0, 0)).await;
    let [last, first, second, third, mut spare, mut look, mut newer] =
        [1, 2, 3, 4, 5, 6, 7].map(|n| order(ORGANISATION, n, 1, 1));
    spare.pool = pool_id("spare");
    look.kind = Open::Known(Kind::Investigate);
    newer.kind = Open::Unknown("a-newer-kind".into());
    for (order, seconds) in [
        (&last, 3),
        (&first, 1),
        (&second, 2),
        (&third, 2),
        (&spare, 1),
        (&look, 9),
        (&newer, 1),
    ] {
        stores.make_offer(order, at(seconds, 0)).await;
    }
    let pools = stores.pools();
    let slots = |build, investigate| Slots { build, investigate };

    let mut found = Vec::new();
    let mut handed = Vec::new();
    for dropped in [true, false] {
        let (unit, _) = locking_claims(stores, &ours, at(10, 0)).await;
        let none = pools.lock_offers(unit, &id, slots(0, 0)).await;
        let (unit, none) = sure(none, "lock_offers");
        let offers = pools.lock_offers(unit, &id, slots(2, 4)).await;
        let (mut unit, offers) = sure(offers, "lock_offers");
        for attempt in &offers {
            let claim = pools.keep_claim(unit, &id, *attempt, &one.id, at(10, 0));
            let order;
            (unit, order) = sure(claim.await, "keep_claim");
            handed.push(order);
        }
        found.push((none, offers));
        if !dropped {
            stores.finish(unit).await;
        }
    }
    let (unit, before) = locking_claims(stores, &ours, at(11, 0)).await;
    let one_of_them = [second.attempt_ref()];
    let listed = pools.keep_listed(unit, &id, &one_of_them, at(11, 0)).await;
    let unit = sure(listed, "keep_listed");
    let again = pools.keep_claim(unit, &id, first.attempt_ref(), &one.id, at(11, 0));
    let (unit, again) = sure(again.await, "keep_claim");
    handed.push(again);
    let rest = pools.lock_offers(unit, &id, slots(9, 9)).await;
    let (unit, rest) = sure(rest, "lock_offers");
    stores.finish(unit).await;
    let (_, after) = locking_claims(stores, &ours, at(12, 0)).await;

    let claimed = [&first, &second, &look].map(WorkOrder::attempt_ref);
    assert_eq!(found, vec![(vec![], claimed.to_vec()); 2]);
    let read: Vec<_> = handed.iter().map(|order| order.read().ok()).collect();
    let written = [&first, &second, &look, &first, &second, &look, &first];
    assert_eq!(read, written.map(|order| Some(order.clone())));
    let holds = |listing, heard| {
        [
            held(&first, Listing::Unlisted, heard),
            held(&second, listing, heard),
            held(&look, Listing::Unlisted, at(10, 0)),
        ]
    };
    assert_eq!(before, holds(Listing::Unlisted, at(10, 0)));
    assert_eq!(after, holds(Listing::Listed, at(11, 0)));
    assert_eq!(rest, [third.attempt_ref(), last.attempt_ref()]);
}

/// What a turn host reported of an attempt is read with its claim: that the attempt started, when its claim was last heard of and what it had spent; and an attempt that reported nothing is claimed yet, so that a pool tells one that was heard to run from one that never did.
///
/// Scenario: the pool `default` is kept, and the attempts of the cards 1 and 2 are offered to it at 1 s and claimed. The card 1's turn host reports at 2 s that it spent 5. A unit locks the pool and what it claimed.
///
/// Expected behavior:
/// - the card 1's is started, was heard of at 2 s and has spent 5;
/// - the card 2's is claimed, was heard of at 1 s and has said no spend.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn what_an_attempt_reported_is_read_with_its_claim<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    keep(stores, &ours, &by_token(POOL, 9)).await;
    let [first, second] = [1, 2].map(|n| order(ORGANISATION, n, 1, 1));
    for order in [&first, &second] {
        stores.make_offer(order, at(1, 0)).await;
        stores.take_attempt(&ours, order.card, order.turn).await;
    }
    let (hosts, attempt) = (stores.hosts_of(&ours), first.attempt_ref());
    let usd_micros = sure(UsdMicros::new(5).ok_or("too much"), "an amount");
    let report = ReportCall {
        doing: None,
        spend: Spend { usd_micros },
    };

    let unit = stores.begin_for_a_host(&ours).await;
    let (unit, _) = sure(hosts.lock_attempt(unit, attempt).await, "lock_attempt");
    let kept = hosts.keep_report(unit, attempt, &report, at(2, 0)).await;
    stores.finish(sure(kept, "keep_report")).await;
    let (_, claimed) = locking_claims(stores, &ours, at(3, 0)).await;

    let mut reported = held(&first, Listing::Unlisted, at(2, 0));
    (reported.kept.is, reported.kept.spent) = (Attempt::Started, Some(usd_micros));
    let silent = held(&second, Listing::Unlisted, at(1, 0));
    assert_eq!(claimed, [reported, silent]);
}

/// A pool could claim while an offer (of an attempt) waits for it, of a kind of which it has a free slot, and its organisation is not paused; and each organisation's offers, slots and pause count for its own pool alone.
///
/// Scenario: `acme` and `beta` each keep the pool `default`, with 1 slot of a build and none of an investigation, and `acme`'s has the runner `one` as its active one. Each organisation's `default`, and `acme`'s pool `spare`, which it does not keep, are asked for in turn: with no offer; once `beta` has an offer; once `acme` has one of an investigation, and one of a build for `spare`; once it has two of a build for `default`, of the cards 3 and 4; while a unit that is not kept claims the card 3's, which holds the pool's lock, and once it is dropped; while a unit that is kept claims it, and once it is kept; and, with that claim in place, once `beta` is paused, and once it is resumed.
///
/// Expected behavior:
/// - with no offer, none could claim;
/// - `beta`'s could from its offer on, but for the time of its pause;
/// - `acme`'s could from its two offers of a build, whatever the unit that is not kept did, until its one slot is taken;
/// - each answer that is asked for while a unit is open is the one of before it, and waits for no lock of the unit's;
/// - `spare` never could.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_pool_could_claim_an_offer_that_it_has_a_free_slot_for<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let (id, spare, one) = (pool_id(POOL), pool_id("spare"), runner("one", "a"));
    for org in [&acme, &beta] {
        keep(stores, org, &by_token(POOL, 1)).await;
    }
    active(stores, &acme, POOL, &one, at(0, 0)).await;
    let (ours, theirs) = (stores.pools_of(&acme), stores.pools_of(&beta));
    let could = async || {
        [
            sure(ours.could_claim(&id).await, "could_claim"),
            sure(theirs.could_claim(&id).await, "could_claim"),
            sure(ours.could_claim(&spare).await, "could_claim"),
        ]
    };
    let mut look = order(ORGANISATION, 1, 1, 1);
    look.kind = Open::Known(Kind::Investigate);
    let mut elsewhere = order(ORGANISATION, 2, 1, 1);
    elsewhere.pool = spare.clone();
    let builds = [3, 4].map(|n| order(ORGANISATION, n, 1, 1));

    let mut answered = vec![could().await];
    stores.make_offer(&order(OTHER, 3, 1, 1), at(1, 0)).await;
    answered.push(could().await);
    for order in [&look, &elsewhere] {
        stores.make_offer(order, at(1, 0)).await;
    }
    answered.push(could().await);
    for order in &builds {
        stores.make_offer(order, at(1, 0)).await;
    }
    answered.push(could().await);
    for kept in [false, true] {
        let unit = locking_offers(stores, &acme, at(2, 0)).await;
        let claim = ours.keep_claim(unit, &id, builds[0].attempt_ref(), &one.id, at(2, 0));
        let (unit, _) = sure(claim.await, "keep_claim");
        answered.push(could().await);
        if kept {
            stores.finish(unit).await;
        } else {
            drop(unit);
        }
        answered.push(could().await);
    }
    for pause in [Some(a_pause()), None] {
        let unit = stores.begin_in(beta.clone(), at(3, 0)).await;
        let (unit, _) = sure(theirs.lock_organisation(unit).await, "lock_organisation");
        let unit = sure(theirs.keep_pause(unit, pause.as_ref()).await, "keep_pause");
        stores.finish(unit).await;
        answered.push(could().await);
    }

    assert_eq!(
        answered,
        [
            [false, false, false],
            [false, true, false],
            [false, true, false],
            [true, true, false],
            [true, true, false],
            [true, true, false],
            [true, true, false],
            [false, true, false],
            [false, false, false],
            [false, true, false],
        ]
    );
}

/// One pool's id, one card's id and one turn's number name an attempt in each of two organisations: what a pool claims and lists of the one changes nothing of the other.
///
/// Scenario: `acme` and `beta` each keep the pool `default`, with the runner `one` as its active one, and an offer of the same card's same turn, `acme`'s of the attempt 1 and `beta`'s of the attempt 2. `acme` finds the offers of its pool, claims the one, lists it, and keeps that its runner (of a pool) was heard; `beta` reads what its pool claimed and finds its offers, and `acme` reads what its own claimed.
///
/// Expected behavior:
/// - each finds its own offer alone, and `acme` is answered its own work order;
/// - `beta`'s pool claimed none, and `acme`'s its own, listed.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn one_turns_attempt_is_claimed_in_each_of_two_organisations_apart<S: Stores>(
    stores: &S,
) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let (id, one) = (pool_id(POOL), runner("one", "a"));
    let orders = [order(ORGANISATION, 1, 1, 1), order(OTHER, 1, 1, 2)];
    for (org, order) in [&acme, &beta].into_iter().zip(&orders) {
        keep(stores, org, &by_token(POOL, 1)).await;
        active(stores, org, POOL, &one, at(0, 0)).await;
        stores.make_offer(order, at(1, 0)).await;
    }
    let slots = Slots {
        build: 9,
        investigate: 9,
    };
    let (ours, theirs) = (stores.pools_of(&acme), stores.pools_of(&beta));

    let (unit, _) = locking_claims(stores, &acme, at(2, 0)).await;
    let (unit, in_acme) = sure(ours.lock_offers(unit, &id, slots).await, "lock_offers");
    let claim = ours.keep_claim(unit, &id, orders[0].attempt_ref(), &one.id, at(2, 0));
    let (unit, handed) = sure(claim.await, "keep_claim");
    let our_own = [orders[0].attempt_ref()];
    let listed = ours.keep_listed(unit, &id, &our_own, at(2, 0)).await;
    let unit = sure(listed, "keep_listed");
    let heard = ours.keep_heard(unit, &id, &one, at(2, 0)).await;
    stores.finish(sure(heard, "keep_heard")).await;
    let (unit, none) = locking_claims(stores, &beta, at(3, 0)).await;
    let (_, in_beta) = sure(theirs.lock_offers(unit, &id, slots).await, "lock_offers");
    let (_, claimed) = locking_claims(stores, &acme, at(3, 0)).await;

    assert_eq!(in_acme, [orders[0].attempt_ref()]);
    assert_eq!(handed.read().ok(), Some(orders[0].clone()));
    assert_eq!(in_beta, [orders[1].attempt_ref()]);
    assert_eq!(none, []);
    assert_eq!(claimed, [held(&orders[0], Listing::Listed, at(2, 0))]);
}

/// Returns the kind of session after `kind` in the order in which the program names them, the first where it is none, and none after the last. A kind that the program gains is named nowhere here, so that this no longer compiles until it is, and the clause below then asks the store for it.
const fn next_kind(kind: Option<Kind>) -> Option<Kind> {
    match kind {
        None => Some(Kind::Build),
        Some(Kind::Build) => Some(Kind::Investigate),
        Some(Kind::Investigate) => None,
    }
}

/// Returns one slot of `kind`, and none of any other.
const fn one_slot(kind: Kind) -> Slots {
    let (build, investigate) = match kind {
        Kind::Build => (1, 0),
        Kind::Investigate => (0, 1),
    };
    Slots { build, investigate }
}

/// Every kind of session that the program names has its slots in a pool, which are kept and read back; and an offer (of an attempt) of it is one that the pool could claim, and is found for a free slot of that kind, and for no other kind's: so that a kind that one of the store's statements does not name fails here.
///
/// Scenario: for each kind, a pool of its own is kept with one slot of that kind and none of another, and an attempt of that kind is offered to it. The pool is asked whether it could claim. A unit then locks the pool and what it claimed, and asks for the offers of one slot of each kind in turn.
///
/// Expected behavior:
/// - each pool could claim;
/// - it is read back with the slot of its kind alone;
/// - its offer is found for that kind's slot, and for no other's.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn every_kind_of_session_has_its_slots_and_its_offers<S: Stores>(stores: &S) {
    let (ours, pools) = (organisation(ORGANISATION), stores.pools());
    let kinds: Vec<_> = successors(next_kind(None), |kind| next_kind(Some(*kind))).collect();

    for (n, kind) in (1..).zip(&kinds) {
        let mut pool = by_token(&format!("pool-{n}"), 0);
        pool.slots = one_slot(*kind);
        keep(stores, &ours, &pool).await;
        let mut order = order(ORGANISATION, n, 1, 1);
        (order.pool, order.kind) = (pool.id.clone(), Open::Known(*kind));
        stores.make_offer(&order, at(1, 0)).await;

        let could = sure(pools.could_claim(&pool.id).await, "could_claim");
        let unit = stores.begin(at(2, 0)).await;
        let (unit, read) = sure(pools.lock_pool(unit, &pool.id).await, "lock_pool");
        let (mut unit, _) = sure(pools.lock_claims(unit, &pool.id).await, "lock_claims");
        let mut found = Vec::new();
        for of in &kinds {
            let offers;
            let offered = pools.lock_offers(unit, &pool.id, one_slot(*of)).await;
            (unit, offers) = sure(offered, "lock_offers");
            found.extend(offers.into_iter().map(|attempt| (*of, attempt)));
        }

        assert!(could, "{kind:?}");
        assert_eq!(read.map(|read| read.pool.slots), Some(pool.slots));
        assert_eq!(found, [(*kind, order.attempt_ref())]);
    }
}

/// A call that reads or claims a pool's attempts out of the unit's order, or of what the store does not keep so, is `Misused`, and the order that the port states is not.
///
/// Scenario: the pools `default` and `spare` are kept, the first with the runner `one` as its active one, and the attempts of the cards 1 and 2 are offered to it, of which a unit finds both and claims the card 2's. Fresh units then each make one call out of order: the pool's claims locked with no pool locked, with `spare` alone, and after the organisation's row; the offers found after the organisation's row, and after a card's attempts, each by a unit that locked the pool's claims first; the offers found, one claimed, and one listed, each with the pool locked and not its claims; the runner (of a pool) heard with `spare` alone locked, and one heard that never registered; the claim of an attempt of the card 3, which has none; of the attempt 2 of the card 1's turn, by a unit that found the offer of its attempt 1; and of the card 1's offer for `spare`, by a unit that locked `spare`'s claims; the claim of the card 1's offer by a unit that locked the pool's claims, found no offer and shares the organisation's row; the card 1's offer listed, the card 2's attempt listed twice in one call, the attempt 2 of the card 2's turn, whose attempt 1 is claimed, listed, and the card 2's attempt listed for `spare`, by a unit that locked `spare`'s claims; and, by a unit that shares the organisation's row, a pause kept, and the row locked alone. Last, one unit makes each call in the order that the port states.
///
/// Expected behavior:
/// - each call out of order is `Misused`;
/// - each call of the last unit is done.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_call_of_the_claims_out_of_order_is_misused<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let (pools, id, spare) = (stores.pools(), pool_id(POOL), pool_id("spare"));
    let (one, two, time) = (runner("one", "a"), runner("two", "a"), at(2, 0));
    for pool in [POOL, "spare"] {
        keep(stores, &ours, &by_token(pool, 9)).await;
    }
    active(stores, &ours, POOL, &one, at(0, 0)).await;
    let [first, second, none] = [1, 2, 3].map(|n| order(ORGANISATION, n, 1, 1));
    for order in [&first, &second] {
        stores.make_offer(order, at(1, 0)).await;
    }
    let slots = by_token(POOL, 9).slots;
    let unit = locking_offers(stores, &ours, time).await;
    let claimed = pools.keep_claim(unit, &id, second.attempt_ref(), &one.id, time);
    stores.finish(sure(claimed.await, "keep_claim").0).await;
    let locked = async |pool| {
        let unit = stores.begin(time).await;
        sure(pools.lock_pool(unit, pool).await, "lock_pool").0
    };
    let holding = async |pool| {
        let unit = locked(pool).await;
        sure(pools.lock_claims(unit, pool).await, "lock_claims").0
    };
    let sharing = async |unit| {
        let shared = pools.share_organisation(unit).await;
        sure(shared, "share_organisation").0
    };
    let claim = async |unit, pool, attempt| {
        let claimed = pools.keep_claim(unit, pool, attempt, &one.id, time);
        claimed.await.err()
    };

    let mut met = Vec::new();
    let unit = stores.begin(time).await;
    met.push(pools.lock_claims(unit, &id).await.err());
    met.push(pools.lock_claims(locked(&spare).await, &id).await.err());
    let after = sharing(locked(&id).await).await;
    met.push(pools.lock_claims(after, &id).await.err());
    let after = sharing(holding(&id).await).await;
    met.push(pools.lock_offers(after, &id, slots).await.err());
    let (attempts, unit) = (stores.attempts(), holding(&id).await);
    let after = attempts.lock_attempts(unit, none.card).await;
    let after = sure(after, "lock_attempts").0;
    met.push(pools.lock_offers(after, &id, slots).await.err());
    met.push(pools.lock_offers(locked(&id).await, &id, slots).await.err());
    met.push(claim(locked(&id).await, &id, first.attempt_ref()).await);
    let unit = locked(&id).await;
    let taken = [second.attempt_ref()];
    met.push(pools.keep_listed(unit, &id, &taken, time).await.err());
    let unit = locked(&spare).await;
    met.push(pools.keep_heard(unit, &id, &one, time).await.err());
    let unit = locked(&id).await;
    met.push(pools.keep_heard(unit, &id, &two, time).await.err());
    let next = [1, 2].map(|n| order(ORGANISATION, n, 1, 2).attempt_ref());
    met.push(claim(holding(&id).await, &id, none.attempt_ref()).await);
    let found = locking_offers(stores, &ours, time).await;
    met.push(claim(found, &id, next[0]).await);
    met.push(claim(holding(&spare).await, &spare, first.attempt_ref()).await);
    let after = sharing(holding(&id).await).await;
    met.push(claim(after, &id, first.attempt_ref()).await);
    let (offered, twice) = ([first.attempt_ref()], [second.attempt_ref(); 2]);
    let lists = [&offered[..], &twice, &next[1..], &taken];
    for (pool, attempts) in [&id, &id, &id, &spare].into_iter().zip(lists) {
        let unit = holding(pool).await;
        met.push(pools.keep_listed(unit, pool, attempts, time).await.err());
    }
    let unit = sharing(stores.begin(time).await).await;
    met.push(pools.keep_pause(unit, Some(&a_pause())).await.err());
    let unit = sharing(stores.begin(time).await).await;
    met.push(pools.lock_organisation(unit).await.err());

    let unit = sharing(locking_offers(stores, &ours, time).await).await;
    let unit = sure(pools.keep_heard(unit, &id, &one, time).await, "keep_heard");
    let listed = pools.keep_listed(unit, &id, &taken, time).await;
    let unit = sure(listed, "keep_listed");
    let claim = pools.keep_claim(unit, &id, first.attempt_ref(), &one.id, time);
    stores.finish(sure(claim.await, "keep_claim").0).await;

    let cases: Vec<_> = met.iter().map(|met| case(met.as_ref())).collect();
    assert_eq!(cases, [Some("Misused"); 20], "{met:?}");
}

/// Where the organisation's row stands, as it does once the organisation has a pool, units that share it wait for none of each other, and read the pause that stands; where two units make it at once, the second waits for the first; and one that takes it alone waits for those that share it, and they for it.
///
/// Scenario: a unit shares the row of an organisation that has none, and is kept. Two units share it at once, and a third asks for it alone; once the third waits, the two are kept, and the third keeps a pause; a fourth unit asks to share the row, and once it waits, the third is kept.
///
/// Expected behavior:
/// - the first unit, and each of the two, read no pause;
/// - the third waits until the two are kept, and reads none;
/// - the fourth waits for the third, and reads its pause.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn units_that_share_the_organisations_row_wait_for_a_pause_alone<S: Stores>(stores: &S) {
    let (pools, pause) = (stores.pools(), a_pause());
    let shared = async || {
        let unit = stores.begin(at(1, 0)).await;
        sure(pools.share_organisation(unit).await, "share_organisation")
    };
    let (unit, none) = shared().await;
    stores.finish(unit).await;

    let (one, first) = shared().await;
    let (two, second) = shared().await;
    let alone = stores.begin(at(2, 0)).await;
    let (locked, ()) = stores
        .both(pools.lock_organisation(alone), async {
            stores.waiting().await;
            stores.finish(one).await;
            stores.waiting().await;
            stores.finish(two).await;
        })
        .await;
    let (unit, third) = sure(locked, "lock_organisation");
    let unit = sure(pools.keep_pause(unit, Some(&pause)).await, "keep_pause");
    let ((_, fourth), ()) = stores
        .both(shared(), async {
            stores.waiting().await;
            stores.finish(unit).await;
        })
        .await;
    let stands = paused(stores, &organisation(ORGANISATION)).await;

    assert_eq!([none, first, second, third], [None, None, None, None]);
    assert_eq!([fourth, stands], [Some(pause.clone()), Some(pause)]);
}
