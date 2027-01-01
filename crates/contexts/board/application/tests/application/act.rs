// SPDX-License-Identifier: Apache-2.0
//! What a context above does in a unit that it opened: it locks a card, acts on it with no key, acts again on the card as the first act left it, and finishes. What it writes of a card's turn is in `turns`, of an effect that keeps failing in `effects`, and of the organisation in `organisation`.

mod effects;
mod organisation;
mod turns;

use firstorder_board_application::{
    Act, Card, Failure, Read, Store, TurnLine, act, begin, finish, lock,
};
use wire::board::{ActorId, Command, LinkId, Piece, PlatformCommand, Role, Split, Via, Why};
use wire::flow::{AttemptNumber, AttemptStarted, TurnNumber};
use wire::landing::PullState;
use wire::log::Event;
use wire::{Code, Open};

use crate::commit::code;
use crate::given::{card, create, head, judging, kept, platforms, sent};

/// A platform's command acts in a unit that its caller opened: what it writes is kept when the caller finishes the unit, and a refused one writes nothing and leaves the unit going on.
///
/// Scenario: a person creates the card 1, and takes it; a unit locks the card, and acts the platform's move into working for a pull request opened, then, on the card as that act handed it back, the platform's move into done for work begun, which its table does not open; the unit finishes.
///
/// Expected behavior:
/// - the first act writes one line, and hands back the card in working;
/// - the second is refused `no_such_move`;
/// - once the unit finishes, the store reads the card that the first act handed back, and the log holds one line more.
#[tokio::test]
async fn a_platforms_command_acts_in_a_unit_that_its_caller_opened() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let before = head(&store).await;
    let judging = judging(&["main"]);

    let unit = begin(&store).await.unwrap();
    let (unit, read) = lock(&store, unit, card(1)).await.unwrap();
    let locked = folded(read);
    let (unit, moved) = act(
        &store,
        unit,
        &judging,
        platform(&locked, Role::Working, Why::PullOpened),
    )
    .await
    .unwrap();
    let moved = moved.unwrap();
    let working = moved.card.clone().unwrap();
    let (unit, refused) = act(
        &store,
        unit,
        &judging,
        platform(&working, Role::Done, Why::Begun),
    )
    .await
    .unwrap();
    finish(&store, unit).await.unwrap();
    let after = head(&store).await;
    let card = folded(store.read_card(card(1)).await.unwrap());
    empty.remove().await.unwrap();

    assert_eq!(moved.entries.len(), 1);
    assert_eq!(working.role, Open::Known(Role::Working));
    assert_eq!(code(&refused), Some(Code::NoSuchMove));
    assert_eq!(card, working);
    assert_eq!(
        after.map(|seq| seq.get().get()),
        before.map(|seq| seq.get().get() + 1)
    );
}

/// A second act on a card in one unit is decided on the card as the first act left it: a move that the first made, acted again, is refused.
///
/// Scenario: a person creates the card 1, and takes it; a unit locks the card, and acts the platform's move into working for a pull request opened, then the same move on the card as that act handed it back; the unit finishes.
///
/// Expected behavior:
/// - the first move writes one line, and the second is refused `no_such_move`, since the card is in working already;
/// - the log holds one line more.
#[tokio::test]
async fn a_second_act_on_a_card_is_decided_on_the_card_as_the_first_left_it() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let before = head(&store).await;
    let judging = judging(&["main"]);

    let unit = begin(&store).await.unwrap();
    let (unit, read) = lock(&store, unit, card(1)).await.unwrap();
    let locked = folded(read);
    let into_working = |card| platform(card, Role::Working, Why::PullOpened);
    let (unit, moved) = act(&store, unit, &judging, into_working(&locked))
        .await
        .unwrap();
    let working = moved.clone().unwrap().card.unwrap();
    let (unit, again) = act(&store, unit, &judging, into_working(&working))
        .await
        .unwrap();
    finish(&store, unit).await.unwrap();
    let after = head(&store).await;
    empty.remove().await.unwrap();

    assert_eq!(moved.map(|acted| acted.entries.len()), Ok(1));
    assert_eq!(code(&again), Some(Code::NoSuchMove));
    assert_eq!(
        after.map(|seq| seq.get().get()),
        before.map(|seq| seq.get().get() + 1)
    );
}

/// The platform's command to a card, and what it found of the card's pulls, are refused where the policy that judges them does not state the card's board, as a caller's command is, and nothing of either is written.
///
/// Scenario: a person creates the card 1 on the board `main`; a unit locks the card, and acts on it, judged by a policy that states the board `side` alone, the platform's move into working for a pull request opened, and then that a pull of it is open; the unit finishes.
///
/// Expected behavior:
/// - each is refused `bug`, and the unit goes on;
/// - the log's head does not move.
#[tokio::test]
async fn a_platforms_command_and_what_it_found_on_a_board_that_the_policy_does_not_state_are_refused_bug()
 {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let before = head(&store).await;
    let judging = judging(&["side"]);

    let mut unit = begin(&store).await.unwrap();
    let read;
    (unit, read) = lock(&store, unit, card(1)).await.unwrap();
    let locked = folded(read);
    let mut refused = Vec::new();
    for given in [
        platform(&locked, Role::Working, Why::PullOpened),
        Act::Found {
            card: &locked,
            found: &[(LinkId::numbered(0xa_0001), PullState::Open)],
            actor: ActorId::numbered(0xf001),
        },
    ] {
        let answer;
        (unit, answer) = act(&store, unit, &judging, given).await.unwrap();
        refused.push(code(&answer));
    }
    finish(&store, unit).await.unwrap();
    let after = head(&store).await;
    empty.remove().await.unwrap();

    assert_eq!(refused, [Some(Code::Bug), Some(Code::Bug)]);
    assert_eq!(after, before);
}

/// A line of a card's turn is written though the policy does not state the card's board, since nothing judges it, and a second act in the unit goes on from the card as the line left it.
///
/// Scenario: a person creates the card 1 on the board `main`; through the store run as the platform's database role, a unit locks the card, and acts on it, by a policy that states the board `side` alone, that an attempt of its turn was heard to run, twice, the second time on the card as the first act handed it back; the unit finishes.
///
/// Expected behavior:
/// - each act writes its one line, `attempt.started`, by the platform's actor through the engine, under the policy's number, at the card's next revision;
/// - the store reads the card that the second act handed back, still on the board `main`;
/// - the log holds two lines more.
#[tokio::test]
async fn a_turns_line_is_written_on_a_board_that_the_policy_does_not_state() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let before = head(&store).await;
    let judging = judging(&["side"]);
    let heard = AttemptStarted {
        turn: TurnNumber::FIRST,
        attempt: AttemptNumber::FIRST,
    };
    let actor = ActorId::numbered(0xf001);
    let engines = platforms(&empty);

    let unit = begin(&engines).await.unwrap();
    let (mut unit, read) = lock(&engines, unit, card(1)).await.unwrap();
    let locked = folded(read);
    let (mut left, mut wrote) = (locked.clone(), Vec::new());
    for _ in 1..=2 {
        let turn = Act::Turn {
            card: &left,
            lines: &[TurnLine::Heard(heard)],
            actor,
        };
        let acted;
        (unit, acted) = act(&engines, unit, &judging, turn).await.unwrap();
        let acted = acted.unwrap();
        wrote.extend(acted.entries);
        left = acted.card.unwrap();
    }
    finish(&engines, unit).await.unwrap();
    let after = head(&store).await;
    let read = folded(store.read_card(card(1)).await.unwrap());
    empty.remove().await.unwrap();

    let [first, second] = &wrote[..] else {
        panic!("one line an act: {wrote:?}")
    };
    for (entry, on) in [(first, 1), (second, 2)] {
        assert_eq!(entry.event, Event::AttemptStarted(heard), "act {on}");
        let by = (entry.actor, &entry.via, entry.policy);
        let policy = judging.policy;
        assert_eq!(by, (actor, &Open::Known(Via::Engine), policy), "act {on}");
        let revision = entry.spot.unwrap().revision.get();
        assert_eq!(revision, locked.revision.get() + on, "act {on}");
    }
    assert_eq!((&read, &read.board), (&left, &locked.board));
    assert_eq!(
        after.map(|seq| seq.get().get()),
        before.map(|seq| seq.get().get() + 2)
    );
}

/// Returns a split into the cards numbered `pieces`.
pub(crate) fn split(pieces: &[u8]) -> Command {
    Command::Split(Split {
        pieces: pieces
            .iter()
            .map(|n| Piece {
                card: card(*n),
                title: format!("The piece {n}"),
            })
            .collect(),
    })
}

/// Returns whether `failure` is `Misused`.
pub(crate) const fn misused(failure: Option<&Failure>) -> bool {
    match failure {
        Some(Failure::Misused(_)) => true,
        Some(
            Failure::Busy(_)
            | Failure::Lost
            | Failure::Raced
            | Failure::Unread(_)
            | Failure::Corrupt(_)
            | Failure::AnotherStore {
                code: _,
                sentence: _,
            },
        )
        | None => false,
    }
}

/// Returns the platform's move of `card` into `to`, for `why`.
pub(crate) fn platform(card: &Card, to: Role, why: Why) -> Act<'_> {
    Act::Platform {
        card,
        command: PlatformCommand::Move { to, why },
        actor: ActorId::numbered(0xf001),
    }
}

/// Returns the card that `read` folded.
pub(crate) fn folded(read: Option<Read>) -> Card {
    match read {
        Some(Read::Card(card)) => *card,
        Some(Read::Newer {
            board: _,
            kind: _,
            v: _,
        })
        | None => panic!("the card is kept, and read"),
    }
}
