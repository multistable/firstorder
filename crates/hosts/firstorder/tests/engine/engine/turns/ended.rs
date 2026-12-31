// SPDX-License-Identifier: Apache-2.0
//! What becomes of a turn, of its card and of its pool's slot once what ran its attempt says that the attempt has ended, in a program whose engine and whose pool a test drives by hand: of a turn that a stop of itself loses, of a claim that lapsed before the word came, and of a turn that was over already.

use flow_application::{Advanced, Attempt, Turned};
use wire::Open;
use wire::flow::{AttemptLost, Ending, Loss, TurnNumber};
use wire::log::Event;

use super::whole::{LIMIT, Program, handed};
use crate::engine::arrivals::ended::{cents, over};
use crate::engine::arrivals::reference;
use crate::engine::offers::LAPSES_AFTER;

/// Returns the line of the loss of the attempt `a`, taken as `how` says, which had spent $0.50, as [`Both::ends`](crate::engine::Both::ends) tells.
fn lost(a: u32, how: Loss) -> Event {
    Event::AttemptLost(AttemptLost {
        turn: TurnNumber::FIRST,
        attempt: reference(1, a).attempt,
        how: Open::Known(how),
        spend: Some(cents(50)),
    })
}

/// An attempt that stopped with nothing asking it to, or that says of itself that it was lost, is lost, crashed, and its turn goes on with the next; the fourth ends the turn, lost, and its card is handed on.
///
/// Scenario: a card's turn is begun. Four times, the pool claims, the engine takes that, what ran the attempt says that it ended, stopped, lost, stopped and lost in turn, and the engine takes that and advances the card.
///
/// Expected behavior:
/// - the first three write `attempt.lost`, crashed, each with $0.50, and the next attempt is offered after each;
/// - the fourth writes `turn.ended`, lost, at $2.00, and the card is handed on.
#[tokio::test]
async fn an_attempt_that_stopped_unasked_is_lost_and_its_turn_goes_on_with_the_next() {
    let mut program = Program::begun().await;
    let card = program.waiting().await;
    program.advances(card).await;

    let (mut wrote, mut advanced) = (Vec::new(), Vec::new());
    let ways = [Ending::Stopped, Ending::Lost, Ending::Stopped, Ending::Lost];
    for (a, how) in (1..).zip(ways) {
        program.claims(&[]).await;
        program.takes_all().await;
        program.both.ends(1, a, how).await;
        wrote.extend(program.takes(card).await);
        advanced.push(program.advances(card).await);
    }
    program.both.remove().await;

    assert_eq!(
        wrote,
        [
            lost(1, Loss::Crashed),
            lost(2, Loss::Crashed),
            lost(3, Loss::Crashed),
            over(4, Ending::Lost, 200, None),
        ]
    );
    let offered = |a| Turned::Offered(reference(1, a));
    let handed_on = Turned::HandedOn(TurnNumber::FIRST);
    assert_eq!(
        advanced,
        [offered(2), offered(3), offered(4), handed_on].map(Advanced::Turned)
    );
}

/// An attempt whose claim lapsed ends its turn as what ran it says, where that tells how before the attempt is known to be gone; where it stopped, as the lapse asked it to, it is lost, lapsed, and its turn goes on with the next.
///
/// Scenario: the turns of two cards are begun and claimed, and the claims taken. [`LAPSES_AFTER`] seconds after the claims the engine advances each card. What ran the first card's attempt says that its work is done, and what ran the second's that it stopped; the engine takes each, and advances the second card.
///
/// Expected behavior:
/// - each claim lapsed;
/// - the first card's turn ends, completed, at $0.50, and names the line of its start;
/// - the second card's attempt is lost, lapsed, with $0.50, and its turn's attempt 2 is offered.
#[tokio::test]
async fn an_attempt_whose_claim_lapsed_ends_its_turn_as_it_says_and_is_lost_lapsed_where_it_stopped()
 {
    let mut program = Program::begun().await;
    let (first, second) = (program.waiting().await, program.waiting().await);
    program.advances(first).await;
    let start = program.both.last_line(1).await;
    program.advances(second).await;
    program.claims(&[]).await;
    program.takes_all().await;

    program.seconds += LAPSES_AFTER;
    let lapsed = [
        program.advances(first).await,
        program.advances(second).await,
    ];
    program.both.ends(1, 1, Ending::Completed).await;
    let completed = program.takes(first).await;
    program.both.ends(2, 1, Ending::Stopped).await;
    let stopped = program.takes(second).await;
    let next = program.advances(second).await;
    program.both.remove().await;

    let each = [1, 2].map(|n| Advanced::Turned(Turned::Lapsed(reference(n, 1))));
    assert_eq!(lapsed, each);
    assert_eq!(completed, [over(1, Ending::Completed, 50, start)]);
    assert_eq!(stopped, [lost(1, Loss::Lapsed)]);
    assert_eq!(next, Advanced::Turned(Turned::Offered(reference(2, 2))));
}

/// The word that an attempt has ended, told once its turn ended at its limit, writes nothing: its row is dropped, and its card is due then, since its next turn waited for the attempt to go.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. At its limit the engine advances the card. What ran the attempt then says that its work is done, and the engine takes that.
///
/// Expected behavior:
/// - the advance ends the turn over its deadline, its attempt is kept, leaving, and no card is due;
/// - what is told after writes no line, no attempt is kept, and the card is due.
#[tokio::test]
async fn an_end_told_past_the_turns_limit_writes_nothing_and_makes_its_card_due() {
    let mut program = Program::begun().await;
    let card = program.waiting().await;
    program.advances(card).await;
    program.claims(&[]).await;
    program.takes_all().await;

    program.seconds += LIMIT;
    let ended = program.advances(card).await;
    let kept = program.kept(card).await;
    let before = program.both.due(program.seconds).await;
    program.both.ends(1, 1, Ending::Completed).await;
    let wrote = program.takes(card).await;
    let gone = program.kept(card).await;
    let due = program.both.due(program.seconds).await;
    program.both.remove().await;

    let limit = Turned::Ended(reference(1, 1), Ending::OverDeadline);
    assert_eq!(ended, Advanced::Turned(limit));
    let stands: Vec<_> = kept.iter().map(|kept| kept.is).collect();
    assert_eq!((stands, before), (vec![Attempt::Leaving], vec![]));
    assert_eq!((wrote, gone), (vec![], vec![]));
    assert_eq!(due, [card]);
}

/// Once what ran an attempt says that it has ended, its slot is free at its pool's next claim, which is told to remove it where it still names it, and its card's next step is decided.
///
/// Scenario: the turns of two cards are begun and claimed, which fills the pool's two slots of a build, and the claims taken; the turn of a third is begun. The pool claims, naming the two attempts. What ran the first says that it failed, and the engine takes that. The pool claims again, naming the two, and the engine advances the first card.
///
/// Expected behavior:
/// - the first of those claims is handed nothing, and is told to remove nothing;
/// - the second is handed the third card's attempt, and is told to remove the first card's;
/// - the first card is handed on.
#[tokio::test]
async fn a_turn_that_ended_leaves_its_slot_free_and_its_cards_next_step_is_decided() {
    let mut program = Program::begun().await;
    let (first, second) = (program.waiting().await, program.waiting().await);
    program.advances(first).await;
    program.advances(second).await;
    program.claims(&[]).await;
    program.takes_all().await;
    let third = program.waiting().await;
    program.advances(third).await;
    let names = [reference(1, 1), reference(2, 1)];

    let full = program.claims(&names).await;
    program.both.ends(1, 1, Ending::Failed).await;
    program.takes_all().await;
    let free = program.claims(&names).await;
    let next = program.advances(first).await;
    program.both.remove().await;

    assert_eq!((handed(&full), full.stopped), (vec![], vec![]));
    assert_eq!(handed(&free), [reference(3, 1)]);
    assert_eq!(free.stopped, [reference(1, 1)]);
    let handed_on = Turned::HandedOn(TurnNumber::FIRST);
    assert_eq!(next, Advanced::Turned(handed_on));
}
