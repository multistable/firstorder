// SPDX-License-Identifier: Apache-2.0
//! An effect of which no try can begin, since the unit that is to begin one fails: it is put off as a card that fails is, and holds back no other.

use std::collections::BTreeMap;

use flow_processes::{Rotation, Tried, beat};
use landing_application::testing::{found, pull};
use wire::landing::PullState;

use super::super::{Both, at, each};
use super::{again, linked, scripted};

/// Effects of which no try can begin hold back no other past the second beat, though there are as many as a beat performs and they were due first: each one's failure is kept, and puts it off.
///
/// Scenario: an engine claims a lease at 0 s. Ten cards owe the reading of a pull each from 8 s, and an eleventh from 9 s, whose pull the forge holds open; the first line of each of the ten is then written by hand as one that does not read. The engine beats at 10 s and at 11 s.
///
/// Expected behavior:
/// - the first beat performs the effects of the ten, whose first unit fails as it reads the card's log, and keeps each failure;
/// - each of the ten has been failing since 10 s, has had no try, and is due at 20 s;
/// - the second beat performs the eleventh's alone, and the forge is asked for its pull and no other.
#[tokio::test]
async fn ten_effects_that_no_try_can_begin_hold_back_no_other_past_the_second_beat() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let cards = both.created(5, 11).await;
    let (unread, waiting) = (&cards[..10], cards[10]);
    let links: Vec<_> = cards
        .iter()
        .zip(1..)
        .map(|(card, n)| linked(*card, n))
        .collect();
    both.written(6, &links).await;
    both.follow(7, lease, 100).await;
    for card in unread {
        both.advanced(8, lease, *card).await;
    }
    both.advanced(9, lease, waiting).await;
    both.empty
        .kept("UPDATE events SET body = '{}' WHERE seq <= 10")
        .await
        .unwrap();
    let forge = scripted(vec![(11, Ok(found(11, PullState::Open)))]);

    let (mut mine, mut rest, mut rotation) = (Some(lease), None, Rotation::default());
    let mut beats = Vec::new();
    for seconds in [10, 11] {
        let engine = both.engine(seconds, &forge);
        let beaten = beat(&engine, &mut mine, &mut rest, &mut rotation).await;
        let [(_, worked)] = <[_; 1]>::try_from(each(beaten)).unwrap();
        beats.push(worked.performed.unwrap());
    }
    let put_off = both.owed(20).await;
    both.remove().await;

    // Effects of one time are read by their own ids, which the store gives, so that each is told by its card.
    let failed: BTreeMap<_, _> = beats[0]
        .iter()
        .map(|tried| {
            let why = tried.became.as_ref().unwrap_err();
            (tried.card, (why.failure.code(), why.unkept.clone()))
        })
        .collect();
    let corrupt = unread.iter().map(|card| (*card, ("board_corrupt", None)));
    assert_eq!((beats[0].len(), failed), (10, corrupt.collect()));
    let performed = Tried {
        card: waiting,
        became: Ok(again(911)),
        rest: None,
    };
    assert_eq!(beats[1], [performed]);
    assert_eq!(forge.asked(), [vec![pull(11)]]);
    let kept: BTreeMap<_, _> = put_off
        .iter()
        .map(|kept| (kept.card, (kept.due, kept.failing_since, kept.tries)))
        .collect();
    let failing = unread.iter().map(|card| (*card, (at(20), Some(at(10)), 0)));
    assert_eq!((put_off.len(), kept), (10, failing.collect()));
}
