// SPDX-License-Identifier: Apache-2.0
//! Law 100: what a card's view tells of the card's close, to whoever reads the card: how it was closed, by whom and through which door, for as long as it stands closed.

use wire::access::{Caller, Role, Surface};
use wire::board::{ActorId, Close, Closing, Command, Move, Reopen, Role as Column, Via};

use super::{HOLDER, reading, viewed};
use crate::given::{self, commit, create, kept};

/// A card's view says who closed the card, and through which door, to whoever reads it, for as long as it stands closed, whatever closed it: a close, which says how, or a move, which does not.
///
/// Scenario: the person of the tests creates the card 1, which has no engineer; their laptop closes it as answered; they reopen it; and an engineer who is nobody to it moves it into dropped from a page. The card is viewed after each by a reporter who is nobody to it.
///
/// Expected behavior:
/// - once it is created, and once it is reopened, the view tells of no close;
/// - after the laptop's close, it says that the card was closed as answered, by the laptop's person, through a laptop;
/// - after the move, it says that the engineer closed it, through the page, and not how.
#[tokio::test]
async fn a_card_says_who_closed_it_for_as_long_as_it_stands_closed() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let third = ActorId::numbered(0xe003);
    let reading = reading(&[third]);
    let laptop = Caller::Laptop {
        actor: given::person(),
        role: Role::Engineer,
    };
    let holder = Caller::Person {
        actor: HOLDER,
        role: Role::Engineer,
        surface: Surface::Page,
    };
    let close = Close {
        how: Closing::Answer,
        words: None,
    };
    let reopen = Reopen {
        reason: "It was no answer.".to_owned(),
    };
    let steps = [
        (given::caller(), create(1, None)),
        (laptop, Command::Close(close)),
        (given::caller(), Command::Reopen(reopen)),
        (
            holder,
            Command::Move(Move {
                to: Column::Dropped,
            }),
        ),
    ];

    let mut told = Vec::new();
    for (at, (caller, command)) in steps.iter().enumerate() {
        let (one, key) = (given::card(1), given::key(&format!("step-{at}")));
        commit(&store, &reading, one, command, caller, &key, None)
            .await
            .unwrap();
        let closed = viewed(&store, &reading, third).await.closed;
        told.push(closed.map(|closed| (closed.how, closed.by, closed.via)));
    }
    empty.remove().await.unwrap();

    let answered = (
        Some(Closing::Answer.into()),
        Some(given::person()),
        Some(Via::Laptop.into()),
    );
    let dropped = (None, Some(HOLDER), Some(Via::Page.into()));
    assert_eq!(told, [None, Some(answered), None, Some(dropped)]);
}
