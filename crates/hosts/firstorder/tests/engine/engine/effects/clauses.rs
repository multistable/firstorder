// SPDX-License-Identifier: Apache-2.0
//! The clauses that an effect (an act owed outside) keeps, whatever it does: each test takes the effect's kind, goes through every kind that the program performs, and holds it to one promise against the engine's own loop, over the stores on Postgres.
//!
//! What a clause asks of a kind is stated once, in the five functions that match over every kind: how a card comes to owe the act, how it comes to owe it no more, what the outside answers, what the record of an answer writes, and which lines (of the log) such a record is. So a new kind is held to every clause once it has its arm in each, which the compiler asks for, and stands in [`EffectKind::ALL`], to which the domain's tests hold the acts that a line can say. An ask that comes later than its try allows is in `asked_late`. The clauses speak of an effect, its row and its outcome, and of nothing that drives it: the engine's loop is the one driver that there is, and a second one brings it as an argument of these tests.

mod asked_late;

use flow_application::{EffectKind, KeptEffect};
use landing_application::testing::{Scripted, found};
use wire::board::CardId;
use wire::flow::{EffectFailed, PullClosed, PullOpened};
use wire::landing::{ForgeFailure, PullState};
use wire::log::Event;

use super::super::stalled::Stop;
use super::super::{Both, at};
use super::{FAR, link, linked, pull_line, scripted, unlinked};

/// An engine that read which effects are due, and took up none yet.
const DUE_READ: Stop = Stop::Since("due_effects", 0);

/// An engine whose try began and was answered by the outside, and which settled nothing yet: it finished the unit that began the try, called the outside, and began the next unit, in which it reads the policy.
const ANSWERED: Stop = Stop::Since("keep_effect", 2);

/// What the outside answers of an act.
#[derive(Clone, Copy, Debug)]
enum Says {
    /// That the act was done, in one way.
    One,
    /// That the act was done, in a way that the card's log tells from [`Says::One`].
    Another,
    /// Nothing: the outside itself fails the act.
    Nothing,
}

/// Returns the outside of the act of `kind`, which answers what `says` says each time that it is asked.
fn outside(kind: EffectKind, says: Says) -> Scripted {
    match kind {
        EffectKind::ReadPulls => {
            let answer = match says {
                Says::One => Ok(found(1, PullState::Open)),
                Says::Another => Ok(found(1, PullState::Closed)),
                Says::Nothing => Err(ForgeFailure::Unreachable),
            };
            scripted(vec![(1, answer)])
        }
    }
}

/// Returns what the record of the answer `says`, to an act of `kind`, writes on its card, once.
fn outcome(kind: EffectKind, says: Says) -> Vec<Event> {
    let link = link(1);
    match kind {
        EffectKind::ReadPulls => match says {
            Says::One => vec![Event::PullOpened(PullOpened { link })],
            Says::Another => vec![Event::PullClosed(PullClosed { link })],
            Says::Nothing => vec![],
        },
    }
}

/// Returns whether `event` records what an act of `kind` brought back.
fn records(kind: EffectKind, event: &Event) -> bool {
    match kind {
        EffectKind::ReadPulls => pull_line(event).is_some(),
    }
}

impl Both {
    /// Makes a card at `seconds`, and has it owe the act of `kind` from the next beat that advances it, and returns it.
    async fn comes_to_owe(&mut self, kind: EffectKind, seconds: u32) -> CardId {
        let [made] = self.created(seconds, 1).await[..] else {
            panic!("one card")
        };
        match kind {
            EffectKind::ReadPulls => self.written(seconds + 1, &[linked(made, 1)]).await,
        }
        made
    }

    /// Has `card` owe the act of `kind` no more, by what a person does to the card at `seconds`.
    async fn owes_no_more(&self, kind: EffectKind, seconds: u32, card: CardId) {
        match kind {
            EffectKind::ReadPulls => self.written(seconds, &[unlinked(card, 1)]).await,
        }
    }

    /// Returns the lines (of the log) of `card` that record what an act of `kind` brought back, in order.
    async fn outcomes(&self, kind: EffectKind, card: CardId) -> Vec<Event> {
        let mut events = self.events(card).await;
        events.retain(|event| records(kind, event));
        events
    }

    /// Returns when the next try of the effect that is owed may begin, in seconds, or 0 where none is owed any more.
    async fn next_try(&self) -> u32 {
        let owed = self.owed(FAR).await;
        let next = owed.iter().map(KeptEffect::next).max();
        next.map_or(0, |next| u32::try_from(next.seconds_since(at(0))).unwrap())
    }

    /// Checks that nothing owed waits on a fault: each effect that is still owed was settled by its last try, and does not fail.
    async fn check_settled(&self) {
        let owed = self.owed(FAR).await;
        assert!(
            owed.iter()
                .all(|effect| (effect.ends, effect.failing_since) == (None, None)),
            "{owed:?}"
        );
    }
}

/// Checks that the act of `kind` that `card` owes in `both` settles, and is recorded once, though one engine after another dies as it performs the act, from 100 s: the first at the call `first`, a name and how many calls after the first one of that name, and each next engine a call later, until one has died after the calls `last`, made one after another. Then no engine dies any more, and one beats. Each engine beats once the last lease ran out and the act may be tried again. It returns the card's lines that say that the act keeps failing.
async fn check_outlives(
    both: Both,
    kind: EffectKind,
    card: CardId,
    first: (&'static str, usize),
    last: &[&str],
) -> Vec<EffectFailed> {
    let outside = outside(kind, Says::One);
    let (name, skipped) = first;

    let mut deaths = Vec::new();
    let mut seconds = both.next_try().await.max(100);
    while !deaths.ends_with(last) {
        let stop = Stop::Since(name, skipped + deaths.len());
        let Some(call) = both.killed_over(seconds, card, stop, &outside).await else {
            panic!("a beat ended before {stop:?}, after {deaths:?}")
        };
        deaths.push(call);
        seconds = both.next_try().await.max(seconds + 50);
    }
    both.works_over(None, &[seconds], &outside).await;
    both.check_settled().await;
    let (outcomes, told) = (both.outcomes(kind, card).await, both.told(card).await);
    both.remove().await;

    assert_eq!(outcomes, outcome(kind, Says::One), "{kind:?}, {deaths:?}");
    told
}

/// The clauses see what an act of each kind brought back, and tell one answer of its outside from another: else they would pass whatever the engine wrote.
///
/// Scenario: for each kind, what the record of one answer writes on the card is asked for, and what that of the other does.
///
/// Expected behavior:
/// - each writes something, and the two differ.
#[test]
fn an_act_of_each_kind_leaves_a_record_that_tells_its_answers_apart() {
    for kind in EffectKind::ALL {
        let [one, another] = [Says::One, Says::Another].map(|says| outcome(kind, says));

        assert!(!one.is_empty() && !another.is_empty(), "{kind:?}");
        assert_ne!(one, another, "{kind:?}");
    }
}

/// An owed act settles, and is recorded once, whichever call of the unit that begins its try an engine dies at.
///
/// Scenario: for each kind, a card comes to owe the act at 6 s. One engine after another beats from 100 s, each once the last one's lease ran out: the first dies once it has read the effect's row, the second a call later, and so on, until one has died once the unit that begins the try was kept. Then an engine beats as the act may be tried again.
///
/// Expected behavior:
/// - what the act brought back is on the card's log, once;
/// - no effect that is owed has a try that nothing settled, or fails.
#[tokio::test]
async fn an_act_settles_though_an_engine_dies_at_any_call_that_begins_its_try() {
    for kind in EffectKind::ALL {
        let mut both = Both::create().await;
        let card = both.comes_to_owe(kind, 5).await;

        let kept = ["keep_effect", "finish"];
        Box::pin(check_outlives(both, kind, card, ("effect", 0), &kept)).await;
    }
}

/// An owed act settles, and is recorded once, whichever call an engine dies at of the unit that begins a try after one that nothing settled, which holds the policy in force, since it may write the effect's line of that one.
///
/// Scenario: for each kind, a card comes to owe the act at 6 s, and an engine performs it at 10 s and dies once the outside has answered it. One engine after another beats once that try has ended, each once the last one's lease ran out: the first dies once it has read the effect's row, the second a call later, and so on, until one has died once the unit that begins the try was kept. Then an engine beats as the act may be tried again.
///
/// Expected behavior:
/// - what the act brought back is on the card's log, once;
/// - no effect that is owed has a try that nothing settled, or fails.
#[tokio::test]
async fn an_act_settles_though_an_engine_dies_at_any_call_that_begins_a_try_after_a_lost_one() {
    for kind in EffectKind::ALL {
        let mut both = Both::create().await;
        let card = both.comes_to_owe(kind, 5).await;
        both.killed_over(10, card, ANSWERED, &outside(kind, Says::One))
            .await;

        let kept = ["keep_effect", "finish"];
        Box::pin(check_outlives(both, kind, card, ("effect", 0), &kept)).await;
    }
}

/// An owed act that has failed for an hour settles, is recorded once and is told once, whichever call an engine dies at of the unit that begins a try and writes the effect's line of the one before, which nothing settled.
///
/// Scenario: for each kind, a card comes to owe the act at 6 s, and an engine performs it at 10 s over an outside that fails; another performs it at 3 700 s, and dies once the outside has answered it, so that its try failed at its end, more than an hour after the first failure. One engine after another beats once that try has ended, each once the last one's lease ran out: the first dies once it has read the effect's row, the second a call later, and so on, until one has died once the unit that begins the try was kept, with the line written in it. Then an engine beats as the act may be tried again.
///
/// Expected behavior:
/// - what the act brought back is on the card's log, once, and so is the line that says that the effect fails since 10 s;
/// - no effect that is owed has a try that nothing settled, or fails.
#[tokio::test]
async fn an_act_settles_though_an_engine_dies_at_any_call_that_tells_that_it_keeps_failing() {
    for kind in EffectKind::ALL {
        let mut both = Both::create().await;
        let card = both.comes_to_owe(kind, 5).await;
        let answers = outside(kind, Says::One);
        both.works_over(None, &[10], &outside(kind, Says::Nothing))
            .await;
        both.killed_over(3_700, card, ANSWERED, &answers).await;

        let kept = ["append", "keep_effect", "finish"];
        let told = Box::pin(check_outlives(both, kind, card, ("effect", 0), &kept)).await;

        let since: Vec<_> = told.iter().map(|line| line.since).collect();
        assert_eq!(since, [at(10)], "{kind:?}");
    }
}

/// An owed act settles, and is recorded once, whichever call an engine dies at between the outside's answer and the end of the unit that settles the try.
///
/// Scenario: for each kind, a card comes to owe the act at 6 s. One engine after another beats from 100 s, each as the act may be tried again: the first dies once the outside has answered it, the second a call later, and so on, until one has died once the unit that settles its try was kept. Then an engine beats as the act may be tried again.
///
/// Expected behavior:
/// - what the act brought back is on the card's log, once;
/// - no effect that is owed has a try that nothing settled, or fails.
#[tokio::test]
async fn an_act_settles_though_an_engine_dies_at_any_call_that_settles_its_try() {
    let settled = ["append", "keep_effect", "finish"];
    for kind in EffectKind::ALL {
        let mut both = Both::create().await;
        let card = both.comes_to_owe(kind, 5).await;

        let answered = ("keep_effect", 2);
        Box::pin(check_outlives(both, kind, card, answered, &settled)).await;
    }
}

/// An owed act settles once its outside answers again, however often the outside failed it before.
///
/// Scenario: for each kind, a card comes to owe the act at 6 s. An engine beats at 10 s, and three times more as the act may be tried again, over an outside that fails; then an engine beats as the act may be tried again, over one that answers.
///
/// Expected behavior:
/// - after the four failures, the card's log holds no record of the act, and the effect fails since 10 s;
/// - after the answer, the log holds what the act brought back, once, and no effect that is owed fails.
#[tokio::test]
async fn an_act_settles_once_its_outside_answers_again() {
    for kind in EffectKind::ALL {
        let mut both = Both::create().await;
        let card = both.comes_to_owe(kind, 5).await;
        let failing = outside(kind, Says::Nothing);

        both.works_over(None, &[10], &failing).await;
        for _ in 0..3 {
            let next = both.next_try().await;
            both.works_over(None, &[next], &failing).await;
        }
        let (before, since) = (
            both.outcomes(kind, card).await,
            both.owing().await.failing_since,
        );
        let next = both.next_try().await;
        both.works_over(None, &[next], &outside(kind, Says::One))
            .await;
        both.check_settled().await;
        let after = both.outcomes(kind, card).await;
        both.remove().await;

        assert_eq!((before, since), (vec![], Some(at(10))), "{kind:?}");
        assert_eq!(after, outcome(kind, Says::One), "{kind:?}");
    }
}

/// No act is tried before its time: neither while its last try waits after a failure, nor while a try of it runs, nor while one that nothing settled waits after its end.
///
/// Scenario: for each kind, a card comes to owe the act at 6 s, and an engine performs it at 10 s over an outside that fails. Over an outside that answers, an engine beats a second before the row says that the next try may begin; another performs the act 50 s after that time, and dies once the outside has answered it; another beats 100 s later, while that try runs; and one more a second before the row says that the next may begin, and 50 s after that.
///
/// Expected behavior:
/// - the outside that answers is asked by the engine that died and by the last beat, and by no other.
#[tokio::test]
async fn no_act_is_tried_before_its_time() {
    for kind in EffectKind::ALL {
        let mut both = Both::create().await;
        let card = both.comes_to_owe(kind, 5).await;
        let answers = outside(kind, Says::One);
        let mut asked = Vec::new();

        both.works_over(None, &[10], &outside(kind, Says::Nothing))
            .await;
        let after_failure = both.next_try().await;
        both.works_over(None, &[after_failure - 1], &answers).await;
        asked.push(answers.asked().len());
        let began = after_failure + 50;
        both.killed_over(began, card, ANSWERED, &answers).await;
        asked.push(answers.asked().len());
        both.works_over(None, &[began + 100], &answers).await;
        asked.push(answers.asked().len());
        let after_loss = both.next_try().await;
        both.works_over(None, &[after_loss - 1], &answers).await;
        asked.push(answers.asked().len());
        both.works_over(None, &[after_loss + 50], &answers).await;
        asked.push(answers.asked().len());
        both.remove().await;

        assert_eq!(asked, [0, 1, 1, 1, 2], "{kind:?}");
    }
}

/// An act that was done outside, and whose answer was lost, is done again, and leaves on the card what one act leaves: what makes the repeat safe is its kind's to say, as [`EffectKind`] does.
///
/// Scenario: for each kind, a card comes to owe the act at 6 s. An engine performs it at 10 s, and dies once the outside has answered it; another beats as the act may be tried again.
///
/// Expected behavior:
/// - the outside was asked twice;
/// - the card's log holds what the act brought back once.
#[tokio::test]
async fn a_repeat_of_an_act_leaves_what_one_act_leaves() {
    for kind in EffectKind::ALL {
        let mut both = Both::create().await;
        let card = both.comes_to_owe(kind, 5).await;
        let outside = outside(kind, Says::One);

        both.killed_over(10, card, ANSWERED, &outside).await;
        let next = both.next_try().await;
        both.works_over(None, &[next], &outside).await;
        let outcomes = both.outcomes(kind, card).await;
        both.remove().await;

        assert_eq!(outside.asked().len(), 2, "{kind:?}");
        assert_eq!(outcomes, outcome(kind, Says::One), "{kind:?}");
    }
}

/// A try that comes back once its time has gone keeps nothing, and the effect stays as its row was.
///
/// Scenario: for each kind, a card comes to owe the act at 6 s. An engine performs it at 10 s, and freezes once the outside has answered it; meanwhile the end of the try is moved by hand to 10 s, the time of the unit that is to settle it, as where the engine slept through the try's time, and when the effect is due to 20 s; then the engine wakes, and its beat ends.
///
/// Expected behavior:
/// - the card's log holds no record of the act;
/// - the row is as it was before the engine woke: its one try ended at 10 s, and nothing settled it.
#[tokio::test]
async fn a_late_try_keeps_nothing() {
    let time_gone =
        "UPDATE effects SET try_ends_at = '2027-01-01T00:00:10Z', due_at = '2027-01-01T00:00:20Z'";
    for kind in EffectKind::ALL {
        let mut both = Both::create().await;
        let card = both.comes_to_owe(kind, 5).await;

        let meanwhile = async {
            both.empty.kept(time_gone).await.unwrap();
            both.owing().await
        };
        let answers = outside(kind, Says::One);
        let asleep = both
            .frozen_over(10, None, ANSWERED, &answers, meanwhile)
            .await;
        let woken = both.owing().await;
        let outcomes = both.outcomes(kind, card).await;
        both.remove().await;

        assert_eq!((asleep.tries, asleep.ends), (1, Some(at(10))), "{kind:?}");
        assert_eq!(woken, asleep, "{kind:?}");
        assert_eq!(outcomes, [], "{kind:?}");
    }
}

/// A try that comes back once a newer one was settled keeps nothing: what the newer one brought back stands alone, and so does the row as it left it.
///
/// Scenario: for each kind, a card comes to owe the act at 6 s. An engine performs it at 10 s, and freezes once the outside has answered it one way; meanwhile another engine beats as the act may be tried again, over an outside that answers it another way; then the first wakes, and its beat ends.
///
/// Expected behavior:
/// - the card's log holds what the second engine's try brought back, once, and nothing of the first's;
/// - what is owed is as the second engine left it.
#[tokio::test]
async fn a_try_that_a_newer_one_overtook_keeps_nothing_of_its_act() {
    for kind in EffectKind::ALL {
        let mut both = Both::create().await;
        let card = both.comes_to_owe(kind, 5).await;

        let meanwhile = async {
            let next = both.next_try().await;
            both.works_over(None, &[next], &outside(kind, Says::Another))
                .await;
            both.owed(FAR).await
        };
        let answers = outside(kind, Says::One);
        let asleep = both
            .frozen_over(10, None, ANSWERED, &answers, meanwhile)
            .await;
        let woken = both.owed(FAR).await;
        let outcomes = both.outcomes(kind, card).await;
        both.remove().await;

        assert_eq!(outcomes, outcome(kind, Says::Another), "{kind:?}");
        assert_eq!(woken, asleep, "{kind:?}");
    }
}

/// An act that its card owes no more before any try of it began is never performed, whether the next engine finds it so or the one that was about to begin the try.
///
/// Scenario: for each kind, a card comes to owe the act at 6 s; an engine beats at 10 s, and dies once it has read that the act is due; the card owes the act no more from 20 s, and another engine beats at 60 s. Then a second card comes to owe the act at 101 s; an engine beats at 110 s, and freezes once it has read that the act is due; the card owes the act no more from 111 s, and the engine wakes and ends its beat.
///
/// Expected behavior:
/// - each card owed the act when it was dropped, with no try;
/// - the outside is never asked, neither card's log holds a record of the act, and nothing is owed after.
#[tokio::test]
async fn an_act_dropped_before_any_try_began_is_never_performed() {
    for kind in EffectKind::ALL {
        let mut both = Both::create().await;
        let outside = outside(kind, Says::One);

        let first = both.comes_to_owe(kind, 5).await;
        both.killed_over(10, first, DUE_READ, &outside).await;
        let killed: KeptEffect = both.owing().await;
        both.owes_no_more(kind, 20, first).await;
        both.works_over(None, &[60], &outside).await;
        let after_the_kill = both.owed(FAR).await;
        let second = both.comes_to_owe(kind, 100).await;
        let meanwhile = async {
            let owed = both.owing().await;
            both.owes_no_more(kind, 111, second).await;
            owed
        };
        let frozen = both
            .frozen_over(110, None, DUE_READ, &outside, meanwhile)
            .await;
        let after_the_freeze = both.owed(FAR).await;
        let outcomes = [
            both.outcomes(kind, first).await,
            both.outcomes(kind, second).await,
        ];
        both.remove().await;

        let owed = [(killed.card, killed.tries), (frozen.card, frozen.tries)];
        assert_eq!(owed, [(first, 0), (second, 0)], "{kind:?}");
        assert_eq!(outside.asked().len(), 0, "{kind:?}");
        assert_eq!(outcomes, [[], []], "{kind:?}");
        assert_eq!([after_the_kill, after_the_freeze], [[], []], "{kind:?}");
    }
}

/// What an act brought back reaches the card's log in the unit that settles its try, and once, however often the act comes round after it with the same answer.
///
/// Scenario: for each kind, a card comes to owe the act at 6 s. An engine performs it at 10 s, and dies before it keeps the unit that settles the try, with the record written in it; another beats as the act may be tried again; and a third beats 5 000 s and 10 000 s after, by when an act that comes round is due again.
///
/// Expected behavior:
/// - after the first engine died, the log holds no record of the act, and nothing settled its try;
/// - after the second's beat, the log holds what the act brought back, and nothing owed waits on a try;
/// - after the third's beats, it holds that once still.
#[tokio::test]
async fn an_outcome_reaches_the_log_once_with_the_try_that_it_settles() {
    let written = Stop::Before(&["append", "keep_effect", "finish"]);
    for kind in EffectKind::ALL {
        let mut both = Both::create().await;
        let card = both.comes_to_owe(kind, 5).await;
        let outside = outside(kind, Says::One);

        both.killed_over(10, card, written, &outside).await;
        let lost = (both.outcomes(kind, card).await, both.owing().await.ends);
        let next = both.next_try().await;
        both.works_over(None, &[next], &outside).await;
        both.check_settled().await;
        let settled = both.outcomes(kind, card).await;
        both.works_over(None, &[next + 5_000, next + 10_000], &outside)
            .await;
        let after = both.outcomes(kind, card).await;
        both.remove().await;

        assert_eq!(lost, (vec![], Some(at(190))), "{kind:?}");
        assert_eq!(settled, outcome(kind, Says::One), "{kind:?}");
        assert_eq!(after, settled, "{kind:?}");
    }
}
