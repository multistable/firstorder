// SPDX-License-Identifier: Apache-2.0
//! What a context above does in a unit that it opened: it locks a card, acts on it with no key, acts again on the card as the first act left it, and finishes. What it writes of a card's turn is in `turns`.

mod turns;

use firstorder_board_application::{
    Act, Card, Failure, Read, Store, TurnLine, act, begin, finish, lock,
};
use wire::board::{ActorId, Command, LinkId, Piece, PlatformCommand, Role, Split, Why};
use wire::flow::{AttemptNumber, AttemptStarted, TurnNumber};
use wire::landing::PullState;
use wire::{Code, Open};

use crate::commit::code;
use crate::given::{board, caller, card, create, head, judging, kept, sent};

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

/// What the platform writes of a card is refused where the policy that judges it does not state the card's board, as a command is, and nothing of it is written: a line of the card's turn, and what was found of its pulls.
///
/// Scenario: a person creates the card 1 on the board `main`; a unit locks the card, and acts on it, judged by a policy that states the board `side` alone, that an attempt of its turn was heard to run, and then that a pull of it is open; the unit finishes.
///
/// Expected behavior:
/// - each is refused `bug`, and the unit goes on;
/// - the log's head does not move.
#[tokio::test]
async fn what_the_platform_writes_on_a_board_that_the_policy_does_not_state_is_refused_bug() {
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
        Act::Turn {
            card: &locked,
            lines: &[TurnLine::Heard(AttemptStarted {
                turn: TurnNumber::FIRST,
                attempt: AttemptNumber::FIRST,
            })],
            actor: ActorId::numbered(0xf001),
        },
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

/// A command that makes a card is not acted in a unit that its caller opened, even one that locked the card and its board, since only `commit` takes the board's next number for it, whatever board it names: a create, and a split of a card that the store holds.
///
/// Scenario: under the policy of the board `main`, the card 1 is created; a unit is begun and locks the board `main` itself, through the store, then the card 2, as `commit` would, and a create of the card 2 is acted in it; then another unit does the same with a create of the card 3 that names the board `side`, which the policy does not state; last, a unit locks `main` and the card 1, and acts a split of the card 1 into the cards 5 and 6.
///
/// Expected behavior:
/// - each act fails as `Misused`, and the log holds nothing past the card 1's create.
#[tokio::test]
async fn a_command_that_makes_a_card_is_not_acted_in_a_callers_unit() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let before = head(&store).await;
    let acted = |n: u8, on: Option<&'static str>| {
        let store = &store;
        async move {
            let unit = begin(store).await.unwrap();
            let (unit, _) = store.lock_board(unit, &board("main")).await.unwrap();
            let (unit, _) = lock(store, unit, card(n)).await.unwrap();
            let creating = create(n, on);
            let made = Act::Sent {
                card: None,
                command: &creating,
                caller: &caller(),
            };
            act(store, unit, &judging(&["main"]), made).await.err()
        }
    };

    let unit = begin(&store).await.unwrap();
    let (unit, _) = store.lock_board(unit, &board("main")).await.unwrap();
    let (unit, read) = lock(&store, unit, card(1)).await.unwrap();
    let (first, pieces) = (folded(read), split(&[5, 6]));
    let splitting = Act::Sent {
        card: Some(&first),
        command: &pieces,
        caller: &caller(),
    };
    let split_met = act(&store, unit, &judging(&["main"]), splitting)
        .await
        .err();

    let met = [
        acted(2, None).await,
        acted(3, Some("side")).await,
        split_met,
    ];
    let after = head(&store).await;
    empty.remove().await.unwrap();

    assert_eq!(
        met.map(|failure| misused(failure.as_ref())),
        [true, true, true]
    );
    assert_eq!(after, before);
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
        Some(Failure::Busy(_) | Failure::Lost | Failure::Raced | Failure::Corrupt(_)) | None => {
            false
        }
    }
}

/// Returns the platform's move of `card` into `to`, for `why`.
fn platform(card: &Card, to: Role, why: Why) -> Act<'_> {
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
        Some(Read::Newer { kind: _, v: _ }) | None => panic!("the card is kept, and read"),
    }
}
