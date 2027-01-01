// SPDX-License-Identifier: Apache-2.0
//! The clauses that an effect (an act owed outside) keeps, whatever it does: each test takes the effect's kind, and goes through every kind that the program performs. The first holds that what an act brought back can be seen; and each of the others holds the kind to one promise against the engine's own loop, over the stores on Postgres.
//!
//! What a clause asks of a kind is stated once, in `kinds`, by functions that match over every kind: how something comes to owe the act, a card or a consent, how it comes to owe it no more, what the outside answers, what the record of an answer writes, and where that is read; what becomes of an act that a try may have done, where nothing settled the try; and by which calls the unit ends that settles one. So a new kind is held to every clause once it has its arm in each, which the compiler asks for, and stands in [`EffectKind::ALL`], to which the domain's tests hold the acts that a line can say. One clause is of the acts that a card owes alone, `an_act_settles_though_an_engine_dies_at_any_call_that_tells_that_it_keeps_failing`, since no other has a log to be told in. An ask that comes later than its try allows is in `asked_late`, and an act that is owed no more before any try of it began in `dropped`. The clauses speak of an effect, its row and its outcome, and of nothing that drives it: the engine's loop is the one driver that there is, and a second one brings it as an argument of these tests.

mod asked_late;
mod dropped;
mod kinds;

use flow_application::{EffectKey, EffectKind, KeptEffect};
use wire::access::ConsentId;

use super::super::stalled::Stop;
use super::super::{Both, at, card};
use super::FAR;
use kinds::{Lost, Recorded, Says, after_a_loss, askings, lost, outcome, outside, settling};

/// An engine whose try began and was answered by the outside, and which settled nothing yet: it finished the unit that began the try, called the outside, and began the next unit, in which it reads the policy.
const ANSWERED: Stop = Stop::Since("keep_effect", 2);

impl Both {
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

/// Runs `clause` for every kind, all at once, each over a database of its own: so that a clause takes no longer for a kind more.
async fn of_every_kind(clause: impl AsyncFn(EffectKind)) {
    let [first, second] = EffectKind::ALL.map(|kind| Box::pin(clause(kind)));
    tokio::join!(first, second);
}

/// Checks that the act known by `key`, owed in `both`, ends, and is recorded once, though one engine after another dies as it performs the act, from 100 s: the first at the call `first`, a name and how many calls after the first one of that name, and each next engine a call later, until one has died after the calls `last`, made one after another. Then no engine dies any more, and one beats. Each engine beats once the last lease ran out and the act may be tried again. Where the first dies before a try of its own is kept, each but the last leaves the row's tries as they were. It returns `both`.
async fn check_outlives(
    both: Both,
    key: EffectKey,
    first: (&'static str, usize),
    last: &[&str],
) -> Both {
    let outside = outside(key.kind(), Says::One);
    let (name, skipped) = first;
    let tries = both.owed(FAR).await.first().map(|effect| effect.tries);

    let mut deaths = Vec::new();
    let mut seconds = both.next_try().await.max(100);
    while !deaths.ends_with(last) {
        let stop = Stop::Since(name, skipped + deaths.len());
        let Some(call) = both.killed_over(seconds, key, stop, &outside).await else {
            panic!("a beat ended before {stop:?}, after {deaths:?}")
        };
        deaths.push(call);
        if name == "effect" && !deaths.ends_with(last) {
            let begun = both.owing().await.tries;
            assert_eq!(begun, tries.unwrap_or(0), "{key:?}, {deaths:?}");
        }
        seconds = both.next_try().await.max(seconds + 50);
    }
    both.works_over(None, &[seconds], &outside).await;
    both.check_settled().await;
    let outcomes = both.outcomes(key).await;

    let left = after_a_loss(key, Says::One);
    assert_eq!(outcomes, left, "{key:?}, {deaths:?}");
    both
}

/// Checks that an act of `kind` that may not be done twice ends, and is recorded once, whichever call an engine dies at from the outside's answer until the unit that settles the try is kept. For each such call in turn, another consent comes to owe the act in `both`, an engine performs it and dies there, and another beats once the act may be tried again. Each leaves that the act was given up, but the last, whose unit was kept: it leaves what the outside answered. The outside is asked once for each.
async fn check_each_ends(both: &mut Both, kind: EffectKind) {
    let outside = outside(kind, Says::One);
    let (mut deaths, mut left) = (Vec::new(), Vec::new());
    let mut seconds = 0;
    while !deaths.ends_with(settling(kind)) {
        let key = both.comes_to_owe(kind, seconds).await;
        let stop = Stop::Since("keep_effect", 2 + deaths.len());
        let dies = seconds + 100;
        let Some(call) = both.killed_over(dies, key, stop, &outside).await else {
            panic!("a beat ended before {stop:?}, after {deaths:?}")
        };
        deaths.push(call);
        let next = both.next_try().await.max(dies + 50);
        both.works_over(None, &[next], &outside).await;
        both.check_settled().await;
        left.push((key, both.outcomes(key).await));
        seconds = next;
    }

    let (last, before) = left.split_last().unwrap();
    for (key, outcomes) in before {
        let given_up = after_a_loss(*key, Says::One);
        assert_eq!(*outcomes, given_up, "{key:?}, {deaths:?}");
    }
    assert_eq!(last.1, outcome(last.0, Says::One), "{deaths:?}");
    assert_eq!(outside.asked(), deaths.len(), "{deaths:?}");
}

/// The clauses see what an act of each kind brought back, and tell one answer of its outside from another: else they would pass whatever the engine wrote.
///
/// Scenario: for each kind, what the record of one answer writes is asked for, and what that of the other does.
///
/// Expected behavior:
/// - each writes something, and the two differ.
#[test]
fn an_act_of_each_kind_leaves_a_record_that_tells_its_answers_apart() {
    for kind in EffectKind::ALL {
        let key = match kind {
            EffectKind::ReadPulls => EffectKey::ReadPulls(card(1)),
            EffectKind::BindInstallation => EffectKey::BindInstallation(ConsentId::numbered(1)),
        };

        let [one, another] = [Says::One, Says::Another].map(|says| outcome(key, says));

        let nothing = Recorded::default();
        assert!(one != nothing && another != nothing, "{kind:?}");
        assert_ne!(one, another, "{kind:?}");
    }
}

/// An owed act settles, and is recorded once, whichever call an engine dies at as it begins the act's try.
///
/// Scenario: for each kind, something comes to owe the act at 6 s. One engine after another beats from 100 s, each once the last one's lease ran out: the first dies once it has read the effect's row, the second a call later, and so on, until one has died once the unit that begins the try was kept. Then an engine beats as the act may be tried again.
///
/// Expected behavior:
/// - each engine that died before that unit was kept began no try, and nothing is recorded until then;
/// - what a lost try leaves of the act stands recorded, once: what the act brought back, where the act may be done twice, and that it was given up, where it may not;
/// - no effect that is owed has a try that nothing settled, or fails.
#[tokio::test]
async fn an_act_settles_though_an_engine_dies_at_any_call_that_begins_its_try() {
    of_every_kind(async |kind| {
        let mut both = Both::create().await;
        let key = both.comes_to_owe(kind, 5).await;

        let kept = ["keep_effect", "finish"];
        let both = Box::pin(check_outlives(both, key, ("effect", 0), &kept)).await;
        both.remove().await;
    })
    .await;
}

/// An owed act settles, and is recorded once, whichever call an engine dies at as it begins a try after one that nothing settled, which failed at its end.
///
/// Scenario: for each kind, something comes to owe the act at 6 s, and an engine performs it at 10 s and dies once the outside has answered it. One engine after another beats once that try has ended, each once the last one's lease ran out: the first dies once it has read the effect's row, the second a call later, and so on, until one has died once the unit was kept that begins the next try, or that gives up an act that may not be done twice. Then an engine beats as the act may be tried again.
///
/// Expected behavior:
/// - what a lost try leaves of the act stands recorded, once;
/// - no effect that is owed has a try that nothing settled, or fails.
#[tokio::test]
async fn an_act_settles_though_an_engine_dies_at_any_call_that_begins_a_try_after_a_lost_one() {
    of_every_kind(async |kind| {
        let mut both = Both::create().await;
        let key = both.comes_to_owe(kind, 5).await;
        both.killed_over(10, key, ANSWERED, &outside(kind, Says::One))
            .await;

        let kept = match lost(kind) {
            Lost::Repeats => ["keep_effect", "finish"],
            Lost::GivesUp => ["remove_effect", "finish"],
        };
        let both = Box::pin(check_outlives(both, key, ("effect", 0), &kept)).await;
        both.remove().await;
    })
    .await;
}

/// An act that a card owes, and that has failed for an hour, settles, is recorded once and is told once, whichever call an engine dies at of the unit that begins a try and writes the effect's line of the one before, which nothing settled. An act that no card owes has no log to be told in.
///
/// Scenario: for each kind that a card owes, a card comes to owe the act at 6 s, and an engine performs it at 10 s over an outside that fails; another performs it at 3 700 s, and dies once the outside has answered it, so that its try failed at its end, more than an hour after the first failure. One engine after another beats once that try has ended, each once the last one's lease ran out: the first dies once it has read the effect's row, the second a call later, and so on, until one has died once the unit that begins the try was kept, with the line written in it. Then an engine beats as the act may be tried again.
///
/// Expected behavior:
/// - what the act brought back is on the card's log, once, and so is the line that says that the effect fails since 10 s;
/// - no effect that is owed has a try that nothing settled, or fails.
#[tokio::test]
async fn an_act_settles_though_an_engine_dies_at_any_call_that_tells_that_it_keeps_failing() {
    of_every_kind(async |kind| {
        let mut both = Both::create().await;
        let key = both.comes_to_owe(kind, 5).await;
        let card = match key {
            EffectKey::ReadPulls(card) => card,
            EffectKey::BindInstallation(_) => {
                both.remove().await;
                return;
            }
        };
        let answers = outside(kind, Says::One);
        both.works_over(None, &[10], &outside(kind, Says::Nothing))
            .await;
        both.killed_over(3_700, key, ANSWERED, &answers).await;

        let kept = ["append", "keep_effect", "finish"];
        let both = Box::pin(check_outlives(both, key, ("effect", 0), &kept)).await;
        let told = both.told(card).await;
        both.remove().await;

        let since: Vec<_> = told.iter().map(|line| line.since).collect();
        assert_eq!(since, [at(10)], "{kind:?}");
    })
    .await;
}

/// An owed act settles, and is recorded once, whichever call an engine dies at between the outside's answer and the end of the unit that settles the try.
///
/// Scenario: for each kind whose act may be done twice, a card comes to owe the act at 6 s. One engine after another beats from 100 s, each as the act may be tried again: the first dies once the outside has answered it, the second a call later, and so on, until one has died once the unit that settles its try was kept. Then an engine beats as the act may be tried again. For each kind whose act may not, another consent comes to owe the act for each such call, and an engine beats after each death as the act may be tried again.
///
/// Expected behavior:
/// - what the act brought back is on the card's log, once;
/// - each consent's act is recorded whole by the engine that died after the unit was kept, and was given up where the engine died before, with the outside asked once for each;
/// - no effect that is owed has a try that nothing settled, or fails.
#[tokio::test]
async fn an_act_settles_though_an_engine_dies_at_any_call_that_settles_its_try() {
    of_every_kind(async |kind| {
        let mut both = Both::create().await;
        match lost(kind) {
            Lost::Repeats => {
                let key = both.comes_to_owe(kind, 5).await;
                let answered = ("keep_effect", 2);
                both = Box::pin(check_outlives(both, key, answered, settling(kind))).await;
            }
            Lost::GivesUp => Box::pin(check_each_ends(&mut both, kind)).await,
        }
        both.remove().await;
    })
    .await;
}

/// An owed act settles once its outside answers again, however often the outside failed it before.
///
/// Scenario: for each kind, something comes to owe the act at 6 s. An engine beats at 10 s, and three times more as the act may be tried again and the last lease has run out, over an outside that fails; then an engine beats so over one that answers.
///
/// Expected behavior:
/// - after the four failures, no record of the act stands, and the effect fails since 10 s;
/// - after the answer, what the act brought back stands recorded, once, and no effect that is owed fails.
#[tokio::test]
async fn an_act_settles_once_its_outside_answers_again() {
    of_every_kind(async |kind| {
        let mut both = Both::create().await;
        let key = both.comes_to_owe(kind, 5).await;
        let failing = outside(kind, Says::Nothing);

        let mut last = 10;
        both.works_over(None, &[last], &failing).await;
        for _ in 0..3 {
            last = both.next_try().await.max(last + 50);
            both.works_over(None, &[last], &failing).await;
        }
        let (before, since) = (both.outcomes(key).await, both.owing().await.failing_since);
        let next = both.next_try().await.max(last + 50);
        both.works_over(None, &[next], &outside(kind, Says::One))
            .await;
        both.check_settled().await;
        let after = both.outcomes(key).await;
        both.remove().await;

        let none_yet = (Recorded::default(), Some(at(10)));
        assert_eq!((before, since), none_yet, "{kind:?}");
        assert_eq!(after, outcome(key, Says::One), "{kind:?}");
    })
    .await;
}

/// No act is tried before its time: neither while its last try waits after a failure, nor while a try of it runs, nor while one that nothing settled waits after its end.
///
/// Scenario: for each kind, something comes to owe the act at 6 s, and an engine performs it at 10 s over an outside that fails. Over an outside that answers, the same engine beats a second before the row says that the next try may begin; another performs the act 50 s after that time, and dies once the outside has answered it; another beats 100 s later, while that try runs; and one more a second before the row says that the next may begin, and 50 s after that.
///
/// Expected behavior:
/// - the outside that answers is asked by the engine that died, and by the last beat where the act may be done twice, and by no other.
#[tokio::test]
async fn no_act_is_tried_before_its_time() {
    of_every_kind(async |kind| {
        let mut both = Both::create().await;
        let mine = Some(both.hold(0, None).await.unwrap().number);
        let key = both.comes_to_owe(kind, 5).await;
        let answers = outside(kind, Says::One);
        let mut asked = Vec::new();

        both.works_over(mine, &[10], &outside(kind, Says::Nothing))
            .await;
        let after_failure = both.next_try().await;
        both.works_over(mine, &[after_failure - 1], &answers).await;
        asked.push(answers.asked());
        let began = after_failure + 50;
        both.killed_over(began, key, ANSWERED, &answers).await;
        asked.push(answers.asked());
        both.works_over(None, &[began + 100], &answers).await;
        asked.push(answers.asked());
        let after_loss = both.next_try().await;
        both.works_over(None, &[after_loss - 1], &answers).await;
        asked.push(answers.asked());
        both.works_over(None, &[after_loss + 50], &answers).await;
        asked.push(answers.asked());
        both.remove().await;

        assert_eq!(asked, [0, 1, 1, 1, askings(kind)], "{kind:?}");
    })
    .await;
}

/// An act that was done outside, and whose answer was lost, is done again, and leaves what one act leaves: what makes the repeat safe is its kind's to say, as [`EffectKind`] does. One that its kind says may not be done twice is given up, and the outside is not asked again.
///
/// Scenario: for each kind, something comes to owe the act at 6 s. An engine performs it at 10 s, and dies once the outside has answered it; another beats as the act may be tried again.
///
/// Expected behavior:
/// - the outside was asked twice, and what the act brought back stands recorded once;
/// - but for an act that may not be done twice the outside was asked once, and what stands recorded is that it was given up.
#[tokio::test]
async fn a_repeat_of_an_act_leaves_what_one_act_leaves() {
    of_every_kind(async |kind| {
        let mut both = Both::create().await;
        let key = both.comes_to_owe(kind, 5).await;
        let outside = outside(kind, Says::One);

        both.killed_over(10, key, ANSWERED, &outside).await;
        let next = both.next_try().await;
        both.works_over(None, &[next], &outside).await;
        let outcomes = both.outcomes(key).await;
        both.remove().await;

        assert_eq!(outside.asked(), askings(kind), "{kind:?}");
        assert_eq!(outcomes, after_a_loss(key, Says::One), "{kind:?}");
    })
    .await;
}

/// A try that comes back once its time has gone keeps nothing, and the effect stays as its row was.
///
/// Scenario: for each kind, something comes to owe the act at 6 s. An engine performs it at 10 s, and freezes once the outside has answered it; meanwhile the end of the try is moved by hand to 10 s, the time of the unit that is to settle it, as where the engine slept through the try's time, and when the effect is due to 20 s; then the engine wakes, and its beat ends.
///
/// Expected behavior:
/// - no record of the act stands;
/// - the row is as it was before the engine woke: its one try ended at 10 s, and nothing settled it.
#[tokio::test]
async fn a_late_try_keeps_nothing() {
    let time_gone =
        "UPDATE effects SET try_ends_at = '2027-01-01T00:00:10Z', due_at = '2027-01-01T00:00:20Z'";
    for kind in EffectKind::ALL {
        let mut both = Both::create().await;
        let key = both.comes_to_owe(kind, 5).await;

        let meanwhile = async {
            both.empty.kept(time_gone).await.unwrap();
            both.owing().await
        };
        let answers = outside(kind, Says::One);
        let asleep = both
            .frozen_over(10, None, ANSWERED, &answers, meanwhile)
            .await;
        let woken = both.owing().await;
        let outcomes = both.outcomes(key).await;
        both.remove().await;

        assert_eq!((asleep.tries, asleep.ends), (1, Some(at(10))), "{kind:?}");
        assert_eq!(woken, asleep, "{kind:?}");
        assert_eq!(outcomes, Recorded::default(), "{kind:?}");
    }
}

/// A try that comes back once the next one was settled, or the act was given up in its place, keeps nothing: what was recorded then stands alone, and so does the row as it was left.
///
/// Scenario: for each kind, something comes to owe the act at 6 s. An engine performs it at 10 s, and freezes once the outside has answered it one way; meanwhile another engine beats as the act may be tried again, over an outside that answers it another way; then the first wakes, and its beat ends.
///
/// Expected behavior:
/// - what the second engine's try brought back stands recorded, once, or that the second engine gave the act up, and nothing of the first's;
/// - what is owed is as the second engine left it.
#[tokio::test]
async fn a_try_that_a_newer_one_overtook_keeps_nothing_of_its_act() {
    of_every_kind(async |kind| {
        let mut both = Both::create().await;
        let key = both.comes_to_owe(kind, 5).await;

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
        let outcomes = both.outcomes(key).await;
        both.remove().await;

        assert_eq!(outcomes, after_a_loss(key, Says::Another), "{kind:?}");
        assert_eq!(woken, asleep, "{kind:?}");
    })
    .await;
}

/// What an act brought back is recorded in the unit that settles its try, and once, however often the act comes round after it with the same answer.
///
/// Scenario: for each kind, something comes to owe the act at 6 s. An engine performs it at 10 s, and dies before it keeps the unit that settles the try, with the record written in it; another beats as the act may be tried again; and a third beats 5 000 s and 10 000 s after, by when an act that comes round is due again.
///
/// Expected behavior:
/// - after the first engine died, no record of the act stands, and nothing settled its try;
/// - after the second's beat, what a lost try leaves of the act stands recorded, and nothing owed waits on a try;
/// - after the third's beats, that stands once still.
#[tokio::test]
async fn an_outcome_reaches_the_log_once_with_the_try_that_it_settles() {
    of_every_kind(async |kind| {
        let mut both = Both::create().await;
        let key = both.comes_to_owe(kind, 5).await;
        let (written, outside) = (Stop::Before(settling(kind)), outside(kind, Says::One));

        let died = both.killed_over(10, key, written, &outside).await;
        let lost = (both.outcomes(key).await, both.owing().await.ends);
        let next = both.next_try().await;
        both.works_over(None, &[next], &outside).await;
        both.check_settled().await;
        let settled = both.outcomes(key).await;
        both.works_over(None, &[next + 5_000, next + 10_000], &outside)
            .await;
        let after = both.outcomes(key).await;
        both.remove().await;

        assert_eq!(died, Some("finish"), "{kind:?}");
        assert_eq!(lost, (Recorded::default(), Some(at(190))), "{kind:?}");
        assert_eq!(settled, after_a_loss(key, Says::One), "{kind:?}");
        assert_eq!(after, settled, "{kind:?}");
    })
    .await;
}
