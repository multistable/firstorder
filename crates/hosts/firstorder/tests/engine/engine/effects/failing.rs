// SPDX-License-Identifier: Apache-2.0
//! An effect of which no try can begin, since the unit that is to begin one fails: it is put off as a card that fails is, and holds back no other. And an effect whose tries have failed for an hour: its card's log says so, once for each time from which they fail, whether the outside failed them or nothing settled them, and where the head of the log is busy as the line is to be written, the effect is put off without it.

use std::collections::BTreeMap;
use std::time::Duration;

use board_ports::Store as _;
use flow_application::{EffectKey, Failure, KeptEffect};
use flow_processes::{Calls, FailedTry, Rotation, Tried, beat};
use landing_application::testing::{found, pull};
use pg::Timeouts;
use wire::Open;
use wire::board::CardId;
use wire::flow::{EffectFailed, OwedAct};
use wire::landing::{ForgeFailure, PullState};
use wire::log::Event;

use super::super::advance::accepted;
use super::super::{Both, at, back};
use super::{Held, again, card_of, linked, scripted};

impl Both {
    /// Returns the lines (of the log) of `card` that say that an effect of its keeps failing, in order.
    pub(super) async fn told(&self, card: CardId) -> Vec<EffectFailed> {
        let mut told = Vec::new();
        for event in self.events(card).await {
            if let Event::EffectFailed(failed) = event {
                told.push(failed);
            }
        }
        told
    }
}

/// Returns the line that says that the reading of a card's pulls fails since `seconds`.
fn fails_since(seconds: u32) -> EffectFailed {
    EffectFailed {
        effect: Open::Known(OwedAct::ReadPulls),
        since: at(seconds),
    }
}

/// Effects of which no try can begin hold back no other past the second beat, though there are as many as the engine performs at once and they were due first: each one's failure is kept, and puts it off.
///
/// Scenario: an engine claims a lease at 0 s. Eight cards owe the reading of a pull each from 8 s, and a ninth from 9 s, whose pull the forge holds open; the first line of each of the eight is then written by hand as one that does not read. The engine beats at 10 s, and at 11 s, once the calls of its first beat came back.
///
/// Expected behavior:
/// - the first beat hands out the effects of the eight, whose first unit fails as it reads the card's log, and each failure is kept;
/// - each of the eight has been failing since 10 s, has had no try, and is due at 20 s;
/// - the second beat hands out the ninth's alone, and the forge is asked for its pull and no other.
#[tokio::test]
async fn eight_effects_that_no_try_can_begin_hold_back_no_other_past_the_second_beat() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let cards = both.created(5, 9).await;
    let (unread, waiting) = (&cards[..8], cards[8]);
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
        .kept("UPDATE events SET body = '{}' WHERE seq <= 8")
        .await
        .unwrap();
    let forge = scripted(vec![(9, Ok(found(9, PullState::Open)))]);

    let (mut mine, mut calls, mut rotation) = (Some(lease), Calls::default(), Rotation::default());
    let mut beats = Vec::new();
    for seconds in [10, 11] {
        let engine = both.engine(seconds, &forge);
        let beaten = beat(&engine, &mut mine, &mut calls, &mut rotation).await;
        beaten.unwrap();
        beats.push(back(&mut calls).await);
    }
    let put_off = both.owed(20).await;
    both.remove().await;

    // Effects of one time are read by their own ids, which the store gives, so that each is told by its card.
    let failed: BTreeMap<_, _> = beats[0]
        .iter()
        .map(|tried| {
            let why = tried.became.as_ref().unwrap_err();
            let kept = (why.failure.code(), why.unkept.clone());
            (card_of(tried.effect), kept)
        })
        .collect();
    let corrupt = unread.iter().map(|card| (*card, ("board_corrupt", None)));
    assert_eq!((beats[0].len(), failed), (8, corrupt.collect()));
    let performed = Tried {
        effect: EffectKey::ReadPulls(waiting),
        became: Ok(again(911)),
        rest: None,
    };
    assert_eq!(beats[1], [performed]);
    assert_eq!(forge.asked(), [vec![pull(9)]]);
    let kept: BTreeMap<_, _> = put_off
        .iter()
        .map(|kept| {
            let left = (kept.due, kept.failing_since, kept.tries);
            (card_of(kept.key), left)
        })
        .collect();
    let failing = unread.iter().map(|card| (*card, (at(20), Some(at(10)), 0)));
    assert_eq!((put_off.len(), kept), (8, failing.collect()));
}

/// The card's log says once that an effect's tries have failed for an hour, and says it again only of a failing that began after a try did what it was to do.
///
/// Scenario: a card owes the reading of pull 1 from 8 s. The effect is performed over a forge that does not answer at 10 s, at 3 609 s, at 4 600 s and at 5 600 s; then over one that answers at 6 600 s; and over the first again at 7 600 s and at 11 300 s. The card's log is read after each.
///
/// Expected behavior:
/// - a second before the hour, the log says nothing of it;
/// - at the first failure past the hour, it says that the reading of the card's pulls fails since 10 s, and at the next it says no more;
/// - the failure after the answer is told only once an hour has gone since it, as another line, with its own time.
#[tokio::test]
async fn an_effect_that_fails_for_an_hour_is_told_once_until_a_try_did_what_it_was_to_do() {
    let mut both = Both::create().await;
    let (_, made, effect) = both.owing_a_reading(&[1]).await;
    let failing = scripted(vec![(1, Err(ForgeFailure::Unreachable))]);
    let answers = scripted(vec![(1, Ok(found(1, PullState::Open)))]);

    let mut told = Vec::new();
    for (seconds, forge) in [
        (10, &failing),
        (3_609, &failing),
        (4_600, &failing),
        (5_600, &failing),
        (6_600, &answers),
        (7_600, &failing),
        (11_300, &failing),
    ] {
        both.tries(seconds, effect, forge).await.0.unwrap();
        told.push(both.told(made).await);
    }
    both.remove().await;

    let (first, both_times) = (
        vec![fails_since(10)],
        vec![fails_since(10), fails_since(7_600)],
    );
    assert_eq!(told[..2], [vec![], vec![]]);
    assert_eq!(told[2..6], vec![first; 4]);
    assert_eq!(told[6], both_times);
}

/// A try that nothing settled failed at its end, and the unit that begins the next try is the one that says so, once: an effect whose program dies in every try is told as any that fails.
///
/// Scenario: a card owes the reading of pull 1 from 8 s. The effect is performed over a forge that is held open at 10 s, at 3 700 s, at 4 800 s and at 5 900 s, and each call is dropped while it is, as where its program dies. The card's log is read after each.
///
/// Expected behavior:
/// - after the second try began, the log says nothing: the first failed at its end, 190 s, which is since when the effect fails;
/// - after the third began, it says that the reading of the card's pulls fails since 190 s, since the second failed at 3 880 s, more than an hour later;
/// - after the fourth, it says no more.
#[tokio::test]
async fn a_try_that_nothing_settled_is_told_by_the_unit_that_begins_the_next() {
    let mut both = Both::create().await;
    let (_, made, effect) = both.owing_a_reading(&[1]).await;
    let held = Held::holding(PullState::Open);

    let mut told = Vec::new();
    for seconds in [10, 3_700, 4_800, 5_900] {
        tokio::select! {
            performed = both.performs(seconds, effect, &held) => panic!("the forge answered: {performed:?}"),
            () = held.asked.notified() => {}
        }
        told.push(both.told(made).await);
    }
    both.remove().await;

    let line = vec![fails_since(190)];
    assert_eq!(told, [vec![], vec![], line.clone(), line]);
}

/// A try that nothing settled is told by the time at which it failed, its own end, and not by the later one of the unit that begins the next: the hour is counted to when the try failed, however long after that the next begins.
///
/// Scenario: a card owes the reading of pull 1 from 8 s. Its first try fails at 10 s, over a forge that does not answer; its second begins at 3 429 s and is lost, as where its program dies, so that it ends at 3 609 s, a second short of an hour after the first failed; and the next begins at 4 510 s, over a forge that answers. On another database the second begins at 3 430 s, and ends at the hour.
///
/// Expected behavior:
/// - of the one that ended a second short of the hour, the card's log says nothing, though more than an hour had passed as the next began;
/// - of the one that ended at the hour, it says that the reading of the card's pulls fails since 10 s;
/// - each next try is settled, and the effect is due again at the floor, 900 s after it.
#[tokio::test]
async fn a_lost_try_is_told_by_its_own_end() {
    let failing = scripted(vec![(1, Err(ForgeFailure::Unreachable))]);
    let answers = scripted(vec![(1, Ok(found(1, PullState::Open)))]);

    let mut told = Vec::new();
    for began in [3_429, 3_430] {
        let mut both = Both::create().await;
        let (_, made, effect) = both.owing_a_reading(&[1]).await;
        both.tries(10, effect, &failing).await.0.unwrap();
        both.lost(began, effect).await;
        let next = both.performs(4_510, effect, &answers).await;
        told.push((next, both.told(made).await));
        both.remove().await;
    }

    let settled = Ok(again(5_410));
    let at_the_hour = vec![fails_since(10)];
    assert_eq!(told, [(settled.clone(), vec![]), (settled, at_the_hour)]);
}

/// Where another unit holds the head of the organisation's log as the effect's line is to be written, the unit that was to write it keeps nothing: the one that settles a failed try leaves the try to its end, and the one that begins the next begins none, so that the effect is put off, and asks nobody. The line is written, once, by the next that can.
///
/// Scenario: a lock is waited for 200 ms. A card owes the reading of pull 1 from 8 s, and the effect is performed at 10 s over a forge that does not answer. Another unit accepts another card at 3 690 s, and stays open while the effect is performed at 3 700 s over the same forge, and while an engine beats at 4 800 s over one that answers. The unit ends, and an engine beats at 5 700 s.
///
/// Expected behavior:
/// - the performing at 3 700 s fails as the head is busy, and leaves the row with its second try, which ends at 3 880 s, and due 900 s after that;
/// - the call of the beat at 4 800 s comes back with the same failure, asks its forge nothing, and leaves the row with its two tries, due again 900 s later;
/// - the card's log says nothing of the failing until then, and once after the last beat, whose try is the third and is settled.
#[tokio::test]
async fn a_head_busy_as_the_line_is_to_be_written_puts_the_effect_off_without_a_try() {
    let mut both = Both::create_with(Timeouts {
        lock: Duration::from_millis(200),
        idle: Duration::from_secs(10),
    })
    .await;
    let (_, made, effect) = both.owing_a_reading(&[1]).await;
    let other = both.created(9, 1).await[0];
    let failing = scripted(vec![(1, Err(ForgeFailure::Unreachable))]);
    let answers = scripted(vec![(1, Ok(found(1, PullState::Open)))]);

    both.tries(10, effect, &failing).await.0.unwrap();
    let held = both.writing(3_690, &[accepted(other)]).await;
    let unsettled = both.tries(3_700, effect, &failing).await.0;
    let after_the_try = both.owing().await;
    let engine = both.engine(4_800, &answers);
    let (mut calls, rotation) = (Calls::default(), &mut Rotation::default());
    let beaten = beat(&engine, &mut None, &mut calls, rotation).await;
    beaten.unwrap();
    let came = back(&mut calls).await;
    let (after_the_beat, asked) = (both.owing().await, answers.asked().len());
    let untold = both.told(made).await;
    both.board(3_690).finish(held).await.unwrap();
    both.works_over(None, &[5_700], &answers).await;
    let (told, last) = (both.told(made).await, both.owing().await);
    both.remove().await;

    let stands = KeptEffect {
        tries: 2,
        due: at(4_780),
        ends: Some(at(3_880)),
        failing_since: Some(at(10)),
        ..effect
    };
    assert_eq!((unsettled, after_the_try), (Err(Failure::HeadBusy), stands));
    let busy = Tried {
        effect: effect.key,
        became: Err(FailedTry {
            failure: Failure::HeadBusy,
            unkept: None,
        }),
        rest: None,
    };
    assert_eq!((came, asked), (vec![busy], 0));
    let put_off = KeptEffect {
        due: at(5_700),
        ..stands
    };
    assert_eq!((after_the_beat, untold), (put_off, vec![]));
    let settled = KeptEffect {
        tries: 3,
        due: at(6_600),
        ..effect
    };
    assert_eq!((told, last), (vec![fails_since(10)], settled));
}

/// The card's log is read for the line only once the effect's tries have failed for an hour, so that a failure before it costs no read more than any try.
///
/// Scenario: a card comes to owe the reading of pull 1 at 6 s. An engine beats at 10 s and at 100 s over a forge that does not answer, and another at 4 000 s, and each call that the beats at 100 s and at 4 000 s make of the stores is counted.
///
/// Expected behavior:
/// - at 100 s the card's log is read twice, by the unit that begins the try and by the one that settles it, and nothing is written there;
/// - at 4 000 s it is read once more, and the line is written.
#[tokio::test]
async fn the_log_is_read_for_the_line_only_once_the_hour_has_passed() {
    let mut both = Both::create().await;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[linked(made, 1)]).await;
    let failing = scripted(vec![(1, Err(ForgeFailure::Unreachable))]);

    let before = both.works_over(None, &[10, 100], &failing).await;
    let after = both.works_over(None, &[4_000], &failing).await;
    let told = both.told(made).await;
    both.remove().await;

    let counted = |calls: &[&str]| {
        ["lines", "append"].map(|name| calls.iter().filter(|call| **call == name).count())
    };
    assert_eq!(counted(&before), [2, 0], "{before:?}");
    assert_eq!(counted(&after), [3, 1], "{after:?}");
    assert_eq!(told, [fails_since(10)]);
}
