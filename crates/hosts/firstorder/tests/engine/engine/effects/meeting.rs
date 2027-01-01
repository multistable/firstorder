// SPDX-License-Identifier: Apache-2.0
//! How a try of an effect meets another unit: the unit that settles it waits for the card's lock and for the effect's where another holds them; an older try that comes back while a newer one still runs is told from it by its number; none begins where a policy was kept after each read of it; one that begins goes by the row as its lock gives it, where another began and was lost since the row was first read; and the policy is read with none of the try's own units open.

use std::collections::VecDeque;
use std::sync::Mutex;

use board_ports::Store as _;
use board_ports::suite::{Stores as _, Twist, Twisted};
use flow_application::{Effects as _, KeptEffect, Performed};
use landing_application::testing::found;
use wire::landing::PullState;

use super::super::advance::unheld;
use super::super::stalled::Stop;
use super::super::{Both, at};
use super::{Held, again, link, scripted};
use crate::policy::policy;

impl Both {
    /// Performs `effect` at `seconds` and drops the call once the forge is asked, as where its program dies: its try is lost, and ends 180 s after. Returns the effect as its row then says.
    pub(super) async fn lost(&self, seconds: u32, effect: KeptEffect) -> KeptEffect {
        let held = Held::holding(PullState::Open);
        tokio::select! {
            performed = self.performs(seconds, effect, &held) => panic!("the forge answered: {performed:?}"),
            () = held.asked.notified() => {}
        }
        self.owing().await
    }
}

/// The unit that settles a try waits for the locks that it takes, the card's and then the effect's, and settles the try once they are let go: an answer that came back while another unit held one is not lost.
///
/// Scenario: a card owes the reading of pull 1 from 8 s. The effect is performed at 10 s over a forge that is held open. While it is, another unit locks the card; the forge then answers that the pull is open, and the other unit ends once the unit that settles the try waits for it. The effect is performed again at 910 s, and meets so a unit that locks the effect, and not the card.
///
/// Expected behavior:
/// - each try is settled, though it waited, and the effect is due again at the floor, 900 s after it;
/// - the card's log holds `pull.opened` of link 1, once, and the row holds two tries, the last of them settled.
#[tokio::test]
async fn the_unit_that_settles_a_try_waits_for_the_cards_lock_and_for_the_effects() {
    let mut both = Both::create().await;
    let (_, made, effect) = both.owing_a_reading(&[1]).await;
    let forge = Held::holding(PullState::Open);

    let (first, ()) = tokio::join!(both.performs(10, effect, &forge), async {
        let held = forge.while_asked(both.locked(9, &[made])).await;
        both.empty.waiting().await;
        both.board(9).finish(held).await.unwrap();
    });
    let (second, ()) = tokio::join!(both.performs(910, effect, &forge), async {
        let locking = async {
            let unit = both.board(909).begin().await.unwrap();
            let locked = both.effects().lock_effect(unit, effect.key).await;
            locked.unwrap().0
        };
        let held = forge.while_asked(locking).await;
        both.empty.waiting().await;
        both.board(909).finish(held).await.unwrap();
    });
    let lines = both.pull_lines(made).await;
    let kept = both.owing().await;
    both.remove().await;

    assert_eq!((first, second), (Ok(again(910)), Ok(again(1_810))));
    assert_eq!(lines, [(link(1), PullState::Open)]);
    let settled = KeptEffect {
        tries: 2,
        due: at(1_810),
        ..effect
    };
    assert_eq!(kept, settled);
}

/// A try that comes back while a newer one still runs keeps nothing: the row holds the newer's number and its end, and the newer is settled as it comes back.
///
/// Scenario: a card owes the reading of pull 1 from 8 s. The effect is performed at 10 s over a forge that is held open, and at 200 s, once that try's time has gone and the effect is due, over another that is held open too. The first forge answers that the pull is closed while the second is still asked; and then the second answers that it is open.
///
/// Expected behavior:
/// - the first answers that a newer try overtook it, the card's log holds no pull line then, and the row holds the second try, which ends at 380 s;
/// - the second is settled, and the effect is due again at the floor, 900 s after it;
/// - the card's log holds `pull.opened` of link 1 alone.
#[tokio::test]
async fn a_try_that_comes_back_while_a_newer_one_runs_keeps_nothing() {
    let mut both = Both::create().await;
    let (_, made, effect) = both.owing_a_reading(&[1]).await;
    let older = Held::holding(PullState::Closed);
    let newer = Held::holding(PullState::Open);

    let mut first = Box::pin(both.performs(10, effect, &older));
    tokio::select! {
        performed = &mut first => panic!("the first forge answered: {performed:?}"),
        () = older.asked.notified() => {}
    }
    let (second, (first, between, running)) = tokio::join!(
        both.performs(200, effect, &newer),
        newer.while_asked(async {
            older.let_go.notify_one();
            let first = first.await;
            (first, both.pull_lines(made).await, both.owing().await)
        })
    );
    let lines = both.pull_lines(made).await;
    both.remove().await;

    assert_eq!(first, Ok(Performed::Overtaken));
    assert_eq!(between, []);
    let runs = KeptEffect {
        tries: 2,
        due: at(570),
        ends: Some(at(380)),
        failing_since: Some(at(190)),
        ..effect
    };
    assert_eq!(running, runs);
    assert_eq!(second, Ok(again(1_100)));
    assert_eq!(lines, [(link(1), PullState::Open)]);
}

/// No try begins after a lost one where a policy was kept after each of the two reads of the policy in force by which it was to begin: the effect stays as it was, and a later call begins the try.
///
/// Scenario: a card owes the reading of pull 1 from 8 s, and its first try is lost at 10 s. The effect is performed at 200 s, over a forge that answers that the pull is open, through the board's store twisted so that a policy is kept right after each of the two reads of the policy in force that the performing makes before its unit; and once more at 201 s, through the store as it is.
///
/// Expected behavior:
/// - at 200 s the answer is that the next try may begin at 200 s, as the lost try left it; the forge is not asked, and the row is as it was, with one try that nothing settled;
/// - at 201 s the try begins and is settled, and the effect is due again at the floor, 900 s after it.
#[tokio::test]
async fn no_try_begins_after_a_lost_one_where_a_policy_is_kept_after_each_read_of_it() {
    let mut both = Both::create().await;
    let (_, _, effect) = both.owing_a_reading(&[1]).await;
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);

    let lost = both.lost(10, effect).await;
    let kept = Mutex::new(VecDeque::from([Some(policy()), None, Some(unheld())]));
    let twisted = Twisted::new(both.board(200), Twist::KeptAfterThePolicy(kept));
    let (overtaken, _) = both.tries_on(twisted, effect, &forge).await;
    let (asked, left) = (forge.asked().len(), both.owing().await);
    let later = both.performs(201, effect, &forge).await;
    both.remove().await;

    assert_eq!((lost.tries, lost.ends), (1, Some(at(190))));
    assert_eq!((overtaken, asked), (Ok(again(200)), 0));
    assert_eq!(left, lost);
    assert_eq!((later, forge.asked().len()), (Ok(again(1_101)), 1));
}

/// A try begins by the row as the effect's lock gives it, and not as it was first read: one that another began and lost between the two reads is counted, and failed at its end.
///
/// Scenario: a card owes the reading of pull 1 from 8 s. An engine beats at 200 s, over a forge that answers that the pull is open, and freezes once it has read the effect's row, with no try; meanwhile a try of the effect begins at 10 s, and is lost; then the engine wakes, and its beat ends.
///
/// Expected behavior:
/// - the lost try is the first, and ends at 190 s;
/// - the engine that froze asks the forge once, as the second try, which is settled, and the effect is due again at the floor, 900 s after it.
#[tokio::test]
async fn a_try_begins_by_the_row_as_its_lock_gives_it_where_another_was_lost_since_the_first_read()
{
    let mut both = Both::create().await;
    let (_, _, effect) = both.owing_a_reading(&[1]).await;
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);

    let read = Stop::Since("effect", 0);
    let lost = both.frozen_over(200, None, read, &forge, both.lost(10, effect));
    let lost = Box::pin(lost).await;
    let left = both.owing().await;
    both.remove().await;

    assert_eq!((lost.tries, lost.ends), (1, Some(at(190))));
    assert_eq!(forge.asked().len(), 1);
    let settled = KeptEffect {
        tries: 2,
        due: at(1_100),
        ..effect
    };
    assert_eq!(left, settled);
}

/// The policy in force is read with none of the try's units open: the one that read the effect's row has ended as the policy is read to begin the try by, and the one that began it as the policy is read to settle it by. So a try never holds one connection of the store's while it waits for another.
///
/// Scenario: a card owes the reading of pull 1 from 8 s, which the forge holds open. An engine beats at 10 s and freezes once it has read the effect's row, as it is about to read the policy; another beats at 910 s and freezes once it has kept that its try began, as it is about to read the policy again. While each is frozen, the whole table of the effects is locked by hand, which waits for the end of every unit that read the table or wrote in it; then the engine wakes, and its beat ends.
///
/// Expected behavior:
/// - the table's lock is given each time, and is not waited for in vain;
/// - each engine asks the forge once and settles its try, and the effect is due again at the floor, 900 s after the second.
#[tokio::test]
async fn no_connection_is_held_as_the_policy_is_read() {
    let mut both = Both::create().await;
    let (lease, _, effect) = both.owing_a_reading(&[1]).await;
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);
    let to_begin = Stop::Before(&["effect", "begin"]);
    let to_settle = Stop::Before(&["keep_effect", "finish", "begin"]);

    let mut locked = Vec::new();
    for (seconds, mine, stop) in [(10, Some(lease), to_begin), (910, None, to_settle)] {
        let locking = both
            .empty
            .kept("LOCK TABLE effects IN ACCESS EXCLUSIVE MODE");
        let given = both.frozen_over(seconds, mine, stop, &forge, locking).await;
        locked.push(given);
    }
    let left = both.owing().await;
    both.remove().await;

    assert_eq!(locked, [Ok(()), Ok(())]);
    assert_eq!(forge.asked().len(), 2);
    let settled = KeptEffect {
        tries: 2,
        due: at(1_810),
        ..effect
    };
    assert_eq!(left, settled);
}
