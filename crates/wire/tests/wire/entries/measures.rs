// SPDX-License-Identifier: Apache-2.0
//! What an entry measures: a line's number and a size, each within its bounds, an instant, and the wait between two.

use std::num::NonZeroU64;

use firstorder_wire::Time;
use firstorder_wire::board::{Bytes, GREATEST_EXACT, Seq};
use jiff::Timestamp;
use serde_json::json;

/// A line's number is made from 1 to 2^53 − 1, a size up to 2^53 − 1, and an instant passes to and from jiff's.
///
/// Scenario: a line's number is made from 0, from 3, and at 2^53 − 1 and past it; a size at 2^53 − 1 and past it; an instant is made from jiff's instant and turned back.
///
/// Expected behavior:
/// - 0 makes none, and 3 makes the number 3, which is written `3`;
/// - 2^53 − 1 makes a number and a size, and 2^53 makes neither;
/// - the instant comes back as it went, and is written `2026-12-19T08:00:00Z`.
#[test]
fn a_seq_and_a_size_are_made_within_their_bounds_and_a_time_passes_to_and_from_jiff() {
    let at = Timestamp::constant(1_797_667_200, 0);
    let seq = Seq::new(3).unwrap();
    let time = Time::from(at);

    assert_eq!(Seq::new(0), None);
    assert_eq!(seq.get(), NonZeroU64::new(3).unwrap());
    assert_eq!(serde_json::to_value(seq).unwrap(), json!(3));
    assert_eq!(
        Seq::new(GREATEST_EXACT).map(Seq::get),
        NonZeroU64::new(GREATEST_EXACT)
    );
    assert_eq!(Seq::new(GREATEST_EXACT + 1), None);
    assert_eq!(
        Bytes::new(GREATEST_EXACT).map(Bytes::get),
        Some(GREATEST_EXACT)
    );
    assert_eq!(Bytes::new(GREATEST_EXACT + 1), None);
    assert_eq!(Timestamp::from(time), at);
    assert_eq!(
        serde_json::to_value(time).unwrap(),
        json!("2026-12-19T08:00:00Z")
    );
}

/// An instant is written as text exactly as its JSON holds it, with no quotes.
///
/// Scenario: an instant of whole seconds, one that ends on a microsecond, one a nanosecond before 1970, and the least and the greatest that jiff holds, are each written as text and as JSON.
///
/// Expected behavior:
/// - each text is the one that its JSON holds;
/// - the first is `2026-12-19T08:00:00Z`, and the second `2026-12-19T08:00:00.000001Z`.
#[test]
fn an_instants_text_is_what_its_json_holds() {
    let whole = Time::from(Timestamp::constant(1_797_667_200, 0));
    let finer = Time::from(Timestamp::constant(1_797_667_200, 1_000));
    let before = Time::from(Timestamp::constant(0, -1));
    let bounds = [Timestamp::MIN, Timestamp::MAX].map(Time::from);

    for time in [whole, finer, before].into_iter().chain(bounds) {
        assert_eq!(
            json!(time.to_string()),
            serde_json::to_value(time).unwrap(),
            "{time:?}"
        );
    }
    assert_eq!(whole.to_string(), "2026-12-19T08:00:00Z");
    assert_eq!(finer.to_string(), "2026-12-19T08:00:00.000001Z");
}

/// A line's number is the same number as a store's column holds it, a signed one of 64 bits, from the least to the greatest.
///
/// Scenario: the numbers 1, 3 and 2^53 − 1 are each turned into a column's number.
///
/// Expected behavior:
/// - they are 1, 3 and 9007199254740991.
#[test]
fn a_seq_is_the_same_number_in_a_stores_column() {
    let column = |n: u64| i64::from(Seq::new(n).unwrap());

    assert_eq!(
        [column(1), column(3), column(GREATEST_EXACT)],
        [1, 3, 9_007_199_254_740_991]
    );
}

/// A wait is measured between two instants in whole seconds, either way round.
///
/// Scenario: a card is closed at one instant; the wait is measured from it to a day and half a second later, and from that later instant back to it.
///
/// Expected behavior:
/// - forward, the wait is 86 400 seconds, the half second dropped;
/// - backward, it is −86 400.
#[test]
fn a_wait_is_measured_in_whole_seconds_either_way_round() {
    let closed = Time::from(Timestamp::constant(1_797_667_200, 0));
    let later = Time::from(Timestamp::constant(1_797_753_600, 500_000_000));

    assert_eq!(later.seconds_since(closed), 86_400);
    assert_eq!(closed.seconds_since(later), -86_400);
}
