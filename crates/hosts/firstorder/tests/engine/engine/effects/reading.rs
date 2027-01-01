// SPDX-License-Identifier: Apache-2.0
//! What a try of the reading of a card's pulls records, and when the reading is due again: the lines that it owes the card's log, judged by what its second unit finds of the card, the floor, the growing distance of one that the forge fails, and the forge's rest.

use std::time::Duration;

use board_ports::Store as _;
use flow_application::{EffectKey, Failed, Failure, Performed};
use flow_processes::{Calls, HandedOut, Rotation, beat};
use landing_application::testing::{found, pull};
use pg::Timeouts;
use wire::Open;
use wire::board::Via;
use wire::flow::{PullClosed, PullMerged};
use wire::landing::{Commit, ForgeFailure, PullRef, PullState};
use wire::log::Event;

use super::super::advance::{accepted, elsewhere, platform};
use super::super::{Both, at, back, each, line};
use super::resting::rest;
use super::{Came, FAR, Held, again, card_of, link, linked, scripted, unlinked};

/// The commit that a merged pull's merge made.
const MERGE: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

/// Returns the commit of a merge.
fn merge() -> Commit {
    MERGE.parse().unwrap()
}

/// Returns what comes of a reading that the forge failed, `failed`: its next try may begin at `seconds`, and the forge rests until `rests`.
fn failed(failed: Failed, seconds: u32, rests: u32) -> Came {
    (Ok(again(seconds)), Some(rest(failed, rests)))
}

/// A reading writes, as the platform's, the state that each link that it reached is owed, and is due again at the floor where it reached every link.
///
/// Scenario: a card is linked to pulls 1, 2 and 3, each by a link of the kind `pull`, and owes their reading from 8 s; the forge holds pull 1 open and pull 2 merged, and no pull 3. The effect is performed at 10 s, and again at 910 s.
///
/// Expected behavior:
/// - the forge is asked for the three pulls in one asking, and at 910 s for pulls 1 and 3 alone, since pull 2 is merged;
/// - the card's log holds `pull.opened` of link 1 and `pull.merged` of link 2, in that order, by the platform's actor through the engine, and nothing of link 3: the second reading writes nothing more, since each line already holds what its pull is;
/// - each time, the effect is due again 900 s later.
#[tokio::test]
async fn a_reading_writes_what_each_link_is_owed_and_is_due_again_at_the_floor() {
    let mut both = Both::create().await;
    let (_, made, effect) = both.owing_a_reading(&[1, 2, 3]).await;
    let forge = scripted(vec![
        (1, Ok(found(1, PullState::Open))),
        (2, Ok(found(2, PullState::Merged { commit: merge() }))),
    ]);

    let first = both.performs(10, effect, &forge).await;
    let second = both.performs(910, effect, &forge).await;
    let lines = both.pull_lines(made).await;
    let last = both.entries(made).await.pop().unwrap();
    both.remove().await;

    assert_eq!(
        forge.asked(),
        [vec![pull(1), pull(2), pull(3)], vec![pull(1), pull(3)]]
    );
    assert_eq!(
        lines,
        [
            (link(1), PullState::Open),
            (link(2), PullState::Merged { commit: merge() }),
        ]
    );
    let engines = (platform(), Open::Known(Via::Engine));
    assert_eq!((last.actor, last.via), engines);
    assert_eq!((first, second), (Ok(again(910)), Ok(again(1_810))));
}

/// A head of the organisation's log that is busy as a reading comes to write its lines is answered as a busy head, as one that is busy at the platform's move is: the try stands until its end, and the lines are written by the next.
///
/// Scenario: a lock is waited for 200 ms. A card owes the reading of pull 1 from 8 s, which the forge holds open, and another card is created at 9 s. Another unit accepts the second card at 9 s, and stays open while the effect is performed at 10 s. The unit ends, and the effect is performed again at 200 s.
///
/// Expected behavior:
/// - the first fails as the head is busy, the card's log holds no pull line, and the effect is due by 200 s, 10 s after its try's end, and not a second before;
/// - the second writes `pull.opened` of link 1.
#[tokio::test]
async fn a_head_busy_as_a_readings_lines_are_written_is_answered_as_a_busy_head() {
    let mut both = Both::create_with(Timeouts {
        lock: Duration::from_millis(200),
        idle: Duration::from_secs(10),
    })
    .await;
    let (_, made, effect) = both.owing_a_reading(&[1]).await;
    let other = both.created(9, 1).await[0];
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);

    let held = both.writing(9, &[accepted(other)]).await;
    let busy = both.performs(10, effect, &forge).await;
    both.board(9).finish(held).await.unwrap();
    let before = both.pull_lines(made).await;
    let due = (both.owed(199).await.len(), both.owed(200).await.len());
    let next = both.performs(200, effect, &forge).await;
    let after = both.pull_lines(made).await;
    both.remove().await;

    assert_eq!(busy, Err(Failure::HeadBusy));
    assert_eq!(before, []);
    assert_eq!(due, (0, 1));
    assert_eq!(next, Ok(again(1_100)));
    assert_eq!(after, [(link(1), PullState::Open)]);
}

/// The second unit judges by what it finds of the card: a link removed since the look gets no line, and one that the reading did not reach makes the effect due at once.
///
/// Scenario: a card owes the reading of pulls 1 and 2 from 8 s. The effect is performed at 10 s over a forge that is held open; while it is, a person removes link 1 and links the card to pull 3. The forge then answers that pulls 1 and 2 are open.
///
/// Expected behavior:
/// - the card's log holds `pull.opened` of link 2 alone;
/// - the effect is due again at 10 s, since the reading did not reach link 3.
#[tokio::test]
async fn a_link_removed_since_the_look_gets_no_line_and_one_added_makes_the_reading_due_at_once() {
    let mut both = Both::create().await;
    let (_, made, effect) = both.owing_a_reading(&[1, 2]).await;
    let forge = Held::answering(scripted(vec![
        (1, Ok(found(1, PullState::Open))),
        (2, Ok(found(2, PullState::Open))),
    ]));

    let (performed, ()) = tokio::join!(
        both.performs(10, effect, &forge),
        forge.while_asked(async {
            both.written(10, &[unlinked(made, 1), linked(made, 3)])
                .await;
        })
    );
    let lines = both.pull_lines(made).await;
    both.remove().await;

    assert_eq!(lines, [(link(2), PullState::Open)]);
    assert_eq!(performed, Ok(again(10)));
}

/// A merged pull is final and never read again; a closed one is read again, since it may be opened again; and once a card's every pull is merged, nothing more is owed.
///
/// Scenario: a card owes the reading of pulls 1 and 2 from 8 s, and its log holds from 9 s that pull 1 is merged and pull 2 closed. The effect is performed at 10 s over a forge that holds pull 2 merged.
///
/// Expected behavior:
/// - the forge is asked for pull 2 alone;
/// - nothing more is owed, and the organisation owes no effect.
#[tokio::test]
async fn a_merged_pull_is_final_and_a_closed_one_is_read_again() {
    let mut both = Both::create().await;
    let (_, made, effect) = both.owing_a_reading(&[1, 2]).await;
    let merged = Event::PullMerged(PullMerged {
        link: link(1),
        commit: merge(),
    });
    let closed = Event::PullClosed(PullClosed { link: link(2) });
    both.written(9, &[line(made, merged), line(made, closed)])
        .await;
    let forge = scripted(vec![(
        2,
        Ok(found(2, PullState::Merged { commit: merge() })),
    )]);

    let performed = both.performs(10, effect, &forge).await;
    let owed = both.owed(FAR).await;
    both.remove().await;

    assert_eq!(forge.asked(), [vec![pull(2)]]);
    assert_eq!(performed, Ok(Performed::Settled));
    assert_eq!(owed, []);
}

/// A card that holds a line of a newer program's is not read, and owes no reading, since this program reads none of the card's lines.
///
/// Scenario: a card owes the reading of pull 1 from 8 s, and is given a note at 9 s, whose line is then written by hand as one of the kind `card.weighed`, which this program does not know. The effect is performed at 10 s.
///
/// Expected behavior:
/// - nothing more is owed, and the forge is not asked.
#[tokio::test]
async fn a_card_that_holds_a_newer_programs_line_is_not_read() {
    let mut both = Both::create().await;
    let (_, made, effect) = both.owing_a_reading(&[1]).await;
    both.noted(9, made).await;
    both.empty
        .kept("UPDATE events SET kind = 'card.weighed' WHERE seq = 3")
        .await
        .unwrap();
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);

    let performed = both.performs(10, effect, &forge).await;
    both.remove().await;

    assert_eq!(performed, Ok(Performed::Settled));
    assert_eq!(forge.asked(), Vec::<Vec<PullRef>>::new());
}

/// A reading that comes back to a card on a board that the policy in force no longer states records nothing, and nothing more is owed.
///
/// Scenario: a card owes the reading of pull 1 from 8 s. The effect is performed at 10 s over a forge that is held open; while it is, a policy is kept that states another board alone. The forge then answers that the pull is open.
///
/// Expected behavior:
/// - nothing more is owed, and the card's log holds no pull line.
#[tokio::test]
async fn a_reading_of_a_card_whose_board_the_policy_no_longer_states_records_nothing() {
    let mut both = Both::create().await;
    let (_, made, effect) = both.owing_a_reading(&[1]).await;
    let forge = Held::holding(PullState::Open);
    let elsewhere = elsewhere();

    let (performed, _) = tokio::join!(
        both.performs(10, effect, &forge),
        forge.while_asked(both.keep(&elsewhere))
    );
    let lines = both.pull_lines(made).await;
    both.remove().await;

    assert_eq!(performed, Ok(Performed::Settled));
    assert_eq!(lines, []);
}

/// A reading that the forge itself keeps failing is due again after as long as it has been failing, and never before the forge's rest ends; and one that succeeds clears that.
///
/// Scenario: a card owes the reading of pull 1 from 8 s. The forge does not answer, and the effect is performed at 10 s, 70 s and 130 s; the forge then says that it is limited until 2 000 s, and the effect is performed at 250 s; and it then answers that the pull is open, and the effect is performed at 2 000 s.
///
/// Expected behavior:
/// - at 10 s the next try may begin at 70 s, as the rest ends, though the reading has just begun to fail;
/// - at 70 s it may at 130 s, a minute after, as long as it has been failing, and as the rest ends;
/// - at 130 s it may at 250 s, two minutes after, though the rest ends at 190 s;
/// - at 250 s it may at 2 000 s, as the forge named, though the reading has been failing for four minutes;
/// - at 2 000 s it is due again at the floor, and fails since no time.
#[tokio::test]
async fn a_reading_that_keeps_failing_waits_as_long_as_it_has_and_never_less_than_the_rest() {
    let mut both = Both::create().await;
    let (_, _, effect) = both.owing_a_reading(&[1]).await;
    let mut forge = scripted(vec![(1, Err(ForgeFailure::Unreachable))]);

    let mut answers = Vec::new();
    for seconds in [10, 70, 130] {
        answers.push(both.tries(seconds, effect, &forge).await);
    }
    forge.script(pull(1), Err(ForgeFailure::Limited { until: at(2_000) }));
    answers.push(both.tries(250, effect, &forge).await);
    let since = both.owing().await.failing_since;
    forge.script(pull(1), Ok(found(1, PullState::Open)));
    answers.push(both.tries(2_000, effect, &forge).await);
    let cleared = both.owing().await.failing_since;
    both.remove().await;

    let limited = Failed::Limited { until: at(2_000) };
    assert_eq!(
        answers,
        [
            failed(Failed::Unreachable, 70, 70),
            failed(Failed::Unreachable, 130, 130),
            failed(Failed::Unreachable, 250, 190),
            failed(limited, 2_000, 2_000),
            (Ok(again(2_900)), None),
        ]
    );
    assert_eq!((since, cleared), (Some(at(10)), None));
}

/// A card whose reading the forge failed does not come first after the rest: the card whose reading fell due while the forge rested is handed out before it is asked again.
///
/// Scenario: a card that the program holds is created at 5 s and linked at 6 s to pull 1, and owes its reading from 8 s; the forge answers pull 1 unreachable, and holds pull 2 open. The engine beats at 10 s. Another card is created at 20 s and linked at 21 s to pull 2, and owes its reading from 23 s. The engine beats at 71 s, past the rest's end, keeping the rest between the two.
///
/// Expected behavior:
/// - the first beat hands out the first card's reading, and the second the second card's and, after it, the first's again; the forge is asked for each, and for nothing else;
/// - the second card's log holds `pull.opened`;
/// - the first's reading, which has been failing for 61 s at 71 s, is next due at 132 s, and the second's at 971 s, the floor after it.
#[tokio::test]
async fn after_a_rest_the_card_left_unread_is_handed_out_before_the_one_that_failed() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let away = both.created(5, 1).await[0];
    both.written(6, &[linked(away, 1)]).await;
    both.advanced(8, lease, away).await;
    let forge = scripted(vec![
        (1, Err(ForgeFailure::Unreachable)),
        (2, Ok(found(2, PullState::Open))),
    ]);
    let (mut mine, mut calls, mut rotation) = (Some(lease), Calls::default(), Rotation::default());

    let (mut handed, mut asked) = (Vec::new(), Vec::new());
    let mut waiting = None;
    for seconds in [10, 71] {
        if seconds == 71 {
            let made = both.created(20, 1).await[0];
            both.written(21, &[linked(made, 2)]).await;
            both.follow(22, lease, 10).await;
            both.advanced(23, lease, made).await;
            waiting = Some(made);
        }
        let engine = both.engine(seconds, &forge);
        let beaten = beat(&engine, &mut mine, &mut calls, &mut rotation).await;
        let did = each(beaten).into_iter().map(|(_, did)| did.handed);
        handed.extend(did);
        back(&mut calls).await;
        asked.push(forge.asked().len());
    }
    let waiting = waiting.unwrap();
    let lines = both.pull_lines(waiting).await;
    let owed = both.owed(FAR).await;
    let due = owed.iter().map(|kept| (card_of(kept.key), kept.due));
    let due: Vec<_> = due.collect();
    both.remove().await;

    let (first, second) = (EffectKey::ReadPulls(away), EffectKey::ReadPulls(waiting));
    assert_eq!(
        handed,
        [vec![first], vec![second, first]].map(HandedOut::To)
    );
    assert_eq!(asked, [1, 3]);
    assert!(
        forge.asked().contains(&vec![pull(2)]),
        "{:?}",
        forge.asked()
    );
    assert_eq!(lines, [(link(2), PullState::Open)]);
    assert_eq!(due, [(away, at(132)), (waiting, at(971))]);
    assert_eq!(calls.rest(), Some(at(131)));
}
