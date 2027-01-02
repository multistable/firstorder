// SPDX-License-Identifier: Apache-2.0
//! Since when a card waits, where the board or the policy says what a line (of the log) ended: which tags hold turns, and which asks a yes settles.

use wire::Sample;
use wire::board::{Addressee, AskKind, AskPut, Role};
use wire::flow::StateCode;
use wire::log::Event;

use super::people::{built, moved};
use super::{known, looked_at};
use crate::engine::advance::accepted;
use crate::engine::claims::begun;
use crate::engine::{at, line};
use StateCode::{Asked, NothingNew};

/// What is told of a card that a tag of the policy's held is so since that tag was taken off, by the policy's own word on which tags hold turns; the taking off of one that holds none changes nothing of it.
///
/// Scenario: a card is built, and Grace asks why it waits; `night`, whose hold stops turns, is put on it and taken off, and she asks again; then `frozen`, which holds no turns, is, and she asks once more.
///
/// Expected behavior:
/// - each time nothing new has come: first since the build ended, and then, both times, since `night` was taken off.
#[tokio::test]
async fn a_card_is_told_as_it_stands_since_a_tag_that_held_it_was_taken_off() {
    let (both, lease) = begun(2).await;
    let mut program = both.read_by_grace(lease, 1).await;
    let card = program.card_of(|card| built(card, None)).await;
    let built = program.seconds;

    let mut seen = vec![program.why(card).await];
    program.tagged(card, "night").await;
    program.untagged(card, "night").await;
    let let_go = program.seconds;
    seen.push(program.why(card).await);
    program.tagged(card, "frozen").await;
    program.untagged(card, "frozen").await;
    seen.push(program.why(card).await);
    program.both.remove().await;

    let told = seen.into_iter().map(|why| (known(why.code), why.since.at));
    assert_eq!(
        told.collect::<Vec<_>>(),
        [built, let_go, let_go].map(|seconds| (NothingNew, at(seconds)))
    );
}

/// A yes settles the ask that asked for it, by the board's own word on what the ask was for, and what is told after that ask is so since the yes: no line of the ask's own says that it stands no more.
///
/// Scenario: an agent looks at a card, puts it to a person, and asks its engineer to accept it. Grace asks why it waits; an engineer accepts it where it stands, and she asks again.
///
/// Expected behavior:
/// - the card waits for an answer since it was asked for its yes;
/// - then nothing new has come, since the yes.
#[tokio::test]
async fn a_yes_ends_the_ask_for_it_and_is_counted_for_what_is_told_then() {
    let (both, lease) = begun(2).await;
    let mut program = both.read_by_grace(lease, 1).await;
    let asks = AskPut {
        kind: AskKind::Acceptance.into(),
        to: Addressee::Engineer.into(),
        ..AskPut::samples().swap_remove(1)
    };
    let card = program
        .card_of(|card| {
            let puts = moved(card, Role::Intake, Role::NeedsPerson);
            looked_at(card, [puts, line(card, Event::AskPut(asks))])
        })
        .await;
    let asked = program.seconds;

    let mut seen = vec![program.why(card).await];
    program.writes(accepted(card).event, card).await;
    let said_yes = program.seconds;
    seen.push(program.why(card).await);
    program.both.remove().await;

    let told = seen.into_iter().map(|why| (known(why.code), why.since.at));
    assert_eq!(
        told.collect::<Vec<_>>(),
        [(Asked, at(asked)), (NothingNew, at(said_yes))]
    );
}
