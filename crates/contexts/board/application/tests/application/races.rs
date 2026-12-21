// SPDX-License-Identifier: Apache-2.0
//! A create that another unit beat to a card of the same id runs once more, and finds what the other kept.

use std::num::NonZeroU32;

use board_ports::Line;
use firstorder_board_application::{Store, commit};
use wire::board::{CardCreated, Via};
use wire::log::Event;
use wire::{Code, Sample};

use crate::commit::code;
use crate::given::{board, caller, card, create, judging, kept, key, person};

/// A create that another unit beat to a card of the same id, on another board, runs once more, and is refused `duplicate`, which its key keeps.
///
/// Scenario: on a store whose policy states the boards `main` and `side`, a unit locks `side` and the card 9, creates the card 9 on `side` and holds before it finishes; meanwhile a person creates the card 9 on `main`, whose unit comes to wait for the first's; the first finishes; the person's create is sent again under its key.
///
/// Expected behavior:
/// - the create is refused `duplicate`, and the same refusal answers it again;
/// - the card 9 is on `side`, and the next card of `main` still takes the number 1.
#[tokio::test]
async fn a_create_that_another_unit_beat_to_its_card_runs_once_more_and_is_refused_duplicate() {
    let empty = kept(&["main", "side"]).await;
    let store = empty.store();
    let both = judging(&["main", "side"]);
    let unit = store.begin().await.unwrap();
    let (unit, number) = store.lock_board(unit, &board("side")).await.unwrap();
    let (unit, _) = store.lock(unit, card(9)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let (holding, _) = store
        .append(unit, &[created_on_side(number)])
        .await
        .unwrap();
    let (on_main, person, race) = (create(9, Some("main")), caller(), key("race"));
    let sent = || commit(&store, &both, card(9), &on_main, &person, &race, None);

    let (raced, finished) = tokio::join!(sent(), async {
        empty.waiter().await.unwrap();
        store.finish(holding).await
    });
    let again = sent().await;
    let kept_on = store.read_card(card(9)).await.unwrap();
    let unit = store.begin().await.unwrap();
    let (_, next) = store.lock_board(unit, &board("main")).await.unwrap();
    empty.remove().await.unwrap();

    finished.unwrap();
    assert_eq!(code(&raced), Some(Code::Duplicate));
    assert_eq!(again, raced);
    let on = match kept_on {
        Some(firstorder_board_application::Read::Card(card)) => Some(card.board),
        Some(firstorder_board_application::Read::Newer { kind: _, v: _ }) | None => None,
    };
    assert_eq!(on, Some(board("side")));
    assert_eq!(next, NonZeroU32::MIN);
}

/// Returns a line that creates the card 9 on `side`, numbered `number`, by the person through the page.
fn created_on_side(number: NonZeroU32) -> Line {
    let mut made = CardCreated::samples().into_iter().next().unwrap();
    made.id = card(9);
    made.board = board("side");
    made.number = number;
    made.from = None;
    Line {
        card: card(9),
        event: Event::CardCreated(made),
        actor: person(),
        via: Via::Page,
        policy: judging(&["main"]).policy,
        cause: None,
    }
}
