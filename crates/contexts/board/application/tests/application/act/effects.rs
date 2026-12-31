// SPDX-License-Identifier: Apache-2.0
//! The line of an effect that keeps failing, given to an act in a unit that its caller opened: written as given by the platform's actor, through the store run as the platform's database role, and by no store run as the callers'.

use firstorder_board_application::{Act, Card, Failure, Store, act, begin, finish, lock};
use wire::board::{ActorId, Via};
use wire::flow::EffectFailed;
use wire::log::Event;
use wire::{Open, Sample};

use super::folded;
use super::turns::platforms;
use crate::given::{card, create, head, judging, kept, sent};

/// The line of an effect that keeps failing is written as flow gives it, whether or not the policy states the card's board, by the platform's actor through the engine, and changes nothing of the card but its revision; and the platform's database role alone writes it.
///
/// Scenario: a person creates the card 1; a unit of the store run as the callers' database role locks the card, and acts the line that the reading of its pulls fails since a time given, judged by a policy that states another board alone; then a unit of the store run as the platform's does the same, and finishes.
///
/// Expected behavior:
/// - the act as the callers' fails `Corrupt`, with the code of a right not held, `42501`, and the log's head stays where it was;
/// - the act as the platform's writes one line, `effect.failed`, saying what it was given, with no cause;
/// - the store reads the card that the act handed back: the card as it was, one revision on.
#[tokio::test]
async fn an_effects_line_is_written_as_given_by_the_platforms_database_role_alone() {
    let empty = kept(&["main"]).await;
    let callers = empty.store();
    sent(&callers, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let before = head(&callers).await;
    let judging = judging(&["other"]);
    let platform = ActorId::numbered(0xf001);
    let failed = EffectFailed::samples().remove(0);
    let line = |card| Act::EffectFailed {
        card,
        failed: &failed,
        actor: platform,
    };

    let unit = begin(&callers).await.unwrap();
    let (unit, read) = lock(&callers, unit, card(1)).await.unwrap();
    let locked = folded(read);
    let refused = act(&callers, unit, &judging, line(&locked)).await.err();
    let after = head(&callers).await;
    let engines = platforms(&empty);
    let unit = begin(&engines).await.unwrap();
    let (unit, _) = lock(&engines, unit, card(1)).await.unwrap();
    let (unit, written) = act(&engines, unit, &judging, line(&locked)).await.unwrap();
    finish(&engines, unit).await.unwrap();
    let kept_card = folded(callers.read_card(card(1)).await.unwrap());
    empty.remove().await.unwrap();

    let not_held = Failure::Corrupt("Postgres failed with `42501`.".to_owned());
    assert_eq!(refused, Some(not_held));
    assert_eq!(after, before);
    let written = written.unwrap();
    let wrote: Vec<_> = written
        .entries
        .iter()
        .map(|entry| (&entry.event, entry.actor, &entry.via, entry.cause))
        .collect();
    let told = Event::EffectFailed(failed.clone());
    assert_eq!(wrote, [(&told, platform, &Open::Known(Via::Engine), None)]);
    let left = written.card.unwrap();
    assert_eq!(kept_card, left);
    assert_eq!(left.revision.get(), locked.revision.get() + 1);
    assert_eq!(
        Card {
            revision: locked.revision,
            ..left
        },
        locked
    );
}
