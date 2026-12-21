// SPDX-License-Identifier: Apache-2.0
//! What a context above does in a unit that it opened: it locks a card, acts on it with no key, and finishes.

use std::str::FromStr;

use firstorder_board_application::{Act, Card, Failure, Read, Store, act, begin, finish, lock};
use wire::board::{ActorId, PlatformCommand, Role, Why};
use wire::{Code, Open};

use crate::commit::code;
use crate::given::{board, caller, card, create, head, judging, kept, sent};

/// A platform's command acts in a unit that its caller opened: what it writes is kept when the caller finishes the unit, and a refused one writes nothing and leaves the unit going on.
///
/// Scenario: a person creates the card 1, and takes it; a unit locks the card, and acts the platform's move into working for a pull request opened, then the platform's move into done for work begun, which its table does not open; the unit finishes.
///
/// Expected behavior:
/// - the first act writes one line;
/// - the second is refused `no_such_move`;
/// - once the unit finishes, the card is in working, and the log holds one line more.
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
    let (unit, refused) = act(
        &store,
        unit,
        &judging,
        platform(&locked, Role::Done, Why::Begun),
    )
    .await
    .unwrap();
    finish(&store, unit).await.unwrap();
    let after = head(&store).await;
    let card = folded(store.read_card(card(1)).await.unwrap());
    empty.remove().await.unwrap();

    assert_eq!(moved.map(|entries| entries.len()), Ok(1));
    assert_eq!(code(&refused), Some(Code::NoSuchMove));
    assert_eq!(card.role, Open::Known(Role::Working));
    assert_eq!(
        after.map(|seq| seq.get().get()),
        before.map(|seq| seq.get().get() + 1)
    );
}

/// A command that makes a card is not acted in a unit that its caller opened, even one that locked the card and its board, since only `commit` takes the board's next number for it.
///
/// Scenario: a unit is begun and locks the board `main` itself, through the store, then the card 2, as `commit` would; a create of the card 2 is acted in it.
///
/// Expected behavior:
/// - the act fails as `Misused`, and the log holds nothing.
#[tokio::test]
async fn a_command_that_makes_a_card_is_not_acted_in_a_callers_unit() {
    let empty = kept(&["main"]).await;
    let store = empty.store();

    let unit = begin(&store).await.unwrap();
    let (unit, _) = store.lock_board(unit, &board("main")).await.unwrap();
    let (unit, _) = lock(&store, unit, card(2)).await.unwrap();
    let met = act(
        &store,
        unit,
        &judging(&["main"]),
        Act::Sent {
            card: None,
            command: &create(2, None),
            caller: &caller(),
        },
    )
    .await
    .err();
    let after = head(&store).await;
    empty.remove().await.unwrap();

    let misused = match met {
        Some(Failure::Misused(_)) => true,
        Some(Failure::Busy | Failure::Lost | Failure::Raced | Failure::Corrupt(_)) | None => false,
    };
    assert!(misused);
    assert_eq!(after, None);
}

/// Returns the platform's move of `card` into `to`, for `why`.
fn platform(card: &Card, to: Role, why: Why) -> Act<'_> {
    Act::Platform {
        card,
        command: PlatformCommand::Move { to, why },
        actor: ActorId::from_str("00000000-0000-0000-0000-00000000f001").unwrap(),
    }
}

/// Returns the card that `read` folded.
fn folded(read: Option<Read>) -> Card {
    match read {
        Some(Read::Card(card)) => *card,
        Some(Read::Newer { kind: _, v: _ }) | None => panic!("the card is kept, and read"),
    }
}
