// SPDX-License-Identifier: Apache-2.0
//! The lapse of a claim, which the engine finds as it looks at the claim's card: a claim that its pool is heard to hold does not lapse, and one that it is not heard to hold for fifteen minutes does, and asks its attempt to go.

use flow_application::{Advanced, Attempt, Turned};
use wire::flow::Loss;
use wire::log::Event;

use super::whole::{LIMIT, Program, handed, kinds};
use crate::engine::arrivals::kinds::loss;
use crate::engine::arrivals::reference;
use crate::engine::at;
use crate::engine::offers::LAPSES_AFTER;

/// Returns the wait of a card until `seconds`.
fn until(seconds: u32) -> Advanced {
    Advanced::Waits {
        until: Some(at(seconds)),
    }
}

/// A claim that is heard of does not lapse: the engine looks at its card when it would, and waits on, until [`LAPSES_AFTER`] seconds after it was last heard of.
///
/// Scenario: a card's turn is begun and claimed, the claim taken, and the card advanced. The pool claims 600 s later, naming the attempt. The engine advances the card at the second at which the claim would have lapsed, unheard; a second before the claim lapses now; and at the second at which it does.
///
/// Expected behavior:
/// - the card waits until [`LAPSES_AFTER`] seconds after the claim, and, once the pool named the attempt, twice until as long after that;
/// - the last look answers that the claim lapsed.
#[tokio::test]
async fn a_claim_that_is_heard_of_waits_on_until_it_is_heard_of_no_more() {
    let mut program = Program::begun().await;
    let card = program.waiting().await;
    let one = reference(1, 1);
    program.advances(card).await;
    program.claims(&[]).await;
    let claimed = program.seconds;
    program.takes_all().await;
    let mut waits = vec![program.advances(card).await];

    program.seconds = claimed + 600;
    program.claims(&[one]).await;
    let heard = program.seconds;
    for seconds in [claimed + LAPSES_AFTER, heard + LAPSES_AFTER - 1] {
        program.seconds = seconds - 1;
        waits.push(program.advances(card).await);
    }
    let lapsed = program.advances(card).await;
    program.both.remove().await;

    let second = until(heard + LAPSES_AFTER);
    assert_eq!(
        waits,
        [until(claimed + LAPSES_AFTER), second.clone(), second]
    );
    assert_eq!(lapsed, Advanced::Turned(Turned::Lapsed(one)));
}

/// A claim that is not heard of for fifteen minutes lapses at the first look from then on, which writes no line; its pool is told to remove the attempt, and once it is gone, it is lost, and the turn's next is offered.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. The engine advances the card [`LAPSES_AFTER`] seconds after the claim, and once more. The pool then claims, naming the attempt, and once more, naming none; the engine takes what arrived, and advances the card.
///
/// Expected behavior:
/// - the first look answers that the claim lapsed: the attempt is kept, leaving and stopped at no time, no line is written, and the card is not due; the look after it waits until the turn's limit;
/// - the pool's next claim is told to remove the attempt since its claim lapsed, and is handed nothing;
/// - once a claim names it no more, one loss is written, lapsed; and the attempt 2 is offered.
#[tokio::test]
async fn a_claim_that_is_not_heard_of_lapses_and_its_attempt_is_asked_to_go() {
    let mut program = Program::begun().await;
    let card = program.waiting().await;
    let one = reference(1, 1);
    program.advances(card).await;
    program.claims(&[]).await;
    let claimed = program.seconds;
    program.takes_all().await;

    program.seconds = claimed + LAPSES_AFTER - 1;
    let before = program.both.entries(card).await.len();
    let lapsed = program.advances(card).await;
    let kept = program.kept(card).await;
    let wrote = program.both.entries(card).await.len() - before;
    let due = program.both.due(program.seconds).await;
    let after = program.advances(card).await;
    let told = program.claims(&[one]).await;
    program.claims(&[]).await;
    let gone = program.takes(card).await;
    let next = program.advances(card).await;
    program.both.remove().await;

    assert_eq!(lapsed, Advanced::Turned(Turned::Lapsed(one)));
    let kept: Vec<_> = kept.iter().map(|kept| (kept.is, kept.stopped)).collect();
    assert_eq!(kept, [(Attempt::Leaving, None)]);
    assert_eq!((wrote, due), (0, vec![]));
    assert_eq!(after, until(claimed + 1 + LIMIT));
    assert_eq!((handed(&told), told.lapsed), (vec![], vec![one]));
    assert_eq!(gone, [loss(1, Loss::Lapsed)]);
    assert_eq!(next, Advanced::Turned(Turned::Offered(reference(1, 2))));
}

/// A lapse is no loss that is counted against its turn, since it tells of the pool and not of the work: the turn goes on past the four that would end it, each claim that lapses followed by the turn's next attempt.
///
/// Scenario: a card's turn is begun. Four times, the pool claims, naming nothing, and the engine takes what arrived; fifteen minutes later the engine advances the card, the pool claims, naming nothing, and the engine takes what arrived and advances the card.
///
/// Expected behavior:
/// - each time the claim lapses at the first look, and the turn's next attempt is offered, up to the attempt 5;
/// - each time the card gains the line of the claim, the first followed by the card's move into work, and then one loss, lapsed, and no other line.
#[tokio::test]
async fn a_lapse_counts_no_loss_and_the_turns_next_attempt_follows_it() {
    let mut program = Program::begun().await;
    let card = program.waiting().await;
    program.advances(card).await;

    let before = program.both.entries(card).await.len();
    let mut advanced = Vec::new();
    for _ in 0..4 {
        program.claims(&[]).await;
        program.takes_all().await;
        program.seconds += LAPSES_AFTER;
        let lapsed = program.advances(card).await;
        program.claims(&[]).await;
        program.takes_all().await;
        advanced.push((lapsed, program.advances(card).await));
    }
    let entries = program.both.entries(card).await.into_iter().skip(before);
    let wrote: Vec<Event> = entries.map(|entry| entry.event).collect();
    program.both.remove().await;

    let turned = |a| {
        let lapsed = Turned::Lapsed(reference(1, a));
        let offered = Turned::Offered(reference(1, a + 1));
        (Advanced::Turned(lapsed), Advanced::Turned(offered))
    };
    assert_eq!(advanced, [1, 2, 3, 4].map(turned));
    let (claim, lost) = ("attempt.claimed", "attempt.lost");
    let each = [
        [claim, "card.moved", lost].as_slice(),
        &[claim, lost].repeat(3),
    ]
    .concat();
    assert_eq!(kinds(&wrote), each);
    let losses = wrote.into_iter().filter(|event| event.kind() == lost);
    let expected = [1, 2, 3, 4].map(|a| loss(a, Loss::Lapsed));
    assert_eq!(losses.collect::<Vec<_>>(), expected);
}
