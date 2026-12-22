// SPDX-License-Identifier: Apache-2.0
//! The clauses of the advance's law that read the card as the board gives it: a retired run, a line of a newer program's, a board that the policy no longer states, a hand-on, a hold of turns, a yes and the gate.

use std::num::{NonZeroU16, NonZeroU32};

use board_ports::Line;
use board_ports::suite::{Twist, Twisted};
use flow_application::{Advanced, Platform, Reading, Step, Unable, advance};
use wire::Open;
use wire::access::Kind;
use wire::board::{CardDeclined, CardId, CardMoved, Grounds, Role, TagAdded, TagName, Why};
use wire::flow::{Ending, TurnNumber};
use wire::log::Event;

use super::super::{Both, line, typed};
use super::{Held, accepted, investigation, left_first, left_investigation, platform};

/// Returns a person's move of `card` from intake into working, by their own right.
fn into_working(card: CardId) -> Line {
    line(
        card,
        Event::CardMoved(CardMoved {
            from: Open::Known(Role::Intake),
            to: Open::Known(Role::Working),
            grounds: Grounds::Own,
        }),
    )
}

/// A closed card that owes nothing is retired, and due at no time, after the move that closed it made it due.
///
/// Scenario: an engine claims a lease at 0 s; a card that the program holds is created in intake at 5 s, and declined at 6 s, before any turn acted on it; the engine advances it at 10 s, follows the log at 12 s, and advances it again at 13 s.
///
/// Expected behavior:
/// - the first advance moves the card into dropped, for `declined`;
/// - the follow makes the card due, by its move's line;
/// - the second advance retires the card's run, since the card is closed and owes no telling, and the card is due at no time.
#[tokio::test]
async fn a_closed_card_that_owes_nothing_is_retired_and_due_at_no_time() {
    let mut both = Both::create().await;
    let held = Held::read();
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    let declined = CardDeclined {
        brief_revision: None,
        cites: None,
        reason: "Not ours.".to_owned(),
    };
    both.written(6, &[line(made, Event::CardDeclined(declined))])
        .await;

    let moved = both.advance(10, lease, made, &held).await.unwrap();
    both.follow(12, lease, 10).await;
    let due = both.due(12).await;
    let retired = both.advance(13, lease, made, &held).await.unwrap();

    assert_eq!(
        moved,
        Advanced::Moved {
            to: Role::Dropped,
            why: Why::Declined
        }
    );
    assert_eq!(due, [made]);
    assert_eq!(retired, Advanced::Retired);
    assert_eq!(both.due(1_000).await, []);
    both.remove().await;
}

/// A card that holds a line of a newer program's is left alone: answered with the line's kind and shape, written nothing, and due at no time, after it was due.
///
/// Scenario: an engine claims a lease at 0 s; a card is created at 5 s; the engine follows the log at 8 s, and advances the card at 10 s through the board's store twisted so that its lock reads a line of the kind `card.weighed` in the shape 1 on the card, as a newer program writes one.
///
/// Expected behavior:
/// - before the advance, the card is due by 8 s;
/// - the advance answers that the card holds a newer line, of the kind `card.weighed` in the shape 1;
/// - the card keeps its one line, and is due at no time.
#[tokio::test]
async fn a_card_that_holds_a_newer_programs_line_is_left_alone_and_due_at_no_time() {
    let mut both = Both::create().await;
    let held = Held::read();
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.follow(8, lease, 10).await;
    let due = both.due(8).await;
    let newer = Twisted::new(both.board(10), Twist::Newer);
    let platform = Platform {
        actor: platform(),
        judging: &held.judging,
        tags: &held.tags,
    };

    let unread = Reading::Unread { until: None };
    let advanced = advance(&newer, &both.flow(), platform, lease, made, &unread).await;

    assert_eq!(due, [made]);
    assert_eq!(
        advanced,
        Ok(Advanced::Newer {
            kind: "card.weighed".to_owned(),
            v: NonZeroU16::MIN,
        })
    );
    assert_eq!(both.read(made).await.revision.get(), 1);
    assert_eq!(both.due(1_000).await, []);
    both.remove().await;
}

/// A card whose board the policy in force no longer states is left alone, answered so, and due at no time, after it was due.
///
/// Scenario: an engine claims a lease at 0 s; a card is created at 5 s; the engine follows the log at 8 s, and advances the card at 10 s under a policy that states no board.
///
/// Expected behavior:
/// - before the advance, the card is due by 8 s;
/// - the advance answers that the card is unjudged, and the card stays as it was, due at no time.
#[tokio::test]
async fn a_card_whose_board_the_policy_no_longer_states_is_unjudged_and_due_at_no_time() {
    let mut both = Both::create().await;
    let mut held = Held::read();
    held.judging.boards.clear();
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.follow(8, lease, 10).await;
    let due = both.due(8).await;

    let advanced = both.advance(10, lease, made, &held).await.unwrap();

    assert_eq!(due, [made]);
    assert_eq!(advanced, Advanced::Unjudged);
    assert_eq!(both.read(made).await.revision.get(), 1);
    assert_eq!(both.due(1_000).await, []);
    both.remove().await;
}

/// A card whose turn ended lost owes its hand-on, which nothing writes yet: the step is left, answered with the step and why.
///
/// Scenario: an engine claims a lease at 0 s; a card that the program holds is created in intake at 5 s; the program's investigation of it starts and ends lost at 6 s; the engine advances it at 10 s.
///
/// Expected behavior:
/// - the advance leaves the hand-on of turn 1, for want of what writes it;
/// - the card keeps its three lines, and is due at no time.
#[tokio::test]
async fn a_lost_turns_hand_on_is_left_with_its_step_and_why() {
    let mut both = Both::create().await;
    let held = Held::read();
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &investigation(made, Ending::Lost)).await;

    let advanced = both.advance(10, lease, made, &held).await.unwrap();

    assert_eq!(
        advanced,
        Advanced::Left {
            step: Step::HandOn {
                turn: TurnNumber::new(NonZeroU32::MIN)
            },
            why: Unable::NoHandOn,
        }
    );
    assert_eq!(both.read(made).await.revision.get(), 3);
    assert_eq!(both.due(1_000).await, []);
    both.remove().await;
}

/// A card that carries a tag whose hold stops turns waits for a line (of the log), at no time, where it would otherwise begin a turn.
///
/// Scenario: an engine claims a lease at 0 s; two cards that the program holds are created in intake at 5 s, and one of them is tagged `paused`, whose hold is of turns, at 6 s; the engine follows the log at 8 s, and advances both at 10 s.
///
/// Expected behavior:
/// - the tagged card waits, for no time, and is due at no time;
/// - the other's investigation is left, since no runner runs.
#[tokio::test]
async fn a_card_under_a_hold_of_turns_waits_at_no_time() {
    let mut both = Both::create().await;
    let held = Held::read();
    let lease = both.hold(0, None).await.unwrap().number;
    let [paused, free] = both.created(5, 2).await[..] else {
        panic!("two cards")
    };
    let tag = TagAdded {
        name: TagName::try_from("paused".to_owned()).unwrap(),
        plain: false,
    };
    both.written(6, &[line(paused, Event::TagAdded(tag))]).await;
    both.follow(8, lease, 10).await;

    let waits = both.advance(10, lease, paused, &held).await.unwrap();
    let begins = both.advance(10, lease, free, &held).await.unwrap();

    assert_eq!(waits, Advanced::Waits { until: None });
    assert_eq!(begins, left_investigation());
    assert_eq!(both.due(1_000).await, []);
    both.remove().await;
}

/// A card's yes, and its word on the gate, each change its step as the board reads them.
///
/// Scenario: an engine claims a lease at 0 s; two cards of the type `feature`, which the program holds, are created in intake at 5 s; one is accepted at 6 s; a person moves both into working at 7 s. The engine advances each at 10 s under three policies: one that gates `feature`, one that does not, and one that states no type.
///
/// Expected behavior:
/// - where `feature` is gated, the card with the yes begins a build, and the one without waits for a line (of the log);
/// - where it is not gated, both begin an investigation, in working;
/// - where no type is stated, the card with the yes begins a build, and the one without waits, as where it is gated.
#[tokio::test]
async fn a_yes_and_the_gate_each_change_the_step() {
    let mut both = Both::create().await;
    let gated = Held::under(&typed("{ feature = { gated = true } }"));
    let ungated = Held::under(&typed("{ feature = { gated = false } }"));
    let untyped = Held::read();
    let lease = both.hold(0, None).await.unwrap().number;
    let [yes, awaited] = both.created(5, 2).await[..] else {
        panic!("two cards")
    };
    both.written(6, &[accepted(yes)]).await;
    both.written(7, &[into_working(yes), into_working(awaited)])
        .await;
    let mut answers = Vec::new();

    for held in [&gated, &ungated, &untyped] {
        for card in [yes, awaited] {
            answers.push(both.advance(10, lease, card, held).await.unwrap());
        }
    }

    let build = left_first(Kind::Build);
    let waits = Advanced::Waits { until: None };
    let investigation = left_investigation();
    assert_eq!(
        answers,
        [
            build.clone(),
            waits.clone(),
            investigation.clone(),
            investigation,
            build,
            waits,
        ]
    );
    both.remove().await;
}
