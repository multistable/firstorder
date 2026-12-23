// SPDX-License-Identifier: Apache-2.0
//! The reading of the cards' pulls in a beat: at most the beat's reads, none of a card whose look finds no pull due a read, and the forge's rest after an asking that it failed, which the loop keeps beside its lease and tells once.

use firstorder_flow_processes::{Beat, READS_A_BEAT, REST_SECONDS, Told, beat, rest_until, run};
use flow_application::{Advanced, Failed};
use wire::landing::ForgeFailure;

use crate::stand_in::{BUSY, StandIn, Ticking, at, card, lease, open, pull};

/// The rest ends when the forge said that it takes questions again, where it said, and else [`REST_SECONDS`] after the asking.
///
/// Scenario: for each reading that the forge itself failed, refused, limited until 30 s after the asking, limited until the asking's own time, limited until 30 s before it, unreachable and unreadable, the rest's end after an asking 60 s after the tests' first instant.
///
/// Expected behavior:
/// - a limit until 30 s after the asking ends at that time; a limit whose time has come or passed by the asking ends a minute after the asking, as one that named no time; refused, unreachable and unreadable each end a minute after the asking.
#[test]
fn the_rest_ends_when_the_forge_named_or_a_minute_after_the_asking() {
    let asked = at(60);
    let table = [
        (Failed::Refused, at(120)),
        (Failed::Limited { until: at(90) }, at(90)),
        (Failed::Limited { until: at(60) }, at(120)),
        (Failed::Limited { until: at(30) }, at(120)),
        (Failed::Unreachable, at(120)),
        (Failed::Unreadable, at(120)),
    ];

    for (failed, ends) in table {
        assert_eq!(rest_until(failed, asked), ends, "{failed:?}");
    }
    assert_eq!(REST_SECONDS, 60);
}

/// A beat reads the pulls of at most [`READS_A_BEAT`] cards, and reads no card whose look finds no pull due a read; a card past them is advanced as it stands, due at once.
///
/// Scenario: an engine holding lease 1 beats once; card 1 holds no pull due a read, and cards 2 to 12 each hold one, which the forge holds open; the twelve are due in that order.
///
/// Expected behavior:
/// - the forge was asked ten times, once for each of the pulls of cards 2 to 11, in that order;
/// - card 1 and card 12 are advanced unread, due at once; cards 2 to 11 are advanced with their reading.
#[tokio::test]
async fn a_beat_reads_at_most_its_reads_and_no_card_with_no_pull_due() {
    let due: Vec<_> = (1..=12).map(card).collect();
    let engine = (2..=12).fold(StandIn::new(&[Some(lease(1))], &due, None), |engine, n| {
        engine.pull(card(n), n, Ok(open(n)))
    });

    let _ = beat(&engine, &mut Some(lease(1).number), &mut None).await;

    assert_eq!(READS_A_BEAT.get(), 10);
    let asked: Vec<_> = (2..=11).map(|n| vec![pull(n)]).collect();
    assert_eq!(engine.asked(), asked);
    let readings: Vec<_> = (1..=12)
        .map(|n| (card(n), if n == 1 || n == 12 { Err(None) } else { Ok(()) }))
        .collect();
    assert_eq!(engine.readings(), readings);
}

/// After an asking that the forge itself failed, the engine asks it nothing until the rest ends, keeps the rest from one beat to the next beside its lease, and asks again once the rest ended; a card not read meanwhile is due at the rest's end.
///
/// Scenario: an engine holding lease 1 beats three times, with cards 1 and 2 due, each holding a pull; the forge answers card 1's pull unreachable, and holds card 2's open. The first beat looks at the tests' first instant; the second 59 s after it; the third 60 s after it.
///
/// Expected behavior:
/// - the first beat asks for card 1's pull alone, answers that its reading failed unreachable, and advances card 2 unread, due at the rest's end, a minute after the asking;
/// - the second beat asks nothing, and advances both unread, due at the rest's end;
/// - the third asks for card 1's pull, which fails again, and again rests the forge.
#[tokio::test]
async fn a_failed_asking_rests_the_forge_until_the_rest_ends() {
    let engine = StandIn::new(&[Some(lease(1))], &[card(1), card(2)], None)
        .pull(card(1), 1, Err(ForgeFailure::Unreachable))
        .pull(card(2), 2, Ok(open(2)));
    let mut mine = Some(lease(1).number);
    let mut rest = None;

    let first = beat(&engine, &mut mine, &mut rest).await;
    engine.at(59);
    let _ = beat(&engine, &mut mine, &mut rest).await;
    engine.at(60);
    let _ = beat(&engine, &mut mine, &mut rest).await;

    let rested = match first {
        Ok(Beat::Held {
            lease: _,
            followed: _,
            advanced: _,
            rested,
        }) => rested,
        other => panic!("the first beat did not hold: {other:?}"),
    };
    assert_eq!(rested, Some((card(1), Failed::Unreachable)));
    assert_eq!(engine.asked(), [vec![pull(1)], vec![pull(1)]]);
    let ends = Some(at(60));
    assert_eq!(
        engine.readings(),
        [
            (card(1), Ok(())),
            (card(2), Err(ends)),
            (card(1), Err(ends)),
            (card(2), Err(ends)),
            (card(1), Ok(())),
            (card(2), Err(Some(at(120)))),
        ]
    );
    assert_eq!(rest, Some(at(120)));
}

/// A limit whose named time has already passed by the look's time rests the forge as one that named no time: the beat asks the forge nothing more, and the failure that began the rest is the one that it answers.
///
/// Scenario: an engine holding lease 1 beats once, 60 s after the tests' first instant, with cards 1 and 2 due, each holding a pull; the forge answers card 1's pull limited until 30 s after the first instant, and holds card 2's open.
///
/// Expected behavior:
/// - the beat asks for card 1's pull alone, and answers that its reading failed, limited until that time;
/// - card 2 is advanced unread, due at the rest's end, a minute after the look, 120 s after the first instant, which the loop keeps.
#[tokio::test]
async fn a_limit_whose_time_has_passed_rests_the_forge_a_minute() {
    let passed = at(30);
    let engine = StandIn::new(&[Some(lease(1))], &[card(1), card(2)], None)
        .pull(card(1), 1, Err(ForgeFailure::Limited { until: passed }))
        .pull(card(2), 2, Ok(open(2)));
    engine.at(60);
    let mut rest = None;

    let beaten = beat(&engine, &mut Some(lease(1).number), &mut rest).await;

    let rested = match beaten {
        Ok(Beat::Held {
            lease: _,
            followed: _,
            advanced: _,
            rested,
        }) => rested,
        other => panic!("the beat did not hold: {other:?}"),
    };
    assert_eq!(
        rested,
        Some((card(1), Failed::Limited { until: passed }))
    );
    assert_eq!(engine.asked(), [vec![pull(1)]]);
    assert_eq!(
        engine.readings(),
        [(card(1), Ok(())), (card(2), Err(Some(at(120))))]
    );
    assert_eq!(rest, Some(at(120)));
}

/// The loop tells the failure that began each rest once, with its card, and nothing of the beats that the rest holds back.
///
/// Scenario: the loop runs three beats, each at the tests' first instant, of an engine holding lease 1, with card 1 due, whose pull the forge answers refused.
///
/// Expected behavior:
/// - one telling: card 1 not read, refused.
#[tokio::test]
async fn the_loop_tells_the_failure_that_began_a_rest_once() {
    let engine = StandIn::new(&[Some(lease(1))], &[card(1)], None).pull(
        card(1),
        1,
        Err(ForgeFailure::Refused),
    );
    let mut ticks = Ticking::only(2);
    let stop = ticks.stop();
    let mut told = Vec::new();

    run(&engine, &mut ticks, stop, |telling| told.push(telling)).await;

    assert_eq!(
        told,
        [Told::NotRead {
            card: card(1),
            failed: Failed::Refused,
        }]
    );
    assert_eq!(engine.asked(), [vec![pull(1)]]);
}

/// A failed look is told as a failed advance is, and its card is not advanced; the others are.
///
/// Scenario: an engine holding lease 1 beats once, with cards 1, 2 and 3 due; the look at card 2 fails, the flow's store busy.
///
/// Expected behavior:
/// - cards 1 and 3 are advanced; card 2's failure is answered with it, between them, and card 2 is not advanced.
#[tokio::test]
async fn a_failed_look_is_answered_as_a_failed_advance() {
    let engine =
        StandIn::new(&[Some(lease(1))], &[card(1), card(2), card(3)], None).unlooked_at(card(2));

    let beaten = beat(&engine, &mut Some(lease(1).number), &mut None).await;

    let advanced = match beaten {
        Ok(Beat::Held {
            lease: _,
            followed: _,
            advanced,
            rested: _,
        }) => advanced,
        other => panic!("the beat did not hold: {other:?}"),
    };
    assert_eq!(
        advanced,
        [
            (card(1), Ok(Advanced::Retired)),
            (card(2), Err(BUSY)),
            (card(3), Ok(Advanced::Retired)),
        ]
    );
    let advanced_cards: Vec<_> = engine
        .readings()
        .into_iter()
        .map(|(card, _)| card)
        .collect();
    assert_eq!(advanced_cards, [card(1), card(3)]);
}
