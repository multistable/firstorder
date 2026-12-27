// SPDX-License-Identifier: Apache-2.0
//! Which work orders a runner starts an attempt from, and that each is handed on as it came.

use firstorder_runner::testing::{Act, LauncherInMemory, ProgramOfAPool};
use firstorder_runner::{Outcome, Unstarted, WhyUnstarted};
use serde_json::{Value, json};
use wire::board::CardId;
use wire::flow::{AttemptRef, HandedClaim, ReturnedLoss};

use crate::made::{attempt, claim, claim_with, last_time, returns, runner};

/// What a round came to, what it handed back, and what the launcher did.
type Round = (Outcome, Vec<(AttemptRef, ReturnedLoss)>, Vec<Act>);

/// Returns the round where card 1's attempt is handed out as `odd` beside card 2's, whose order can be used.
fn beside_a_good_one(odd: HandedClaim) -> Round {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    program.offer(odd);
    program.offer(claim(2));

    let outcome = runner().round(&program, &launcher, last_time);

    (outcome, returns(&program), launcher.acts())
}

/// Returns the round that did `acts`, and in which card 1's attempt alone was not started, for `why`, and was returned as never started.
fn unstarted(why: WhyUnstarted, acts: Vec<Act>) -> Round {
    let attempt = attempt(1);
    let outcome = Outcome {
        unstarted: vec![Unstarted { attempt, why }],
        ..Outcome::default()
    };
    (outcome, vec![(attempt, ReturnedLoss::NeverStarted)], acts)
}

/// A work order that names another attempt, another organisation or another pool than its claim's costs its own claim alone.
///
/// Scenario: card 1's attempt is handed out beside card 2's, five times, each time with a work order that differs in one name: its card, its turn, its attempt, its organisation and its pool.
///
/// Expected behavior:
/// - each time, card 1's attempt is returned as never started, for another attempt or another pool as the order's name says, and card 2's is started.
#[test]
fn an_order_for_another_attempt_or_pool_costs_its_claim_alone() {
    let cases: [(&str, Value, WhyUnstarted); 5] = [
        (
            "card",
            json!(CardId::numbered(9)),
            WhyUnstarted::AnotherAttempt,
        ),
        ("turn", json!(2), WhyUnstarted::AnotherAttempt),
        ("attempt", json!(2), WhyUnstarted::AnotherAttempt),
        ("org", json!("another"), WhyUnstarted::AnotherPool),
        ("pool", json!("another"), WhyUnstarted::AnotherPool),
    ];

    for (field, value, why) in cases {
        let odd = claim_with(1, |order| order[field] = value);

        assert_eq!(
            beside_a_good_one(odd),
            unstarted(why, vec![Act::Started(claim(2))]),
            "{field}"
        );
    }
}

/// A work order of another shape costs its own claim alone, and is never guessed at.
///
/// Scenario: card 1's attempt is handed out beside card 2's, with a work order of the shape 2.
///
/// Expected behavior:
/// - card 1's attempt is returned as never started, with the sentence of the order's reader, which names both shapes, and card 2's is started.
#[test]
fn an_order_of_another_shape_costs_its_claim_alone() {
    let odd = claim_with(1, |order| order["v"] = json!(2));

    let why = WhyUnstarted::Unreadable(
        "A work order of the shape 2 is not one that this program knows: it reads the shape 1."
            .to_owned(),
    );
    assert_eq!(
        beside_a_good_one(odd),
        unstarted(why, vec![Act::Started(claim(2))])
    );
}

/// An attempt is started from its work order until the order's last time, and never after.
///
/// Scenario: card 1's attempt is handed out twice, each time to a runner of its own: at the last time of its order, and a second after it.
///
/// Expected behavior:
/// - at the last time, it is started;
/// - a second after, it is returned as never started, since it is too late.
#[test]
fn an_attempt_is_started_until_its_orders_last_time_and_never_after() {
    let handed_after = |seconds: u32| {
        let program = ProgramOfAPool::new(runner().id);
        let launcher = LauncherInMemory::default();
        program.offer(claim(1));
        let outcome = runner().round(&program, &launcher, || last_time().plus_seconds(seconds));
        (outcome, returns(&program), launcher.acts())
    };

    assert_eq!(
        handed_after(0),
        (Outcome::default(), Vec::new(), vec![Act::Started(claim(1))])
    );
    assert_eq!(
        handed_after(1),
        unstarted(WhyUnstarted::TooLate, Vec::new())
    );
}

/// Whether an order's last time has passed is asked as its attempt is to be started, not before what came first was removed.
///
/// Scenario: a pool holds card 2's attempt, which is stopped, and card 1's is offered; the runner goes round at the last time of card 1's order, and to remove card 2's attempt takes a second.
///
/// Expected behavior:
/// - card 2's attempt is removed, and card 1's is returned as never started, since it is too late.
#[test]
fn the_time_is_asked_as_an_attempt_is_to_be_started() {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    program.offer(claim(2));
    let _ = runner().round(&program, &launcher, last_time);
    program.stop(attempt(2));
    program.offer(claim(1));

    let outcome = runner().round(&program, &launcher, || {
        let removed = launcher.acts().contains(&Act::Removed(attempt(2)));
        last_time().plus_seconds(u32::from(removed))
    });

    assert_eq!(
        (outcome, returns(&program), launcher.acts()),
        unstarted(
            WhyUnstarted::TooLate,
            vec![Act::Started(claim(2)), Act::Removed(attempt(2))]
        )
    );
}

/// The launcher is handed the work order as it came, with what the runner does not know.
///
/// Scenario: card 1's attempt is handed out with a work order that holds a field that this release does not know.
///
/// Expected behavior:
/// - it is started, from a work order that is, written again, the text that came.
#[test]
fn the_launcher_is_handed_the_order_as_it_came() {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    let newer = claim_with(1, |order| order["later"] = json!({"b": 1, "a": [2]}));
    let came = serde_json::to_string(&newer.work_order).unwrap();
    program.offer(newer);

    let _ = runner().round(&program, &launcher, last_time);

    let handed: Vec<String> = launcher
        .acts()
        .iter()
        .map(|act| match act {
            Act::Started(claim) => serde_json::to_string(&claim.work_order).unwrap(),
            Act::Removed(attempt) => panic!("{attempt:?}"),
        })
        .collect();
    assert!(came.ends_with(r#","later":{"b":1,"a":[2]}}"#), "{came}");
    assert_eq!(handed, [came]);
}
