// SPDX-License-Identifier: Apache-2.0
//! The reading's lines and the card's due time, step by step: the advance folds the lines before its step, so that a platform's move that they call for is taken in the same advance; a retired run is due at no time, whatever its links; and a step that the program cannot take yet keeps the lines, and is due at its read's time.

use board_ports::Line;
use flow_application::{Advanced, Reading};
use wire::Open;
use wire::board::{CardId, CardMoved, CardTaken, Grounds, Holder, Role, Why};
use wire::flow::PullOpened;
use wire::landing::PullState;
use wire::log::Event;

use super::super::super::{Both, line};
use super::super::{Held, left_investigation};
use super::{Holding, found, link, linked};

/// Returns a person's taking of `card` from the program.
fn taken(card: CardId) -> Line {
    line(
        card,
        Event::CardTaken(CardTaken {
            from: Open::Known(Holder::Program),
        }),
    )
}

/// The advance folds the lines that the reading wrote before its step, so that the platform's move that they call for is taken in the same unit, on the card as they left it.
///
/// Scenario: a card is created in intake at 5 s, a person takes it at 6 s and links it to pull 1, by a link of the kind `pull`; the forge holds pull 1 open. The engine reads the card at 9 s, and advances it once at 10 s with that reading.
///
/// Expected behavior:
/// - the advance moves the card into working, for `pull_opened`;
/// - after the person's three lines, the card's log holds `pull.opened` of link 1, then the platform's move from intake into working for `pull_opened`, and nothing else;
/// - the card reads as in working.
#[tokio::test]
async fn a_pull_found_open_moves_the_held_card_into_working_in_the_same_advance() {
    let mut both = Both::create().await;
    let held = Held::read();
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[taken(made), linked(made, 1)]).await;
    let forge = Holding::of(vec![(1, Ok(found(1, PullState::Open)))]);
    let read = Reading::Read(both.reading(9, made, &forge).await);

    let advanced = both.advance_reading(10, lease, made, &held, &read).await;
    let events = both.events(made).await;
    let after = both.read(made).await;

    assert_eq!(
        advanced,
        Advanced::Moved {
            to: Role::Working,
            why: Why::PullOpened
        }
    );
    let moved = CardMoved {
        from: Open::Known(Role::Intake),
        to: Open::Known(Role::Working),
        grounds: Grounds::Platform(Open::Known(Why::PullOpened)),
    };
    assert_eq!(
        events[3..],
        [
            Event::PullOpened(PullOpened { link: link(1) }),
            Event::CardMoved(moved),
        ]
    );
    assert_eq!(after.role, Open::Known(Role::Working));
    both.remove().await;
}

/// A retired run is due at no time, whatever its links: the reading's lines are written, and the card is not due for its read.
///
/// Scenario: a card that the program holds is created in intake at 5 s; at 6 s a person links it to pull 1, by a link of the kind `pull`, and moves it into dropped by their own right, before any turn acted on it; the forge holds pull 1 open. The engine reads the card at 9 s, and advances it at 10 s with that reading.
///
/// Expected behavior:
/// - the advance retires the card's run, since the card is closed and owes nothing;
/// - the card's log holds `pull.opened` of link 1;
/// - the card is due at no time, though its pull is still due a read.
#[tokio::test]
async fn a_retired_card_that_holds_an_open_pull_is_due_at_no_time() {
    let mut both = Both::create().await;
    let held = Held::read();
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    let dropped = Event::CardMoved(CardMoved {
        from: Open::Known(Role::Intake),
        to: Open::Known(Role::Dropped),
        grounds: Grounds::Own,
    });
    both.written(6, &[linked(made, 1), line(made, dropped)])
        .await;
    let forge = Holding::of(vec![(1, Ok(found(1, PullState::Open)))]);
    let read = Reading::Read(both.reading(9, made, &forge).await);

    let advanced = both.advance_reading(10, lease, made, &held, &read).await;

    assert_eq!(advanced, Advanced::Retired);
    assert_eq!(both.pull_lines(made).await, [(link(1), PullState::Open)]);
    assert_eq!(both.due(100_000).await, []);
    both.remove().await;
}

/// A step that the program cannot take yet keeps the reading's lines, and the card is due at its read's time.
///
/// Scenario: a card that the program holds is created in intake at 5 s, and linked at 6 s to pull 1, by a link of the kind `pull`; the forge holds pull 1 open. The engine reads the card at 9 s, and advances it at 10 s with that reading.
///
/// Expected behavior:
/// - the advance leaves the beginning of the card's investigation, since no runner runs;
/// - the card's log holds `pull.opened` of link 1;
/// - the card is due at 910 s, the floor (of a card's reads) after the advance, and not a second before.
#[tokio::test]
async fn a_step_left_undone_keeps_the_readings_lines_and_is_due_for_its_read() {
    let mut both = Both::create().await;
    let held = Held::read();
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[linked(made, 1)]).await;
    let forge = Holding::of(vec![(1, Ok(found(1, PullState::Open)))]);
    let read = Reading::Read(both.reading(9, made, &forge).await);

    let advanced = both.advance_reading(10, lease, made, &held, &read).await;

    assert_eq!(advanced, left_investigation());
    assert_eq!(both.pull_lines(made).await, [(link(1), PullState::Open)]);
    assert_eq!(both.due(909).await, []);
    assert_eq!(both.due(910).await, [made]);
    both.remove().await;
}
