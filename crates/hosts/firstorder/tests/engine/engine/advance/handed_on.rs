// SPDX-License-Identifier: Apache-2.0
//! What a person reads on a card that the engine hands on: a sentence for each end of a turn that owes it, which says which it was.

use wire::Open;
use wire::flow::{CardHandedOn, Ending};
use wire::log::Event;

use super::super::Both;
use super::investigation;

/// Each end of a turn that owes its card's hand-on is told in a sentence of its own, so that the person who takes the card up reads what became of its turn.
///
/// Scenario: an engine claims a lease at 0 s; six cards that the program holds are created in intake at 5 s; the program's investigation of each starts and ends at 7 s: lost, over its deadline, failed, out of steps, out of money, and in a way `newer`, which the program does not know. The engine advances each at 10 s.
///
/// Expected behavior:
/// - each card gains one line, `card.handed_on`, whose reason says how its turn ended, and of the last that the program does not know how.
#[tokio::test]
async fn each_end_that_owes_a_hand_on_is_told_in_a_sentence_of_its_own() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let ends = [
        (
            Ending::Lost.into(),
            "The card's agents were lost too many times.",
        ),
        (Ending::OverDeadline.into(), "The agent ran out of time."),
        (
            Ending::Failed.into(),
            "The agent could not go on with the work.",
        ),
        (
            Ending::OutOfSteps.into(),
            "The agent did all that it may do in one go.",
        ),
        (
            Ending::OutOfMoney.into(),
            "The agent spent all that it may spend in one go.",
        ),
        (
            Open::Unknown("newer".into()),
            "The agent ended in a way that this program does not know.",
        ),
    ];
    let cards = both.created(5, 6).await;

    let mut wrote = Vec::new();
    for (card, (how, _)) in cards.iter().zip(&ends) {
        both.written(7, &investigation(*card, how.clone())).await;
        let before = both.entries(*card).await.len();
        both.advanced(10, lease, *card).await;
        let entries = both.entries(*card).await.into_iter().skip(before);
        wrote.push(entries.map(|entry| entry.event).collect::<Vec<_>>());
    }
    both.remove().await;

    let told = ends.map(|(_, reason)| {
        vec![Event::CardHandedOn(CardHandedOn {
            reason: reason.to_owned(),
        })]
    });
    assert_eq!(wrote, told);
}
