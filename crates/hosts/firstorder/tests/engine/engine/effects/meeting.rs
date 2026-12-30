// SPDX-License-Identifier: Apache-2.0
//! How a try of an effect meets another unit: the unit that settles it waits for the card's lock and for the effect's where another holds them, and an older try that comes back while a newer one still runs is told from it by its number.

use board_ports::Store as _;
use board_ports::suite::Stores as _;
use flow_application::{Effects as _, KeptEffect, Performed};
use wire::landing::PullState;

use super::super::{Both, at};
use super::{Held, again, link};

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
            let locked = both.effects().lock_effect(unit, made, effect.kind).await;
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
