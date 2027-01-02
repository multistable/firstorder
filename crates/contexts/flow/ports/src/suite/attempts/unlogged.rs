// SPDX-License-Identifier: Apache-2.0
//! The clauses of the readers' side: what no line (of the log) says of a card, and what an organisation's pause has yet to stop, are read as the store keeps them, each organisation's its own, and in a unit of that organisation alone.

use flow_domain::{Attempt, KeptAttempt, LEASE_SECONDS, Pause, PoolHeard, Slots, Unlogged};
use wire::Time;
use wire::access::OrganisationId;
use wire::flow::{Since, WorkOrder};

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, a_pause, at, by_token, card, engine, fenced, order, organisation, ready,
    sure, turn,
};
use crate::{Attempts, Failure, NOT_THE_ATTEMPTS_ORGANISATIONS, Readers, Store};

/// Returns what is unlogged of the card 1 of the organisation `id`, as a unit of its reader's reads it.
async fn read<S: Stores>(stores: &S, id: &OrganisationId) -> Unlogged {
    let unit = stores.begin_for_a_host(id).await;
    let read = stores.readers_of(id).unlogged(unit, card(1)).await;
    let (unit, unlogged) = sure(read, "unlogged");
    stores.finish(unit).await;
    unlogged
}

/// Returns `order`'s attempt as kept, which is as `is` says, and was last heard of at `heard`.
fn kept(order: &WorkOrder, is: Attempt, heard: Option<Time>) -> KeptAttempt {
    KeptAttempt {
        attempt: order.attempt_ref(),
        is,
        heard,
        stopped: None,
        spent: None,
    }
}

/// Returns a pool with `build` slots of a build, which no runner registered with.
fn unheard(build: u16) -> PoolHeard {
    PoolHeard {
        slots: Slots {
            build,
            investigate: 0,
        },
        heard: None,
    }
}

/// Returns since when [`a_pause`] stands, and by which line (of the log).
fn paused() -> Since {
    let pause = a_pause();
    Since {
        at: pause.since,
        line: Some(pause.line),
    }
}

/// What no line says of a card is read as it stands, once each of it is kept: the engine's lease, since when the card fails, the organisation's pause, the pool that an offer goes to, and the attempt offered last, with its own pool and when its claim lapsed.
///
/// Scenario: what is unlogged of the card 1 is read before anything is kept; after a lease is claimed at 0 s; after a unit at 2 s keeps the card as failing since 2 s and due at 12 s; after the pool `first`, of 2 slots, and then `second`, of 3, are made; after the organisation is paused since 1 s and 7 µs, by its line 41; after the attempt of the card's turn 1 is offered to `second` at 1 s; after it is claimed; and after its claim lapses at 3 s and 7 µs.
///
/// Expected behavior:
/// - the first says nothing;
/// - each later one adds what was kept before it, to the microsecond: that the lease runs out 45 s after its claim, since when the card fails, `first`'s slots, and since when the organisation is paused and by which line;
/// - once the attempt is offered, the pool is `second`, with 3 slots, and the time is that of the offer; once it is claimed, it is kept as claimed, with the same time and pool; and once its claim lapsed, it is leaving, and that time is told beside the others.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn what_no_line_says_of_a_card_is_read_as_the_store_keeps_it<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let mut met = vec![read(stores, &ours).await];
    let number = engine(stores, at(0, 0)).await;
    met.push(read(stores, &ours).await);
    let unit = fenced(stores, at(2, 0), number).await;
    let store = stores.store();
    let failing = store.keep_failing(unit, card(1), at(2, 0), at(12, 0));
    stores.finish(sure(failing.await, "keep_failing")).await;
    met.push(read(stores, &ours).await);
    stores.make_pool(&ours, &by_token("first", 2)).await;
    stores.make_pool(&ours, &by_token("second", 3)).await;
    met.push(read(stores, &ours).await);
    stores.make_pause(&ours, Some(&a_pause())).await;
    met.push(read(stores, &ours).await);
    let order = WorkOrder {
        pool: by_token("second", 3).id,
        ..order(ORGANISATION, 1, 1, 1)
    };
    stores.make_offer(&order, at(1, 0)).await;
    met.push(read(stores, &ours).await);
    stores.take_attempt(&ours, card(1), turn(1)).await;
    met.push(read(stores, &ours).await);
    let unit = ready(stores, &ours, at(3, 7), number, card(1)).await;
    let attempts = stores.attempts();
    let lapsed = attempts.keep_lapsed(unit, card(1), turn(1), at(3, 7)).await;
    stores.finish(sure(lapsed, "keep_lapsed")).await;
    met.push(read(stores, &ours).await);

    let nothing = Unlogged::default();
    let leased = Unlogged {
        leased_until: Some(at(0, 0).plus_seconds(LEASE_SECONDS)),
        ..nothing.clone()
    };
    let failing = Unlogged {
        failing_since: Some(at(2, 0)),
        ..leased.clone()
    };
    let pooled = Unlogged {
        pool: Some(unheard(2)),
        ..failing.clone()
    };
    let paused = Unlogged {
        paused_since: Some(paused()),
        ..pooled.clone()
    };
    let offered = Unlogged {
        kept: vec![kept(&order, Attempt::Offered, None)],
        offered: Some(at(1, 0)),
        pool: Some(unheard(3)),
        ..paused.clone()
    };
    let claimed = Unlogged {
        kept: vec![kept(&order, Attempt::Claimed, Some(at(1, 0)))],
        ..offered.clone()
    };
    let lapsed = Unlogged {
        kept: vec![kept(&order, Attempt::Leaving, Some(at(1, 0)))],
        lapsed: Some(at(3, 7)),
        ..claimed.clone()
    };
    assert_eq!(
        met,
        [
            nothing, leased, failing, pooled, paused, offered, claimed, lapsed
        ]
    );
}

/// What is unlogged of a card is read in its own organisation alone, where another keeps an attempt, a pool and a pause under the same card's id; and a unit that is not bound to the store's organisation is misused.
///
/// Scenario: the pool `first`, a pause and an offered attempt of the card 1 are kept in `beta`, and none in `acme`; what is unlogged of the card 1 is read in each. Then `acme`'s readers' side is asked in a unit of `beta`, and in one bound to no organisation.
///
/// Expected behavior:
/// - `acme`'s says nothing, and `beta`'s says all three;
/// - each unit that is not `acme`'s is misused, as no unit of the store's organisation.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn what_no_line_says_of_a_card_is_read_in_its_own_organisation_alone<S: Stores>(
    stores: &S,
) {
    let (ours, theirs) = (organisation(ORGANISATION), organisation(OTHER));
    let order = WorkOrder {
        pool: by_token("first", 2).id,
        ..order(OTHER, 1, 1, 1)
    };
    stores.make_pool(&theirs, &by_token("first", 2)).await;
    stores.make_pause(&theirs, Some(&a_pause())).await;
    stores.make_offer(&order, at(1, 0)).await;

    let met = [read(stores, &ours).await, read(stores, &theirs).await];
    let readers = stores.readers_of(&ours);
    let another = stores.begin_for_a_host(&theirs).await;
    let another = readers.unlogged(another, card(1)).await.err();
    let unbound = stores.unbound().await;
    let unbound = readers.unlogged(unbound, card(1)).await.err();

    let kept = Unlogged {
        kept: vec![kept(&order, Attempt::Offered, None)],
        offered: Some(at(1, 0)),
        lapsed: None,
        reported: None,
        pool: Some(unheard(2)),
        paused_since: Some(paused()),
        failing_since: None,
        leased_until: None,
    };
    assert_eq!(met, [Unlogged::default(), kept]);
    let misused = Some(Failure::Misused(NOT_THE_ATTEMPTS_ORGANISATIONS));
    assert_eq!([another, unbound], [misused.clone(), misused]);
}

/// Returns the pause that stands in the organisation `id`, with how many attempts it has yet to stop, as a unit of its reader's reads it.
async fn standing<S: Stores>(stores: &S, id: &OrganisationId) -> Option<(Pause, u64)> {
    let unit = stores.begin_for_a_host(id).await;
    let read = stores.readers_of(id).standing(unit).await;
    let (unit, standing) = sure(read, "standing");
    stores.finish(unit).await;
    standing
}

/// What an organisation's pause has yet to stop is each attempt of its own that a pool claimed and that is not known to be gone, one whose claim lapsed among them, and no offer that no pool claimed; and while it is not paused, nothing is told of either.
///
/// Scenario: attempts of the cards 1, 2, 3 and 4 are offered in `acme`, and one of the card 1 in `beta`, and each but that of `acme`'s card 4 is claimed. Then the claim of the card 2's lapses, and the card 3's is known to be gone. The pause of `acme` is read before it is paused, once it is, and once it is resumed; and that of `beta`, which nobody paused, while `acme`'s stands. Then `acme`'s readers' side is asked in a unit of `beta`.
///
/// Expected behavior:
/// - before the pause and after its end `acme` has none, and `beta` has none throughout;
/// - while it stands it is told whole, with two attempts yet to stop, those of the cards 1 and 2;
/// - the unit that is not `acme`'s is misused, as no unit of the store's organisation.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn what_has_yet_to_stop_is_what_a_pool_claimed<S: Stores>(stores: &S) {
    let (ours, theirs) = (organisation(ORGANISATION), organisation(OTHER));
    let number = engine(stores, at(0, 0)).await;
    for n in 1..=4 {
        let order = order(ORGANISATION, n, 1, 1);
        stores.make_offer(&order, at(1, 0)).await;
    }
    stores.make_offer(&order(OTHER, 1, 1, 1), at(1, 0)).await;
    for (id, n) in [(&ours, 1), (&ours, 2), (&ours, 3), (&theirs, 1)] {
        stores.take_attempt(id, card(n), turn(1)).await;
    }
    let attempts = stores.attempts();
    let unit = ready(stores, &ours, at(2, 0), number, card(2)).await;
    let lapsed = attempts.keep_lapsed(unit, card(2), turn(1), at(2, 0)).await;
    stores.finish(sure(lapsed, "keep_lapsed")).await;
    let unit = ready(stores, &ours, at(2, 0), number, card(3)).await;
    let gone = order(ORGANISATION, 3, 1, 1).attempt_ref();
    let removed = attempts.remove_gone(unit, gone).await;
    stores.finish(sure(removed, "remove_gone")).await;

    let before = standing(stores, &ours).await;
    stores.make_pause(&ours, Some(&a_pause())).await;
    let paused = standing(stores, &ours).await;
    let beside = standing(stores, &theirs).await;
    stores.make_pause(&ours, None).await;
    let after = standing(stores, &ours).await;
    let another = stores.begin_for_a_host(&theirs).await;
    let another = stores.readers_of(&ours).standing(another).await.err();

    assert_eq!(paused, Some((a_pause(), 2)));
    assert_eq!([before, beside, after], [None, None, None]);
    let misused = Failure::Misused(NOT_THE_ATTEMPTS_ORGANISATIONS);
    assert_eq!(another, Some(misused));
}
