// SPDX-License-Identifier: Apache-2.0
//! The ends of a turn that the engine itself decides: a stop, of an offer that no pool claimed and of a claimed attempt, and the turn's limit; and that no turn begins on a card while an attempt of an earlier one is not known to be gone.

use flow_application::{Advanced, Attempt, Begin, Step, Turned, Unable};
use wire::Sample;
use wire::access::Kind;
use wire::board::CommentAdded;
use wire::flow::{AttemptRef, Ending, Occasion, ReturnedLoss, SessionNumber, TurnNumber};
use wire::log::Event;

use super::whole::{LIMIT, Program, handed, kinds};
use crate::engine::arrivals::kinds::end;
use crate::engine::arrivals::reference;
use crate::engine::at;

/// Returns what names the attempt 1 of the turn 2 of the card 1.
fn second_turn() -> AttemptRef {
    AttemptRef {
        turn: TurnNumber::FIRST.next(),
        ..reference(1, 1)
    }
}

/// A stop of an offer that no pool claimed withdraws it and ends its turn, stopped, at once; and the turn is owed again once nothing stops it.
///
/// Scenario: the engine begins the turn of a card that waits to start. A person adds a tag whose hold is of turns, and the engine advances the card; the pool claims; the engine advances the card again; the person takes the tag off, the engine advances the card, and the pool claims.
///
/// Expected behavior:
/// - the first advance ends the turn 1 at its attempt 1, stopped, by one line, `turn.ended`; no attempt is kept, and the claim is handed nothing;
/// - under the hold the card waits, for no time;
/// - without it the turn 2 begins with its attempt 1, which the claim is handed.
#[tokio::test]
async fn a_stop_of_an_offer_that_nobody_claimed_withdraws_it_and_ends_its_turn() {
    let mut program = Program::begun().await;
    let card = program.waiting().await;
    program.advances(card).await;
    program.tagged(card, "paused").await;
    let before = program.both.entries(card).await.len();

    let stopped = program.advances(card).await;
    let entries = program.both.entries(card).await.into_iter().skip(before);
    let wrote: Vec<Event> = entries.map(|entry| entry.event).collect();
    let kept = program.kept(card).await;
    let nothing = handed(&program.claims(&[]).await);
    let held = program.advances(card).await;
    program.untagged(card, "paused").await;
    let again = program.advances(card).await;
    let claimed = handed(&program.claims(&[]).await);
    program.both.remove().await;

    let ended = Turned::Ended(reference(1, 1), Ending::Stopped);
    assert_eq!(stopped, Advanced::Turned(ended));
    assert_eq!(wrote, [end(1, Ending::Stopped)]);
    assert_eq!((kept, nothing), (vec![], vec![]));
    assert_eq!(held, Advanced::Waits { until: None });
    assert_eq!(again, Advanced::Turned(Turned::Began(second_turn())));
    assert_eq!(claimed, [second_turn()]);
}

/// A stop of a claimed attempt asks it to go, which its pool is told at its next call, and its turn ends, stopped, only once the attempt is gone; no attempt is offered on the card before.
///
/// Scenario: the turn of a card is begun and claimed, and the claim taken. A person adds a tag whose hold is of turns, the engine advances the card, and the person takes the tag off. The pool claims, naming the attempt, and the engine advances the card; the pool claims, naming none; the engine takes what arrived and advances the card; and the pool claims.
///
/// Expected behavior:
/// - the first advance leaves the turn stopping, by a line whose cause is the line that added the tag, and its attempt kept, leaving;
/// - the pool's next claim is told to remove the attempt, and is handed nothing; and the card waits until the turn's limit, though nothing holds its turns;
/// - once a claim names the attempt no more, what arrived writes `turn.ended`, stopped, and no attempt is kept;
/// - the turn 2 then begins, and its attempt 1 is handed.
#[tokio::test]
async fn a_stop_of_a_claimed_attempt_ends_its_turn_once_the_attempt_is_gone() {
    let mut program = Program::begun().await;
    let card = program.waiting().await;
    program.advances(card).await;
    program.claims(&[]).await;
    program.takes(card).await;
    let limit = program.seconds - 1 + LIMIT;
    let one = reference(1, 1);

    program.tagged(card, "paused").await;
    let stopping = program.advances(card).await;
    let lines = program.both.entries(card).await;
    let leaving = program.kept(card).await;
    program.untagged(card, "paused").await;
    let told = program.claims(&[one]).await;
    let waits = program.advances(card).await;
    let nothing = handed(&program.claims(&[]).await);
    let gone = program.takes(card).await;
    let kept = program.kept(card).await;
    let again = program.advances(card).await;
    let claimed = handed(&program.claims(&[]).await);
    program.both.remove().await;

    assert_eq!(stopping, Advanced::Turned(Turned::Stopping(one)));
    let [.., tag, stop] = lines.as_slice() else {
        panic!("a tag's line and a stop's: {lines:?}")
    };
    let wrote = [tag.event.clone(), stop.event.clone()];
    assert_eq!(kinds(&wrote), ["tag.added", "turn.stopping"]);
    assert_eq!((tag.cause, stop.cause), (None, Some(tag.seq)));
    let stands: Vec<_> = leaving.iter().map(|kept| (kept.attempt, kept.is)).collect();
    assert_eq!(stands, [(one, Attempt::Leaving)]);
    assert_eq!((handed(&told), told.stopped), (vec![], vec![one]));
    let until = Some(at(limit));
    assert_eq!(waits, Advanced::Waits { until });
    assert_eq!(nothing, []);
    assert_eq!((gone, kept), (vec![end(1, Ending::Stopped)], vec![]));
    assert_eq!(again, Advanced::Turned(Turned::Began(second_turn())));
    assert_eq!(claimed, [second_turn()]);
}

/// A paused card's turn is stopped, and none begins on the card while the tag stands, whatever is said on it and however long it stands; once it is resumed, the next turn begins.
///
/// Scenario: the turn of a card is begun and claimed, and the claim taken. A person pauses the card, and the engine advances it; the pool claims, naming none, and the engine takes what arrived and advances the card. A person comments, four hours pass, and the engine advances the card. The person resumes it, and the engine advances it.
///
/// Expected behavior:
/// - what arrived ends the turn 1, stopped;
/// - the card waits, for no time, once its turn ended, and after the comment too;
/// - resumed, it has the turn 2 begun, with its attempt 1.
#[tokio::test]
async fn a_paused_card_has_no_turn_until_it_is_resumed() {
    let mut program = Program::begun().await;
    let card = program.waiting().await;
    program.advances(card).await;
    program.claims(&[]).await;
    program.takes(card).await;

    program.tagged(card, "paused").await;
    program.advances(card).await;
    program.claims(&[]).await;
    let ended = program.takes(card).await;
    let paused = program.advances(card).await;
    let mut comment = CommentAdded::samples().swap_remove(0);
    comment.reply_to = None;
    program.writes(Event::CommentAdded(comment), card).await;
    program.waits_out_the_limit();
    let still = program.advances(card).await;
    program.untagged(card, "paused").await;
    let resumed = program.advances(card).await;
    program.both.remove().await;

    assert_eq!(ended, [end(1, Ending::Stopped)]);
    let waits = Advanced::Waits { until: None };
    assert_eq!([paused, still], [waits.clone(), waits]);
    assert_eq!(resumed, Advanced::Turned(Turned::Began(second_turn())));
}

/// A turn ends at its limit, counted from its first claim, whatever became of its attempts: a claimed one is asked to go, and one that is offered is withdrawn; an offer of a turn that no pool ever claimed has no limit. What is told of the attempt after writes nothing, and drops it, and its card is due then.
///
/// Scenario: the turns of two cards are begun and claimed, and the claims taken; the second card's attempt is returned, preempted, and its next is offered. The turn of a third card is begun. Four hours later the engine advances the three. The pool claims, naming the first card's attempt, and then naming the third's alone; and the engine takes what arrived.
///
/// Expected behavior:
/// - the first card's turn ends at its attempt 1 and the second's at its attempt 2, each over its deadline; the third card waits, for no time;
/// - the first card's attempt is kept, leaving, the second has none, and the third's is offered still;
/// - the pool is told to remove the first card's attempt, and is handed the third's;
/// - once the attempt is known to be gone, nothing is written on the first card, none of its attempts is kept, and it alone is due, where no card was.
#[tokio::test]
async fn a_turn_ends_at_its_limit_whatever_became_of_its_attempts() {
    let mut program = Program::begun().await;
    let (first, second) = (program.waiting().await, program.waiting().await);
    program.advances(first).await;
    program.advances(second).await;
    program.claims(&[]).await;
    program.takes(first).await;
    program
        .returns(reference(2, 1), ReturnedLoss::Preempted)
        .await;
    program.takes(second).await;
    program.advances(second).await;
    let third = program.waiting().await;
    program.advances(third).await;

    program.seconds += LIMIT;
    let (mut ended, mut kept) = (Vec::new(), Vec::new());
    for card in [first, second, third] {
        ended.push(program.advances(card).await);
        let stands = program.kept(card).await;
        kept.push(stands.iter().map(|kept| kept.is).collect::<Vec<_>>());
    }
    let told = program.claims(&[reference(1, 1)]).await;
    let before = program.both.due(program.seconds).await;
    program.claims(&[reference(3, 1)]).await;
    let wrote = kinds(&program.takes(first).await);
    let gone = program.kept(first).await;
    let due = program.both.due(program.seconds).await;
    program.both.remove().await;

    let over = |attempt| Advanced::Turned(Turned::Ended(attempt, Ending::OverDeadline));
    let waits = Advanced::Waits { until: None };
    assert_eq!(ended, [over(reference(1, 1)), over(reference(2, 2)), waits]);
    assert_eq!(
        kept,
        [vec![Attempt::Leaving], vec![], vec![Attempt::Offered]]
    );
    assert_eq!(handed(&told), [reference(3, 1)]);
    assert_eq!(told.stopped, [reference(1, 1)]);
    assert_eq!((before, wrote, gone), (vec![], vec![], vec![]));
    assert_eq!(due, [first]);
}

/// No turn begins on a card while an attempt of its earlier turn is not known to be gone, though that turn ended at its limit; once the attempt is gone, the turn begins.
///
/// Scenario: a card's investigation is begun and claimed, and the claim taken; at its limit the engine ends the turn, and hands the card on, in intake still. A person comments, and the engine advances the card once that news has gathered. The pool claims, naming none, and the engine takes what arrived and advances the card.
///
/// Expected behavior:
/// - the third advance leaves the beginning of the turn 2, for the news, since an attempt stands;
/// - the last begins that turn with its attempt 1.
#[tokio::test]
async fn no_turn_begins_while_an_attempt_of_an_earlier_one_stands() {
    let mut program = Program::begun().await;
    let card = program.created().await;
    program.advances(card).await;
    program.claims(&[]).await;
    program.takes(card).await;
    program.seconds += LIMIT;
    let ends = [program.advances(card).await, program.advances(card).await];
    let mut comment = CommentAdded::samples().swap_remove(0);
    comment.reply_to = None;
    program.writes(Event::CommentAdded(comment), card).await;
    program.seconds += LIMIT;

    let held = program.advances(card).await;
    program.claims(&[]).await;
    program.takes(card).await;
    let begins = program.advances(card).await;
    program.both.remove().await;

    let ended = Turned::Ended(reference(1, 1), Ending::OverDeadline);
    let handed_on = Turned::HandedOn(TurnNumber::FIRST);
    assert_eq!(ends, [ended, handed_on].map(Advanced::Turned));
    let begin = Step::Begin(Begin {
        turn: TurnNumber::FIRST.next(),
        session: SessionNumber::FIRST,
        kind: Kind::Investigate,
        occasion: Occasion::News,
    });
    let why = Unable::AttemptStands;
    assert_eq!(held, Advanced::Left { step: begin, why });
    assert_eq!(begins, Advanced::Turned(Turned::Began(second_turn())));
}
