// SPDX-License-Identifier: Apache-2.0
//! The least time that Postgres keeps: a due time at it is kept, and one before it is refused where it is given, never kept and then read as `Corrupt`; so are a claim and a renewal whose time is before it.

use std::num::NonZeroU16;

use flow_ports::suite::{Stores, at, card};
use flow_ports::{Cell, Failure, Store};
use jiff::Timestamp;
use wire::Time;
use wire::board::Seq;

use crate::empty::Empty;

/// The least time that Postgres keeps, 24 November 4714 BC, 00:00:00 UTC, in microseconds since the Unix epoch.
const LEAST: i64 = -210_866_803_200_000_000;

/// A due time at the least time that Postgres keeps is kept, and a time before it is `Misused` wherever it is given, and keeps nothing.
///
/// Scenario: the cell's side claims a lease at 0 s. A unit at 1 s is fenced for it, keeps the card 1 due at 24 November 4714 BC, 00:00:00 UTC, and reads it back. Units at 1 s, each fenced, are given one microsecond before that time: the card 2 kept due at it; the card 2 made due at it, through the line 1; and the cards due are read by it, and by the least time that a time holds; and the cell's side reads by it which organisations hold cards due. A last unit reads the card 2's due time and the engine's place.
///
/// Expected behavior:
/// - the card 1 is due at the least time that Postgres keeps;
/// - each call given a time before it is `Misused`;
/// - the card 2 is due at no time, and the engine's place is none.
#[tokio::test]
async fn a_time_before_the_least_that_postgres_keeps_is_refused_where_it_is_given() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let (least, before) = (time(LEAST), time(LEAST - 1));
    let number = empty.cell(at(0, 0)).claim().await.unwrap().unwrap().number;
    let unit = store
        .fence(empty.begin(at(1, 0)).await, number)
        .await
        .unwrap();
    let unit = store.keep_due(unit, card(1), Some(least)).await.unwrap();
    let (unit, kept) = store.due_at(unit, card(1)).await.unwrap();
    empty.finish(unit).await;

    let unit = store
        .fence(empty.begin(at(1, 0)).await, number)
        .await
        .unwrap();
    let as_kept = store.keep_due(unit, card(2), Some(before)).await.err();
    let unit = store
        .fence(empty.begin(at(1, 0)).await, number)
        .await
        .unwrap();
    let line = Seq::new(1).unwrap();
    let as_marked = store.mark_due(unit, &[card(2)], before, line).await.err();
    let ten = NonZeroU16::new(10).unwrap();
    let read = store.due(before, ten).await.err();
    let read_by_the_least = store.due(Time::from(Timestamp::MIN), ten).await.err();
    let across = empty.cell(at(1, 0)).organisations_due(before).await.err();
    let unit = store
        .fence(empty.begin(at(1, 0)).await, number)
        .await
        .unwrap();
    let (unit, after) = store.due_at(unit, card(2)).await.unwrap();
    let (_, place) = store.place(unit).await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(kept, Some(least));
    for each in [as_kept, as_marked, read, read_by_the_least, across] {
        assert!(matches!(each, Some(Failure::Misused(_))), "{each:?}");
    }
    assert_eq!((after, place), (None, None));
}

/// Returns the time `micros` microseconds after the Unix epoch.
fn time(micros: i64) -> Time {
    Time::from(Timestamp::from_microsecond(micros).unwrap())
}

/// A claim and a renewal whose time is before the least that Postgres keeps are `Misused`, and keep nothing, by the cell's side and in a unit of an organisation's alike.
///
/// Scenario: the cell's side claims a lease at 0 s. At one microsecond before 24 November 4714 BC, 00:00:00 UTC, the cell's side claims the lease and renews it, and so does a unit of the suite's organisation, each its own unit; the cell's side then renews it at 1 s.
///
/// Expected behavior:
/// - the four claims and renewals before the least are each `Misused`;
/// - the lease still lasts until 45 s: the renewal at 1 s makes it last until 46 s.
#[tokio::test]
async fn a_claim_and_a_renewal_in_a_unit_before_the_least_are_misused() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let number = empty.cell(at(0, 0)).claim().await.unwrap().unwrap().number;

    let early = empty.cell(time(LEAST - 1));
    let (cell_claim, cell_renewal) = (early.claim().await.err(), early.renew(number).await.err());
    let unit = empty.begin(time(LEAST - 1)).await;
    let claim = store.claim(unit).await.err();
    let unit = empty.begin(time(LEAST - 1)).await;
    let renewal = store.renew(unit, number).await.err();
    let until = empty.cell(at(1, 0)).renew(number).await.unwrap();
    empty.remove().await.unwrap();

    for each in [cell_claim, cell_renewal, claim, renewal] {
        assert!(matches!(each, Some(Failure::Misused(_))), "{each:?}");
    }
    assert_eq!(until, Some(at(46, 0)));
}
