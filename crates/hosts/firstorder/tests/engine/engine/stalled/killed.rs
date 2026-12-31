// SPDX-License-Identifier: Apache-2.0
//! The clauses of an engine that is killed between two calls of its stores: what it kept stands, what it had not kept is lost whole, and the next engine goes on from there. A unit that the dead engine held is rolled back by the database. The next engine waits for the lease's row until then, but passes over a card whose lock is held, so a kill waits for that rollback before the next engine comes to the card.

use super::{Both, FINISHED, FOLLOWED, Kept, MANY, MOVED, Part, Stop, UNFOLLOWED, accepted};
use wire::Open;
use wire::board::Role;

/// Checks that a card survives an engine killed after any call of `part` of the beat that moves it, and that the next engine goes on from what the dead one had kept, and from nothing else.
///
/// For each such call, an accepted card of its own is made; an engine claims a lease, beats, and is killed once the store has acted in that call; another engine beats 45 s after, once the lease ran out.
async fn check_survives(part: Part) {
    let mut both = Both::create().await;
    let moving = both.moving().await;

    for number in moving.part(part) {
        let start = 200 * u32::try_from(number).unwrap();
        let card = both.yes(start).await;

        let last = both.killed(start + 10, card, Stop::After(number)).await;
        both.works(None, &[start + 55]).await;
        let kept = both.kept(card).await;
        both.settled().await;

        assert_eq!(last, Some(moving.name(number)), "call {number}");
        assert_eq!(
            kept,
            moving.kept_after_the_next(number),
            "call {number}, {last:?}"
        );
    }
    both.remove().await;
}

/// A card survives an engine killed after any call up to the end of its look for what no engine signed, and the next engine finishes it.
///
/// Scenario: for each call that an engine makes of its stores from the claim of its lease until it has looked in the organisation, an accepted card of its own is made; an engine claims a lease, beats, and is killed once the store has acted in that call; another engine beats 45 s after, once the lease ran out.
///
/// Expected behavior:
/// - after each kill, the card has moved into waiting to start, once: it holds its two lines and one move, and is due at no time;
/// - its two lines are followed, and the move's line waits for the next beat.
#[tokio::test]
async fn a_card_survives_an_engine_killed_at_any_call_of_its_look_and_the_next_finishes_it() {
    Box::pin(check_survives(Part::Look)).await;
}

/// A card survives an engine killed after any call of its follow, and the next engine finishes it.
///
/// Scenario: for each call that an engine makes of its stores after its look until it has kept that it followed an accepted card's two lines, such a card of its own is made; an engine claims a lease, beats, and is killed once the store has acted in that call; another engine beats 45 s after, once the lease ran out.
///
/// Expected behavior:
/// - after each kill, the card has moved into waiting to start, once: it holds its two lines and one move, and is due at no time;
/// - its two lines are followed, and the move's line waits for the next beat.
#[tokio::test]
async fn a_card_survives_an_engine_killed_at_any_call_of_its_follow_and_the_next_finishes_it() {
    Box::pin(check_survives(Part::Follow)).await;
}

/// A card survives an engine killed after any call between its follow and its advance, and the next engine finishes it.
///
/// Scenario: for each call that an engine makes of its stores as it reads which cards are due and the policy in force, an accepted card of its own is made; an engine claims a lease, beats, and is killed once the store has acted in that call; another engine beats 45 s after, once the lease ran out.
///
/// Expected behavior:
/// - after each kill, the card has moved into waiting to start, once: it holds its two lines and one move, and is due at no time;
/// - its two lines are followed, and the move's line waits for the next beat.
#[tokio::test]
async fn a_card_survives_an_engine_killed_at_any_call_before_its_advance_and_the_next_finishes_it()
{
    Box::pin(check_survives(Part::Due)).await;
}

/// A card survives an engine killed after any call of the advance that moves it, the one that keeps the move among them, or after it, and the next engine finishes it.
///
/// Scenario: for each call that an engine makes of its stores as it advances an accepted card, and then reads which effects are due, such a card of its own is made; an engine claims a lease, beats, and is killed once the store has acted in that call; another engine beats 45 s after, once the lease ran out.
///
/// Expected behavior:
/// - after each kill, the card has moved into waiting to start, once: it holds its two lines and one move, and is due at no time;
/// - its two lines are followed; the move's line is, where the dead engine had kept the move, and else waits for the next beat.
#[tokio::test]
async fn a_card_survives_an_engine_killed_at_any_call_of_its_advance_and_the_next_finishes_it() {
    Box::pin(check_survives(Part::Advance)).await;
}

/// A stand-by takes over once the lease of an engine that died has run out, and not a second before.
///
/// Scenario: a card is created at 5 s and accepted; an engine claims a lease at 10 s, follows the card's lines, and is killed before it reads which cards are due; another engine beats at 54 s, and at 55 s.
///
/// Expected behavior:
/// - the dead engine kept that the lines are followed and the card is due;
/// - at 54 s, 44 s after the claim, the other changes nothing;
/// - at 55 s, it moves the card.
#[tokio::test]
async fn a_stand_by_takes_over_once_the_killed_engines_lease_ran_out_and_not_before() {
    let mut both = Both::create().await;
    let card = both.yes(5).await;
    let followed = Stop::Before(&["mark_due", "finish", "begin"]);

    let last = both.killed(10, card, followed).await;
    let dead = both.kept(card).await;
    both.works(None, &[54]).await;
    let before = both.kept(card).await;
    both.works(None, &[55]).await;
    let after = both.kept(card).await;
    both.remove().await;

    assert_eq!(last, Some("begin"));
    assert_eq!(dead, FOLLOWED);
    assert_eq!(before, FOLLOWED);
    assert_eq!(after, MOVED);
}

/// A line written while no engine runs is acted on by the next one, since the engine learns of a line from the log and from nothing that it had to hear.
///
/// Scenario: a card is created at 5 s; an engine claims a lease at 10 s and is killed at once; a person accepts the card at 20 s, while no engine runs; another engine beats at 55 s and at 56 s.
///
/// Expected behavior:
/// - before the other engine beats, the card's two lines are kept and none is followed;
/// - after it, the card moved once, every line is followed, and the card is due at no time.
#[tokio::test]
async fn a_line_written_while_no_engine_runs_is_acted_on_by_the_next() {
    let mut both = Both::create().await;
    let [card] = both.created(5, 1).await[..] else {
        panic!("one card")
    };

    let last = both.killed(10, card, Stop::After(1)).await;
    both.written(20, &[accepted(card)]).await;
    let written = both.kept(card).await;
    both.works(None, &[55, 56]).await;
    let after = both.kept(card).await;
    both.remove().await;

    assert_eq!(last, Some("claim"));
    assert_eq!(written, UNFOLLOWED);
    assert_eq!(after, FINISHED);
}

/// A line is followed once, however often engines die: the place passes it in the unit that makes its card due, so no later engine makes the card due by it again.
///
/// Scenario: a card is created, one line, whose investigation the program leaves, since the organisation has no pool. One engine after another claims a lease, 100 s apart, and beats: the first is killed after its first call, the second after its second, and so on, until one ends its beat before the call at which it would die. Then an engine follows the log once more, and advances nothing.
///
/// Expected behavior:
/// - engines died after the follow was kept, and after the card's step was;
/// - after them all, the card holds its one line, which is followed, and the card is due at no time;
/// - the follow after them changes nothing: the card is not due again.
#[tokio::test]
async fn a_line_is_followed_once_however_often_engines_are_killed() {
    let mut both = Both::create().await;
    let [card] = both.created(5, 1).await[..] else {
        panic!("one card")
    };

    let mut deaths = Vec::new();
    while let Some(last) = both
        .killed(at_death(deaths.len()), card, Stop::After(deaths.len() + 1))
        .await
    {
        deaths.push(last);
    }
    let after = both.kept(card).await;
    let end = at_death(deaths.len() + 1);
    let lease = both.hold(end, None).await.unwrap().number;
    both.follow(end, lease, MANY).await;
    let again = both.kept(card).await;
    both.remove().await;

    let followed = Kept {
        role: Open::Known(Role::Intake),
        lines: 1,
        due: false,
        unfollowed: 0,
    };
    assert!(deaths.contains(&"mark_due"), "{deaths:?}");
    let mut pairs = deaths.windows(2);
    let step_kept = pairs.any(|two| two == ["await_pool", "finish"]);
    assert!(step_kept, "{deaths:?}");
    assert_eq!(after, followed);
    assert_eq!(again, followed);
}

/// What a step owes is kept in the unit that decides it, or not at all: a line followed and the due time of its card are one, and so are a card's move and the due time that the move leaves.
///
/// Scenario: a card is created and accepted. One engine after another claims a lease, 100 s apart, and beats: the first is killed after its first call, the second after its second, and so on, until the card has moved; what is kept is read after each death.
///
/// Expected behavior:
/// - over all the deaths, three states are kept, in this order, and no other: nothing followed, and the card not due; both lines followed, and the card due; the card moved by a third line, which none followed, and due at no time.
#[tokio::test]
async fn a_step_and_the_due_time_that_it_owes_are_kept_together_or_not_at_all() {
    let mut both = Both::create().await;
    let card = both.yes(5).await;

    let mut kept = vec![both.kept(card).await];
    let mut deaths = Vec::new();
    while kept.last().unwrap().lines == UNFOLLOWED.lines {
        let stop = Stop::After(deaths.len() + 1);
        let Some(last) = both.killed(at_death(deaths.len()), card, stop).await else {
            panic!("a beat ended and the card did not move, after {deaths:?}")
        };
        deaths.push(last);
        kept.push(both.kept(card).await);
    }
    kept.dedup();
    both.remove().await;

    assert_eq!(kept, [UNFOLLOWED, FOLLOWED, MOVED], "{deaths:?}");
}

/// Returns when the engine beats that dies after `deaths` others did, 100 s after the one before, so that each finds the last lease run out.
fn at_death(deaths: usize) -> u32 {
    100 * (1 + u32::try_from(deaths).unwrap())
}
