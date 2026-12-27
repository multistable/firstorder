// SPDX-License-Identifier: Apache-2.0
//! The clauses of the inbox: an arrival is kept once, whenever it is told again; each organisation's are numbered from 1 with none left out, one unit after another; they are read in order and taken once; one taken in a unit that was dropped stands whole; the cell's side reads each organisation's newest; and a call out of order, or in another organisation's unit, is misused.

use std::num::NonZeroU32;

use wire::access::OrganisationId;
use wire::board::CardId;
use wire::flow::{AttemptNumber, AttemptRef, TurnNumber};

use crate::suite::Stores;
use crate::suite::given::{OTHER, case, organisation, sure};
use crate::{
    Arrival, ArrivalKind, ArrivalNumber, Cell, Failure, Inbox, KeptArrival, NOT_ITS_ORGANISATIONS,
    Store, TraceContext,
};

/// The organisation of a clause that names one alone.
const ACME: &str = "acme";

/// A trace's line, as its teller sends it.
const TRACE: &str = "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01";

/// One thing told twice is one arrival, whether the second comes in the same unit, in a later one, or once the first was taken: the first stands as it was kept, and the repeat draws no number.
///
/// Scenario: a unit of `acme` keeps that the attempt 1 of the card 1's turn 1 was claimed, the same again with another body, and that the attempt is gone; a second unit keeps the claim again, that the attempt was given back, and the claims of the turn's attempt 2, of the card's turn 2 and of the card 2's first attempt. The arrivals are read. Then the first is taken, a unit keeps the claim again and the claim of the card 3, and they are read again.
///
/// Expected behavior:
/// - the claim is read once, with its first body and the number 1, and each of the others, of another kind, attempt, turn or card, has the next number;
/// - once the first is taken, it is read no more, the claim told again is not kept, and the card 3's claim has the number after the last.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_arrival_told_again_is_the_one_kept_first_and_draws_no_number<S: Stores>(
    stores: &S,
) {
    let acme = organisation(ACME);
    let store = stores.store_of(&acme);
    let taking = stores.taking_of(&acme);
    let claimed = |of, body| told(ArrivalKind::Claimed, of, body);
    let first = [
        claimed((1, 1, 1), "claimed"),
        claimed((1, 1, 1), "again in the unit"),
        told(ArrivalKind::Gone, (1, 1, 1), "gone"),
    ];
    let second = [
        claimed((1, 1, 1), "again in a later unit"),
        told(ArrivalKind::Return, (1, 1, 1), "returned"),
        claimed((1, 1, 2), "attempt 2"),
        claimed((1, 2, 1), "turn 2"),
        claimed((2, 1, 1), "card 2"),
    ];
    sure(kept(&store, &first).await, "keep_arrivals");
    sure(kept(&store, &second).await, "keep_arrivals");

    let before = waiting(&taking).await;
    sure(taken(&taking, 1).await, "take_arrival");
    let third = [
        claimed((1, 1, 1), "again once taken"),
        claimed((3, 1, 1), "card 3"),
    ];
    sure(kept(&store, &third).await, "keep_arrivals");
    let after = waiting(&taking).await;

    let others = [
        (2, "gone"),
        (3, "returned"),
        (4, "attempt 2"),
        (5, "turn 2"),
        (6, "card 2"),
    ];
    assert_eq!(before, numbered(&[&[(1, "claimed")], &others[..]].concat()));
    assert_eq!(after, numbered(&[&others[..], &[(7, "card 3")]].concat()));
}

/// Each organisation's arrivals are numbered from 1 with no number left out, whatever another organisation keeps between them and whatever unit is dropped; and one key may name an arrival in each of two.
///
/// Scenario: a unit of `acme` keeps the card 1's claim; one of `beta` keeps the claims of the cards 1 and 2; one of `acme` keeps the card 2's and is dropped; one of `acme` keeps the card 3's, and one of `beta` too. Each organisation's arrivals are read.
///
/// Expected behavior:
/// - `acme`'s are the card 1's, numbered 1, and the card 3's, numbered 2;
/// - `beta`'s are the cards 1's, 2's and 3's, numbered 1, 2 and 3.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn each_organisation_numbers_its_arrivals_from_one_with_none_left_out<S: Stores>(
    stores: &S,
) {
    let (acme, beta) = (organisation(ACME), organisation(OTHER));
    let (ours, theirs) = (stores.store_of(&acme), stores.store_of(&beta));
    sure(kept(&ours, &[claim(1, "ours 1")]).await, "keep_arrivals");
    let both = [claim(1, "theirs 1"), claim(2, "theirs 2")];
    sure(kept(&theirs, &both).await, "keep_arrivals");
    let unit = sure(ours.begin().await, "begin");
    drop(sure(
        ours.keep_arrivals(unit, &[claim(2, "dropped")]).await,
        "keep_arrivals",
    ));
    sure(kept(&ours, &[claim(3, "ours 3")]).await, "keep_arrivals");
    sure(
        kept(&theirs, &[claim(3, "theirs 3")]).await,
        "keep_arrivals",
    );

    let read = (
        waiting(&stores.taking_of(&acme)).await,
        waiting(&stores.taking_of(&beta)).await,
    );

    assert_eq!(read.0, numbered(&[(1, "ours 1"), (2, "ours 3")]));
    assert_eq!(
        read.1,
        numbered(&[(1, "theirs 1"), (2, "theirs 2"), (3, "theirs 3")])
    );
}

/// Of two units at once that keep arrivals of one organisation, the second waits for the first, finds what it kept and numbers on from it; a unit of another organisation waits for neither.
///
/// Scenario: a unit of `acme` keeps the card 1's claim, and holds its newest number; while it holds it, a unit of `beta` keeps the card 1's claim and finishes; then a second unit of `acme` keeps the card 1's claim with another body and the card 2's, and the first finishes once the second waits.
///
/// Expected behavior:
/// - `beta`'s unit is kept while `acme`'s first still holds its number, where a wait for it would end `Busy`;
/// - the second unit waits, which the store's tests see, and is kept;
/// - `acme`'s arrivals are the first unit's claim, numbered 1, and the card 2's, numbered 2.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_second_unit_that_keeps_an_arrival_waits_and_numbers_on_from_the_first<S: Stores>(
    stores: &S,
) {
    let acme = organisation(ACME);
    let (first, second) = (stores.store_of(&acme), stores.store_of(&acme));
    let theirs = stores.store_of(&organisation(OTHER));
    let unit = sure(first.begin().await, "begin");
    let holding = sure(
        first.keep_arrivals(unit, &[claim(1, "the first's")]).await,
        "keep_arrivals",
    );
    let other = kept(&theirs, &[claim(1, "beta's")]).await;

    let later = [claim(1, "the second's"), claim(2, "card 2")];
    let (waited, finished) = stores
        .both(kept(&second, &later), async {
            stores.waiting().await;
            first.finish(holding).await
        })
        .await;
    let read = waiting(&stores.taking_of(&acme)).await;

    assert_eq!((other, waited, finished), (Ok(()), Ok(()), Ok(())));
    assert_eq!(read, numbered(&[(1, "the first's"), (2, "card 2")]));
}

/// Arrivals are read in the order of their numbers, past the one that the reader names, each whole; and each is taken once: a second taking is misused and keeps nothing.
///
/// Scenario: a unit of `acme` keeps the claims of the cards 1, 2 and 3, the first with its trace. A unit reads the first arrival and takes it, and takes it again. Another reads the first, takes it, reads the first again and finishes. Later units take the arrival 1 again, and the arrival 9, which was never kept; the arrivals past 2 are read, the arrival 3 is taken, and the arrivals are read.
///
/// Expected behavior:
/// - the first arrival is the card 1's claim, numbered 1, of its kind, with its body and its trace;
/// - the second taking in one unit is `Misused`, and that unit keeps nothing: the next unit reads the arrival 1 again;
/// - once a unit has taken it, that unit reads the arrival 2 first, and a later taking of the arrival 1 is `Misused`, as one of the arrival 9 is;
/// - past 2, the first is the arrival 3; once it is taken, the arrival 2 alone is left.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn arrivals_are_read_in_order_and_each_is_taken_once<S: Stores>(stores: &S) {
    let acme = organisation(ACME);
    let traced = Arrival::of_attempt(
        ArrivalKind::Claimed,
        attempt((1, 1, 1)),
        "card 1".to_owned(),
        TraceContext::read(TRACE),
    );
    let three = [traced, claim(2, "card 2"), claim(3, "card 3")];
    sure(kept(&stores.store_of(&acme), &three).await, "keep_arrivals");
    let store = stores.taking_of(&acme);

    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.now(unit).await, "now");
    let (unit, whole) = sure(store.next_arrival(unit, None).await, "next_arrival");
    let unit = sure(store.take_arrival(unit, number(1)).await, "take_arrival");
    let twice = store.take_arrival(unit, number(1)).await.err();
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.now(unit).await, "now");
    let (unit, again) = sure(store.next_arrival(unit, None).await, "next_arrival");
    let unit = sure(store.take_arrival(unit, number(1)).await, "take_arrival");
    let (unit, second) = sure(store.next_arrival(unit, None).await, "next_arrival");
    sure(store.finish(unit).await, "finish");
    let refused = [taken(&store, 1).await.err(), taken(&store, 9).await.err()];
    let past = next(&store, Some(number(2))).await;
    sure(taken(&store, 3).await, "take_arrival");
    let left = waiting(&store).await;

    let first = KeptArrival {
        number: number(1),
        kind: ArrivalKind::Claimed.into(),
        body: "card 1".to_owned(),
        trace: TraceContext::read(TRACE),
    };
    assert!(first.trace.is_some());
    assert_eq!((whole, again), (Some(first.clone()), Some(first)));
    assert_eq!(case(twice.as_ref()), Some("Misused"), "{twice:?}");
    assert_eq!(second.map(|kept| kept.body), Some("card 2".to_owned()));
    assert_eq!(
        refused.each_ref().map(|failure| case(failure.as_ref())),
        [Some("Misused"); 2],
        "{refused:?}"
    );
    assert_eq!(past.map(|kept| kept.number), Some(number(3)));
    assert_eq!(left, numbered(&[(2, "card 2")]));
}

/// An arrival taken in a unit that was dropped stands whole, as one that no unit took, and those after it are read and taken past it.
///
/// Scenario: a unit of `acme` keeps the claims of the cards 1 and 2. A unit takes the arrival 1 and is dropped; the first arrival is read; the first past it is read, and taken in a unit that finishes; then the first arrival is read once more, and the first past it.
///
/// Expected behavior:
/// - after the dropped unit, the first arrival is the card 1's claim, numbered 1, with its body;
/// - past it, the first is the card 2's, numbered 2, which is taken;
/// - then the arrival 1 is still the first, as it was, and none is past it.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_arrival_whose_unit_was_dropped_stands_and_the_next_is_taken_past_it<S: Stores>(
    stores: &S,
) {
    let acme = organisation(ACME);
    let two = [claim(1, "card 1"), claim(2, "card 2")];
    sure(kept(&stores.store_of(&acme), &two).await, "keep_arrivals");
    let store = stores.taking_of(&acme);
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.now(unit).await, "now");
    drop(sure(
        store.take_arrival(unit, number(1)).await,
        "take_arrival",
    ));

    let whole = next(&store, None).await;
    let past = next(&store, Some(number(1))).await;
    sure(taken(&store, 2).await, "take_arrival");
    let still = next(&store, None).await;
    let none = next(&store, Some(number(1))).await;

    let of = |n, body: &str| KeptArrival {
        number: number(n),
        kind: ArrivalKind::Claimed.into(),
        body: body.to_owned(),
        trace: None,
    };
    assert_eq!(whole, Some(of(1, "card 1")));
    assert_eq!(past, Some(of(2, "card 2")));
    assert_eq!((still, none), (whole, None));
}

/// The cell's side reads the number of every organisation's newest arrival, once and by the organisations' ids, of what units kept alone, taken or not, and waits for no unit that holds one.
///
/// Scenario: the cell's side reads the newest numbers before any arrival. Then `gamma` keeps one arrival, `beta` three and `acme` two, against the order of their ids; a unit takes `beta`'s arrival 3; and a unit of `acme` keeps a third and holds it while the cell's side reads them. The unit finishes, and they are read again.
///
/// Expected behavior:
/// - before any arrival, no organisation is read;
/// - then they are `acme`'s 2, `beta`'s 3 and `gamma`'s 1, each once, without the arrival that `acme`'s unit holds, for which the read does not wait;
/// - once the unit is kept, `acme`'s is 3, and the others' are as they were.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_cells_side_reads_every_organisations_newest_arrival<S: Stores>(stores: &S) {
    let cell = stores.cell();
    let before = newest(&cell).await;
    for (id, count) in [("gamma", 1), (OTHER, 3), (ACME, 2)] {
        let arrivals: Vec<Arrival> = (1..=count).map(|n| claim(n, "kept")).collect();
        let store = stores.store_of(&organisation(id));
        sure(kept(&store, &arrivals).await, "keep_arrivals");
    }
    let theirs = stores.taking_of(&organisation(OTHER));
    sure(taken(&theirs, 3).await, "take_arrival");
    let ours = stores.store_of(&organisation(ACME));
    let unit = sure(ours.begin().await, "begin");
    let holding = sure(
        ours.keep_arrivals(unit, &[claim(3, "held")]).await,
        "keep_arrivals",
    );
    let beside = newest(&cell).await;
    sure(ours.finish(holding).await, "finish");
    let after = newest(&cell).await;

    let of = |acme| [(ACME, acme), (OTHER, 3), ("gamma", 1)].map(|(id, n)| (organisation(id), n));
    assert_eq!(before, []);
    assert_eq!(beside, of(2));
    assert_eq!(after, of(3));
}

/// A call of the inbox out of the unit's order is `Misused`: an arrival taken before the unit's time was read, the time first read after an arrival was kept, an arrival kept after one was taken, and one taken after another of a greater number.
///
/// Scenario: `acme`'s inbox holds the claims of the cards 1 and 2. Fresh units make, each, one of those calls out of order, the last two of the store that takes; and then the arrivals are read.
///
/// Expected behavior:
/// - each call is `Misused`;
/// - both arrivals are still there, and no other.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_call_of_the_inbox_out_of_the_units_order_is_misused<S: Stores>(stores: &S) {
    let acme = organisation(ACME);
    let (keeping, taking) = (stores.store_of(&acme), stores.taking_of(&acme));
    let two = [claim(1, "card 1"), claim(2, "card 2")];
    sure(kept(&keeping, &two).await, "keep_arrivals");
    let mut met = Vec::new();

    let unit = sure(taking.begin().await, "begin");
    met.push(taking.take_arrival(unit, number(1)).await.err());
    let unit = sure(keeping.begin().await, "begin");
    let unit = sure(
        keeping.keep_arrivals(unit, &[claim(3, "card 3")]).await,
        "keep_arrivals",
    );
    met.push(keeping.now(unit).await.err());
    for call in ["keep_arrivals", "take_arrival"] {
        let unit = sure(taking.begin().await, "begin");
        let (unit, _) = sure(taking.now(unit).await, "now");
        let unit = sure(taking.take_arrival(unit, number(2)).await, "take_arrival");
        met.push(if call == "keep_arrivals" {
            let three = [claim(3, "card 3")];
            taking.keep_arrivals(unit, &three).await.err()
        } else {
            taking.take_arrival(unit, number(1)).await.err()
        });
    }
    let left = waiting(&taking).await;

    let cases: Vec<_> = met.iter().map(|failure| case(failure.as_ref())).collect();
    assert_eq!(cases, [Some("Misused"); 4], "{met:?}");
    assert_eq!(left, numbered(&[(1, "card 1"), (2, "card 2")]));
}

/// A call of the inbox in a unit of another organisation, or of none, is `Misused` by the store, and keeps nothing.
///
/// Scenario: `beta`'s inbox holds the card 1's claim. Each call of the inbox is made of `beta`'s store with a unit of `acme`'s store that has read its time, and with one bound to no organisation; and then each organisation's arrivals are read.
///
/// Expected behavior:
/// - each call is `Misused` of [`NOT_ITS_ORGANISATIONS`], the whole failure compared;
/// - `beta`'s arrival is still there, and `acme` has none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_call_of_the_inbox_in_another_organisations_unit_is_misused<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ACME), organisation(OTHER));
    let (ours, theirs) = (stores.store_of(&acme), stores.store_of(&beta));
    sure(kept(&theirs, &[claim(1, "beta's")]).await, "keep_arrivals");
    let two = [claim(2, "astray")];
    let mut met = Vec::new();
    for call in ["keep_arrivals", "next_arrival", "take_arrival"] {
        let unit = sure(ours.begin().await, "begin");
        let (timed, _) = sure(ours.now(unit).await, "now");
        for unit in [timed, stores.unbound().await] {
            met.push(match call {
                "keep_arrivals" => theirs.keep_arrivals(unit, &two).await.err(),
                "next_arrival" => theirs.next_arrival(unit, None).await.err(),
                _ => theirs.take_arrival(unit, number(1)).await.err(),
            });
        }
    }

    let left = (
        waiting(&stores.taking_of(&acme)).await,
        waiting(&stores.taking_of(&beta)).await,
    );

    assert_eq!(met, vec![Some(Failure::Misused(NOT_ITS_ORGANISATIONS)); 6]);
    assert_eq!(left, (Vec::new(), numbered(&[(1, "beta's")])));
}

/// Returns the attempt of a card, a turn and an attempt, by their numbers.
fn attempt((card, turn, attempt): (u8, u8, u8)) -> AttemptRef {
    let from_one = |n: u8| sure(NonZeroU32::new(n.into()).ok_or(n), "a number from 1");
    AttemptRef {
        card: CardId::numbered(card.into()),
        turn: TurnNumber::new(from_one(turn)),
        attempt: AttemptNumber::new(from_one(attempt)),
    }
}

/// Returns what a runner tells of the attempt `of`, by its card, its turn and its number: `kind`, with `body` and no trace.
fn told(kind: ArrivalKind, of: (u8, u8, u8), body: &str) -> Arrival {
    Arrival::of_attempt(kind, attempt(of), body.to_owned(), None)
}

/// Returns the claim of the first attempt of the card numbered `card`, with `body`.
fn claim(card: u8, body: &str) -> Arrival {
    told(ArrivalKind::Claimed, (card, 1, 1), body)
}

/// Returns the arrival's number `n`.
fn number(n: u64) -> ArrivalNumber {
    sure(ArrivalNumber::new(n).ok_or(n), "an arrival's number")
}

/// Returns `arrivals`, each a number and a body, as [`waiting`] returns them.
fn numbered(arrivals: &[(u64, &str)]) -> Vec<(u64, String)> {
    arrivals
        .iter()
        .map(|(n, body)| (*n, (*body).to_owned()))
        .collect()
}

/// Keeps `arrivals` in a unit of their own of `store`.
async fn kept<S: Inbox>(store: &S, arrivals: &[Arrival]) -> Result<(), Failure> {
    let unit = store.begin().await?;
    let unit = store.keep_arrivals(unit, arrivals).await?;
    store.finish(unit).await
}

/// Takes the arrival numbered `n` in a unit of its own of `store`.
async fn taken<S: Inbox>(store: &S, n: u64) -> Result<(), Failure> {
    let unit = store.begin().await?;
    let (unit, _) = store.now(unit).await?;
    let unit = store.take_arrival(unit, number(n)).await?;
    store.finish(unit).await
}

/// Returns the first arrival of `store` past `past` that no unit has taken, read in a unit that is then dropped.
async fn next<S: Inbox>(store: &S, past: Option<ArrivalNumber>) -> Option<KeptArrival> {
    let unit = sure(store.begin().await, "begin");
    sure(store.next_arrival(unit, past).await, "next_arrival").1
}

/// Returns the number and the body of each arrival of `store` that no unit has taken, as they are read one past another.
async fn waiting<S: Inbox>(store: &S) -> Vec<(u64, String)> {
    let mut found = Vec::new();
    let mut past = None;
    while let Some(kept) = next(store, past).await {
        past = Some(kept.number);
        found.push((kept.number.get().get(), kept.body));
    }
    found
}

/// Returns each organisation's newest arrival's number, as `cell` reads them and in its order.
async fn newest<C: Cell>(cell: &C) -> Vec<(OrganisationId, u64)> {
    sure(cell.newest_arrivals().await, "newest_arrivals")
        .into_iter()
        .map(|(id, number)| (id, number.get().get()))
        .collect()
}
