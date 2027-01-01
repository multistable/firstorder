// SPDX-License-Identifier: Apache-2.0
//! Advancing a card that is due, on one database that holds the board's store, the flow's and access's, under the policy that the store kept last: the step that the flow decides of the card, taken where nothing holds it back, and when the card is next due. The clauses of the advance's law that read the card's situation are in `clauses`, what it says of a card that it hands on in `handed_on`, what it leaves of a card whose lock another unit holds in `passed_over`, and of one that holds an unread line in `unread`, and whether it leaves the card owing the reading of its pulls in `reads`.

mod clauses;
mod failing;
mod handed_on;
mod passed_over;
mod reads;
mod unread;

use std::collections::BTreeMap;
use std::str::FromStr;

use access_infrastructure::PostgresStore as AccessStore;
use board_application::{Card, Read, read_card};
use board_ports::Line;
use flow_application::{
    Advanced, Begin, EngineParts, Failure, LeaseNumber, Step, Turned, Unable, advance,
};
use flow_infrastructure::{PostgresAttempts, PostgresEffects, PostgresStore as FlowStore};
use landing_application::Landing;
use landing_application::testing::Scripted;
use wire::access::Kind;
use wire::board::{
    ActorId, CardAccepted, CardId, CommentAdded, LinkAdded, LinkKind, LinkRemoved, Role, Via, Why,
};
use wire::flow::{
    AttemptClaimed, AttemptNumber, AttemptRef, Ending, Occasion, RunnerId, SessionNumber, Spend,
    TurnEnded, TurnNumber, TurnStarted, UsdMicros,
};
use wire::log::Event;
use wire::object::Id;
use wire::{Open, Sample, Time};

use super::offers::EngineKey;
use super::{Both, at, card, line};
use crate::policy::policy;

/// The engine's parts in one organisation, over the board's store `B`, which signs its work orders by [`EngineKey`].
pub(super) type Parts<B> =
    EngineParts<B, FlowStore, PostgresAttempts, PostgresEffects, AccessStore, EngineKey>;

impl Both {
    /// Returns the engine's parts in the organisation, over `board`, the board's store as the test gives it, as the platform's actor, which signs its work orders by [`EngineKey`]; landing reads no forge, and no code is exchanged there.
    pub(super) fn parts<B>(&self, board: B) -> Parts<B> {
        EngineParts {
            board,
            flow: self.flow(),
            attempts: self.attempts(),
            effects: self.effects(),
            access: self.access(),
            landing: Landing::new(Scripted::default()).into(),
            exchange: None,
            signatures: EngineKey::held(),
            organisation: self.organisation.clone(),
            actor: platform(),
        }
    }

    /// Advances `card` for the lease numbered `lease`, in a unit at `seconds`, under the policy that the store kept last, as the platform's actor.
    async fn advance(
        &self,
        seconds: u32,
        lease: LeaseNumber,
        card: CardId,
    ) -> Result<Advanced, Failure> {
        advance(&self.parts(self.board(seconds)), lease, card).await
    }

    /// Advances `card` as [`Both::advance`] does, and returns what it answered, where it does not fail.
    pub(super) async fn advanced(
        &self,
        seconds: u32,
        lease: LeaseNumber,
        card: CardId,
    ) -> Advanced {
        self.advance(seconds, lease, card).await.unwrap()
    }

    /// Returns `card` as the board reads it now.
    pub(super) async fn read(&self, card: CardId) -> Card {
        match read_card(&self.board(0), card).await.unwrap() {
            Some(Read::Card(card)) => *card,
            other => panic!("the card does not read: {other:?}"),
        }
    }
}

/// Returns the platform's actor.
pub(super) fn platform() -> ActorId {
    ActorId::from_str("00000000-0000-0000-0000-0000000000e0").unwrap()
}

/// Returns a line of `event` on `card` by the platform, through the engine.
fn engine_line(card: CardId, event: Event) -> Line {
    Line {
        actor: platform(),
        via: Via::Engine,
        ..line(card, event)
    }
}

/// Returns the person's yes on `card`.
pub(super) fn accepted(card: CardId) -> Line {
    line(
        card,
        Event::CardAccepted(CardAccepted::samples().swap_remove(0)),
    )
}

/// Returns the person's link of the kind `duplicate` on `card`, numbered as the sample's.
fn duplicated(card: CardId) -> (Line, Line) {
    let mut link = LinkAdded::samples().swap_remove(0);
    link.kind = LinkKind::duplicate();
    let removed = LinkRemoved {
        link: link.link,
        reason: "Not the same.".to_owned(),
    };
    (
        line(card, Event::LinkAdded(link)),
        line(card, Event::LinkRemoved(removed)),
    )
}

/// Returns the lines of an investigation's first turn on `card`, started and then ended done by the program.
fn investigated(card: CardId) -> [Line; 2] {
    investigation(card, Ending::Completed)
}

/// Returns the lines of an investigation's first turn on `card`, started and then ended by the program as `how` says.
pub(super) fn investigation(card: CardId, how: impl Into<Open<Ending>>) -> [Line; 2] {
    [
        engine_line(
            card,
            Event::TurnStarted(TurnStarted {
                turn: TurnNumber::FIRST,
                session: SessionNumber::FIRST,
                kind: Open::Known(Kind::Investigate),
                occasion: Open::Known(Occasion::First),
                may_read: None,
            }),
        ),
        engine_line(
            card,
            Event::TurnEnded(TurnEnded {
                turn: TurnNumber::FIRST,
                attempt: AttemptNumber::FIRST,
                how: how.into(),
                spend: Spend {
                    usd_micros: UsdMicros::new(0).unwrap(),
                },
                read_through: None,
            }),
        ),
    ]
}

/// Returns the answer that leaves the beginning of a card's investigation, its first turn in session 1, since the organisation has no pool.
pub(super) fn left_investigation() -> Advanced {
    left_first(Kind::Investigate)
}

/// Returns the answer that leaves the beginning of a card's first turn, of `kind`, in session 1, since the organisation has no pool.
pub(super) fn left_first(kind: Kind) -> Advanced {
    Advanced::Left {
        step: Step::Begin(Begin {
            turn: TurnNumber::FIRST,
            session: SessionNumber::FIRST,
            kind,
            occasion: Occasion::First,
        }),
        why: Unable::NoPool,
    }
}

/// Returns the answer that leaves the beginning of a card's turn `turn`, of `kind`, in session 1, since the organisation is paused.
pub(super) fn kept_back(turn: TurnNumber, kind: Kind) -> Advanced {
    Advanced::Left {
        step: Step::Begin(Begin {
            turn,
            session: SessionNumber::FIRST,
            kind,
            occasion: Occasion::First,
        }),
        why: Unable::Paused,
    }
}

/// Returns the time that `advanced` waits until, where it is a wait for a time.
fn waits_until(advanced: &Advanced) -> Option<Time> {
    match advanced {
        Advanced::Waits { until } => *until,
        Advanced::Moved { to: _, why: _ }
        | Advanced::Retired
        | Advanced::Turned(_)
        | Advanced::Left { step: _, why: _ }
        | Advanced::Newer { kind: _, v: _ }
        | Advanced::Unjudged
        | Advanced::Superseded
        | Advanced::Overtaken
        | Advanced::PassedOver => None,
    }
}

/// A due card that a person accepted moves by the platform's move that the yes calls for, sent as the platform's command in the advance's unit, and is then due at no time.
///
/// Scenario: an engine claims a lease at 0 s; a card that the program holds is created in intake at 5 s, and a person accepts it at 6 s; the engine follows the log at 8 s, and advances the card at 10 s.
///
/// Expected behavior:
/// - the card moves into waiting to start, for `accepted`, by a third line;
/// - it is due at no time.
#[tokio::test]
async fn a_due_card_moves_by_the_platforms_move_that_its_line_calls_for() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[accepted(made)]).await;
    both.follow(8, lease, 10).await;

    let advanced = both.advance(10, lease, made).await.unwrap();
    let after = both.read(made).await;

    assert_eq!(
        advanced,
        Advanced::Moved {
            to: Role::WaitingToStart,
            why: Why::Accepted
        }
    );
    assert_eq!(after.role, Open::Known(Role::WaitingToStart));
    assert_eq!(after.revision.get(), 3);
    assert_eq!(both.due(1_000).await, []);
    both.remove().await;
}

/// A move that a line calls for is not sent where the board does not offer its code on the card: the card takes the next step that the flow decides.
///
/// Scenario: an engine claims a lease at 0 s; a card that the program holds is created in intake at 5 s; a person links it as a duplicate at 6 s and removes the link at 7 s; the engine advances it at 10 s.
///
/// Expected behavior:
/// - the board offers no `duplicate`, and no move is sent: the card's next step, beginning its investigation, is left, since the organisation has no pool;
/// - the card stays in intake, with its three lines.
#[tokio::test]
async fn a_move_that_the_board_does_not_offer_is_not_sent() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    let (linked, unlinked) = duplicated(made);
    both.written(6, &[linked]).await;
    both.written(7, &[unlinked]).await;

    let advanced = both.advance(10, lease, made).await.unwrap();
    let after = both.read(made).await;

    assert_eq!(advanced, left_investigation());
    assert_eq!(after.role, Open::Known(Role::Intake));
    assert_eq!(after.revision.get(), 3);
    both.remove().await;
}

/// The beginning of a turn that has no pool to be offered to is left: nothing of the card changes, no line is written, the card is due at no time, and the answer names the step and why.
///
/// Scenario: an engine claims a lease at 0 s; a card that the program holds is created in intake at 5 s; the engine follows the log at 8 s, which makes the card due, and advances the card at 10 s.
///
/// Expected behavior:
/// - before the advance, the card is due by 8 s;
/// - the advance leaves the beginning of the card's investigation, since the organisation has no pool;
/// - the card stays in intake, with its one line, and is due at no time.
#[tokio::test]
async fn a_step_that_the_program_cannot_take_is_left_and_changes_nothing() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.follow(8, lease, 10).await;
    let due = both.due(8).await;

    let advanced = both.advance(10, lease, made).await.unwrap();
    let after = both.read(made).await;

    assert_eq!(due, [made]);
    assert_eq!(advanced, left_investigation());
    assert_eq!(after.role, Open::Known(Role::Intake));
    assert_eq!(after.revision.get(), 1);
    assert_eq!(both.due(1_000).await, []);
    both.remove().await;
}

/// A card whose turn a pool claimed is due at the turn's limit, and there the engine ends the turn.
///
/// Scenario: an engine claims a lease at 0 s; a card that the program holds is created in intake at 5 s; the program's investigation of it starts at 6 s, and a pool claims its first attempt at 7 s; the engine advances the card a second before the turn's limit, four hours after the claim, and then at it.
///
/// Expected behavior:
/// - before its limit the card waits until it, and is due then, and not a second before;
/// - at its limit the advance ends turn 1 at its first attempt, over its deadline, by the card's fourth line, and the card is due at no time until that line is followed.
#[tokio::test]
async fn a_turn_is_due_at_its_limit_and_is_ended_there() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    let started = engine_line(
        made,
        Event::TurnStarted(TurnStarted {
            turn: TurnNumber::FIRST,
            session: SessionNumber::FIRST,
            kind: Open::Known(Kind::Investigate),
            occasion: Open::Known(Occasion::First),
            may_read: None,
        }),
    );
    both.written(6, &[started]).await;
    let claimed = engine_line(
        made,
        Event::AttemptClaimed(AttemptClaimed {
            turn: TurnNumber::FIRST,
            attempt: AttemptNumber::FIRST,
            pool: Id::try_from("default".to_owned()).unwrap(),
            runner: "runner-1".parse::<RunnerId>().unwrap(),
        }),
    );
    both.written(7, &[claimed]).await;

    let before = both.advance(14_406, lease, made).await.unwrap();
    let due = (both.due(14_406).await, both.due(14_407).await);
    let ended = both.advance(14_407, lease, made).await.unwrap();
    let after = both.read(made).await;

    assert_eq!(
        before,
        Advanced::Waits {
            until: Some(at(14_407))
        }
    );
    assert_eq!(due, (vec![], vec![made]));
    assert_eq!(
        ended,
        Advanced::Turned(Turned::Ended(
            AttemptRef {
                card: made,
                turn: TurnNumber::FIRST,
                attempt: AttemptNumber::FIRST,
            },
            Ending::OverDeadline
        ))
    );
    assert_eq!(after.revision.get(), 4);
    assert_eq!(both.due(100_000).await, []);
    both.remove().await;
}

/// A wait for a time keeps that time as the card's due time.
///
/// Scenario: an engine claims a lease at 0 s; a card that the program holds is created in intake at 5 s; the program's investigation of it starts and ends done at 6 s; a person comments on it at 20 s; the engine advances it at 21 s.
///
/// Expected behavior:
/// - the card waits for its news to gather, until a time after the comment;
/// - it is due by that time, and not a second before.
#[tokio::test]
async fn a_wait_keeps_its_time_as_the_cards_due_time() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &investigated(made)).await;
    let mut comment = CommentAdded::samples().swap_remove(0);
    comment.reply_to = None;
    both.written(20, &[line(made, Event::CommentAdded(comment))])
        .await;

    let advanced = both.advance(21, lease, made).await.unwrap();

    let until = waits_until(&advanced).unwrap();
    let seconds = seconds(until);
    assert!(seconds > 20, "{seconds}");
    assert_eq!(both.due(seconds - 1).await, []);
    assert_eq!(both.due(seconds).await, [made]);
    both.remove().await;
}

/// Advancing a card twice leaves what advancing it once left: the second advance takes the next step, and sends no move again.
///
/// Scenario: an engine claims a lease at 0 s; a card that the program holds is created in intake at 5 s, and a person accepts it at 6 s; the engine advances it at 10 s and again at 11 s.
///
/// Expected behavior:
/// - the first advance moves the card into waiting to start, for `accepted`;
/// - the second leaves the beginning of the card's build, its first turn in session 1, since the organisation has no pool: it sends no move again, and the card stays in waiting to start, with its three lines.
#[tokio::test]
async fn advancing_twice_leaves_what_once_leaves() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[accepted(made)]).await;

    let first = both.advance(10, lease, made).await.unwrap();
    let second = both.advance(11, lease, made).await.unwrap();
    let after = both.read(made).await;

    assert_eq!(
        first,
        Advanced::Moved {
            to: Role::WaitingToStart,
            why: Why::Accepted
        }
    );
    assert_eq!(second, left_first(Kind::Build));
    assert_eq!(after.role, Open::Known(Role::WaitingToStart));
    assert_eq!(after.revision.get(), 3);
    both.remove().await;
}

/// An engine whose lease another claimed advances nothing: the answer says so, and the card is as it was.
///
/// Scenario: an engine claims a lease at 0 s; a card is created at 5 s and accepted at 6 s; another engine claims a lease at 50 s; the first advances the card at 51 s.
///
/// Expected behavior:
/// - the advance answers that the lease was superseded;
/// - the card stays in intake, with its two lines.
#[tokio::test]
async fn a_superseded_engine_advances_nothing() {
    let mut both = Both::create().await;
    let first = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[accepted(made)]).await;
    both.hold(50, None).await.unwrap();

    let advanced = both.advance(51, first, made).await.unwrap();
    let after = both.read(made).await;

    assert_eq!(advanced, Advanced::Superseded);
    assert_eq!(after.role, Open::Known(Role::Intake));
    assert_eq!(after.revision.get(), 2);
    both.remove().await;
}

/// A card that the board does not hold is the advance's error, since only a due time kept wrongly names one.
///
/// Scenario: an engine claims a lease at 0 s, and advances a card that no line created at 10 s.
///
/// Expected behavior:
/// - the advance fails, naming the card.
#[tokio::test]
async fn a_card_that_the_board_does_not_hold_is_an_error() {
    let both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;

    let failed = both.advance(10, lease, card(99)).await;

    assert_eq!(failed, Err(Failure::NoSuchCard(card(99))));
    both.remove().await;
}

/// Returns the whole seconds from the tests' epoch to `time`.
fn seconds(time: Time) -> u32 {
    u32::try_from(time.seconds_since(at(0))).unwrap()
}

/// Returns the files of the tests' policy, but that its one board is `ot`, and not the board of the tests' cards.
pub(super) fn elsewhere() -> BTreeMap<String, String> {
    let mut files = policy();
    let board = files["board.toml"].replace(
        "id = \"fo\"\nprefix = \"FO\"",
        "id = \"ot\"\nprefix = \"OT\"",
    );
    files.insert("board.toml".to_owned(), board);
    files
}

/// Returns the files of the tests' policy, but that its tag `paused` holds nothing.
pub(super) fn unheld() -> BTreeMap<String, String> {
    let mut files = policy();
    files.insert(
        "tags.toml".to_owned(),
        "[tag.paused]\nmeans = \"Paused.\"\n".to_owned(),
    );
    files
}
