// SPDX-License-Identifier: Apache-2.0
//! The clauses of the advance's law that read the card's pulls: whether an advance leaves the card owing their reading, an effect, and from when. The reading itself is performed apart from the card's advance, and its tests are in `effects`.

use std::num::NonZeroU16;

use board_ports::Line;
use flow_application::{Advanced, EffectKey, Performed};
use landing_application::testing::found;
use wire::Open;
use wire::board::{CardId, CardMoved, CardTaken, Grounds, Holder, Role, Why};
use wire::flow::PullOpened;
use wire::landing::{ForgeFailure, PullState};
use wire::log::Event;

use super::super::effects::{FAR, again, link, linked, scripted, unlinked};
use super::super::{Both, at, line};
use super::{elsewhere, left_investigation};
use crate::policy::policy;

/// Returns a person's taking of `card` from the program.
fn taken(card: CardId) -> Line {
    line(
        card,
        Event::CardTaken(CardTaken {
            from: Open::Known(Holder::Program),
        }),
    )
}

/// A card with a pull that is not merged owes the reading of its pulls from the time of the advance that finds it, whatever holds its step back; and a card with no pull owes none.
///
/// Scenario: two cards that the program holds are created at 5 s, and the first is linked at 6 s to pull 1, by a link of the kind `pull`. The engine advances both at 10 s.
///
/// Expected behavior:
/// - each advance leaves the beginning of the card's investigation, since the organisation has no pool, and each card is due at no time;
/// - the first card alone owes a reading, due at 10 s, with no try.
#[tokio::test]
async fn a_card_with_a_pull_not_merged_owes_its_reading_from_the_advance_that_finds_it() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [with, without] = both.created(5, 2).await[..] else {
        panic!("two cards")
    };
    both.written(6, &[linked(with, 1)]).await;

    let advanced = [
        both.advanced(10, lease, with).await,
        both.advanced(10, lease, without).await,
    ];
    let due = both.due(FAR).await;
    let owed = both.owing().await;
    both.remove().await;

    assert_eq!(advanced, [left_investigation(), left_investigation()]);
    assert_eq!(due, []);
    assert_eq!(
        (owed.key, owed.due, owed.tries, owed.ends),
        (EffectKey::ReadPulls(with), at(10), 0, None)
    );
}

/// A reading that waits for the floor is due at once where the card has a link whose pull no line tells the state of, and not for another line of the card's.
///
/// Scenario: a card's reading is performed at 10 s, finds pull 1 open, and is due again at 910 s. A person adds a note at 20 s, and the engine advances the card at 21 s; the person links the card to pull 2 at 30 s, and the engine advances it at 31 s.
///
/// Expected behavior:
/// - after the note, the reading is still due at 910 s;
/// - after the link, it is due at 31 s.
#[tokio::test]
async fn a_link_with_no_state_yet_makes_the_reading_due_at_once_and_a_note_does_not() {
    let mut both = Both::create().await;
    let (lease, made, effect) = both.owing_a_reading(&[1]).await;
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);
    let performed = both.performs(10, effect, &forge).await;

    both.noted(20, made).await;
    both.advanced(21, lease, made).await;
    let noted = both.owing().await.due;
    both.written(30, &[linked(made, 2)]).await;
    both.advanced(31, lease, made).await;
    let added = both.owing().await.due;
    both.remove().await;

    assert_eq!(performed, Ok(again(910)));
    assert_eq!((noted, added), (at(910), at(31)));
}

/// A reading that the forge fails is not brought forward by a link, so that a card's lines ask a forge that is away nothing early.
///
/// Scenario: a card's reading is performed at 10 s over a forge that does not answer, and is due again at 70 s. A person links the card to pull 2 at 20 s, and the engine advances it at 21 s.
///
/// Expected behavior:
/// - the reading is still due at 70 s, and has been failing since 10 s.
#[tokio::test]
async fn a_reading_that_fails_is_not_brought_forward_by_a_link() {
    let mut both = Both::create().await;
    let (lease, made, effect) = both.owing_a_reading(&[1]).await;
    let forge = scripted(vec![(1, Err(ForgeFailure::Unreachable))]);
    both.tries(10, effect, &forge).await.0.unwrap();

    both.written(20, &[linked(made, 2)]).await;
    both.advanced(21, lease, made).await;
    let kept = both.owing().await;
    both.remove().await;

    assert_eq!((kept.due, kept.failing_since), (at(70), Some(at(10))));
}

/// A card that owes a reading owes none once the advance finds no pull of it to read: its last link was removed, it holds a line of a newer program's, or the policy in force states no board of its.
///
/// Scenario: in each of three organisations a card owes the reading of pull 1 from 8 s. At 9 s a person removes the first's link; the second is given a note, whose line is written by hand as one of the kind `card.weighed`, which this program does not know; and in the third a policy is kept that states another board alone. The engine advances each at 10 s.
///
/// Expected behavior:
/// - the first advance leaves the beginning of the card's investigation, the second answers a newer program's line, and the third that the board judges nothing of the card;
/// - no organisation owes an effect.
#[tokio::test]
async fn a_card_with_no_pull_to_read_owes_no_reading() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let mut answers = Vec::new();
    for name in ["acme", "beta", "gamma"] {
        both.within(name);
        both.keep(&policy()).await;
        let (made, _) = both.owing_for(lease, &[1]).await;
        if name == "acme" {
            both.written(9, &[unlinked(made, 1)]).await;
        } else if name == "beta" {
            both.noted(9, made).await;
            both.empty
                .kept("UPDATE events SET kind = 'card.weighed' WHERE org = 'beta' AND seq = 3")
                .await
                .unwrap();
        } else {
            both.keep(&elsewhere()).await;
        }
        let owed = both.owed(FAR).await.len();
        let advanced = both.advanced(10, lease, made).await;
        answers.push((owed, advanced, both.owed(FAR).await.len()));
    }
    both.remove().await;

    let newer = Advanced::Newer {
        kind: "card.weighed".to_owned(),
        v: NonZeroU16::MIN,
    };
    assert_eq!(
        answers,
        [
            (1, left_investigation(), 0),
            (1, newer, 0),
            (1, Advanced::Unjudged, 0),
        ]
    );
}

/// The line that a reading writes makes its card due, as any line does, and the advance that follows takes the platform's move that the line calls for.
///
/// Scenario: a card is created in intake at 5 s, and a person takes it and links it to pull 1 at 6 s; it owes the reading of the pull, which the forge holds open. The effect is performed at 10 s, the engine follows the log at 11 s, and advances the card at 12 s.
///
/// Expected behavior:
/// - the card is due by 11 s, once the engine followed the reading's line;
/// - the advance moves the card into working, for `pull_opened`;
/// - after the person's lines, the card's log holds `pull.opened` of link 1, then the platform's move from intake into working for `pull_opened`, and nothing else;
/// - the card reads as in working.
#[tokio::test]
async fn a_pull_found_open_moves_the_held_card_into_working_at_its_next_advance() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[taken(made), linked(made, 1)]).await;
    both.follow(7, lease, 10).await;
    both.advanced(8, lease, made).await;
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);

    let performed = both.performs(10, both.owing().await, &forge).await;
    both.follow(11, lease, 10).await;
    let due = both.due(11).await;
    let advanced = both.advanced(12, lease, made).await;
    let events = both.events(made).await;
    let after = both.read(made).await;
    both.remove().await;

    assert_eq!((performed, due), (Ok(again(910)), vec![made]));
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
}

/// A retired run is due at no time and owes no reading, whatever its links.
///
/// Scenario: a card that the program holds owes the reading of pull 1 from 8 s, and the effect, performed at 9 s, finds it open. At 10 s a person moves the card into dropped by their own right, before any turn acted on it. The engine advances the card at 11 s, and the effect is performed at 910 s.
///
/// Expected behavior:
/// - the advance retires the card's run, since the card is closed and owes nothing;
/// - the card's log holds `pull.opened` of link 1, so that its pull is still one to be read;
/// - the card is due at no time, and its reading is owed no more.
#[tokio::test]
async fn a_retired_card_that_holds_an_open_pull_is_due_at_no_time() {
    let mut both = Both::create().await;
    let (lease, made, effect) = both.owing_a_reading(&[1]).await;
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);
    both.performs(9, effect, &forge).await.unwrap();
    let dropped = Event::CardMoved(CardMoved {
        from: Open::Known(Role::Intake),
        to: Open::Known(Role::Dropped),
        grounds: Grounds::Own,
    });
    both.written(10, &[line(made, dropped)]).await;

    let advanced = both.advanced(11, lease, made).await;
    let lines = both.pull_lines(made).await;
    let due = both.due(FAR).await;
    let performed = both.performs(910, effect, &forge).await;
    both.remove().await;

    assert_eq!(advanced, Advanced::Retired);
    assert_eq!(lines, [(link(1), PullState::Open)]);
    assert_eq!(due, []);
    assert_eq!(performed, Ok(Performed::Settled));
}
