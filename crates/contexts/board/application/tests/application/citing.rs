// SPDX-License-Identifier: Apache-2.0
//! Cited words, judged by who wrote them: the sort of actor that their door says.

use std::str::FromStr;

use firstorder_board_application::{Read, commit, read_card};
use wire::access::{Caller, Kind, Role as PersonRole, Turn};
use wire::board::{ActorId, Command, Move, Role};
use wire::{Code, Open};

use crate::commit::code;
use crate::given::{card, comment, comment_id, judging, kept, key, person, sent, untaken};

/// A turn drops a card on its reporter's words written through the page, and not on words that the reporter's laptop wrote, since the door that words came through says who wrote them.
///
/// Scenario: a person creates the card 1, untaken, and is its reporter; they comment on it through the page, and their laptop comments on it too; a live turn of the card moves it into dropped citing the laptop's comment, then the page's.
///
/// Expected behavior:
/// - the move that cites the laptop's words, an agent's, is refused `not_a_person`;
/// - the move that cites the page's words commits, and the card is in dropped.
#[tokio::test]
async fn a_turn_drops_a_card_on_its_reporters_words_through_the_page_and_not_their_laptops() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let judging = judging(&["main"]);
    sent(&store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    sent(&store, card(1), &comment(1, "Drop it."), "page")
        .await
        .unwrap();
    let laptop = Caller::Laptop {
        actor: person(),
        role: PersonRole::Engineer,
    };
    let laptops = comment(2, "Drop it.");
    commit(
        &store,
        &judging,
        card(1),
        &laptops,
        &laptop,
        &key("laptop"),
        None,
    )
    .await
    .unwrap();
    let turn = Caller::Turn(Turn {
        actor: ActorId::from_str("00000000-0000-0000-0000-00000000d001").unwrap(),
        kind: Kind::Build,
        card: card(1),
        live: true,
    });
    let (on_laptops, on_page) = (dropping(2), dropping(1));

    let refused = commit(
        &store,
        &judging,
        card(1),
        &on_laptops,
        &turn,
        &key("laptops"),
        None,
    )
    .await;
    let dropped = commit(
        &store,
        &judging,
        card(1),
        &on_page,
        &turn,
        &key("page"),
        None,
    )
    .await;
    let read = read_card(&store, card(1)).await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(code(&refused), Some(Code::NotAPerson));
    assert!(dropped.is_ok(), "{dropped:?}");
    let role = match read {
        Some(Read::Card(card)) => Some(card.role),
        Some(Read::Newer { kind: _, v: _ }) | None => None,
    };
    assert_eq!(role, Some(Open::Known(Role::Dropped)));
}

/// Returns a move into dropped that cites the comment numbered `n`.
fn dropping(n: u8) -> Command {
    Command::Move(Move {
        to: Role::Dropped,
        cites: Some(comment_id(n)),
    })
}
