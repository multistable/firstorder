// SPDX-License-Identifier: Apache-2.0
//! How long the launcher over a cluster waits for it, at the most, and a runner's whole round; and what it writes to the log: what a person is to know, once, each call that failed, and nothing that an attempt starts from.

use std::time::Duration;

use client::Server;
use firstorder_runner::suite::{End, Fault, PoolUnderTest as _};
use firstorder_runner::testing::{ClusterInMemory, ClusterPlay, ProgramOfAPool};
use firstorder_runner::{Held, Launcher, Outcome, ProgramOverHttp, Removed, Standing};
use serde_json::{Value, json};
use wire::Time;
use wire::flow::{AttemptRef, HandedClaim};

use super::admitted::Chart;
use super::suite::OverACluster;
use super::{JOBS, PODS, labels, running};
use crate::logged::written;
use crate::made::{attempt, claim, claim_with, last_time, runner};

/// How long a slow cluster takes to answer a call: a second less than the launcher waits for it.
const SLOW: Duration = Duration::from_secs(9);

/// The longest that a list waits for its cluster, as the crate's hub says.
const A_LIST: u64 = 20;
/// The longest that a start does.
const A_START: u64 = 55;
/// The longest that a removal does.
const A_REMOVAL: u64 = 35;
/// The longest that a runner's round does: a list, a minute of beginnings and the removal begun last, and another such minute and the start begun last.
const A_ROUND: u64 = A_LIST + 60 + A_REMOVAL + 60 + A_START;

/// The longest that a call of the program does.
const A_CALL: u64 = 45;
/// The longest way out of a runner that is told to end as a round begins: a list, a minute of beginnings with the return and the removal begun last, a `claim`, another such minute with the start begun last, and the `retire`.
const A_WAY_OUT: u64 = A_LIST + 60 + A_CALL + A_REMOVAL + A_CALL + 60 + A_START + A_CALL;

/// Returns a runner's clock that goes by the one of `pool`'s launcher, from an hour before the last time of the orders of these tests.
fn clock_of(pool: &OverACluster) -> impl Fn() -> Time {
    let before = pool.now();
    move || {
        let passed = pool.now().duration_since(before).as_secs();
        last_time()
            .minus_seconds(3_600)
            .plus_seconds(passed.try_into().unwrap())
    }
}

/// What the launcher is asked returns in time, however slow its cluster is, and whether it answers or not.
///
/// Scenario: a cluster takes nine seconds to answer each call. A pool is listed. Card 1's claim is started, where the first call for its Job is lost, and for its Secret too, the second call for the Secret is refused, and the Job does not go once it is asked to. Card 2's is started, where its Job is there already, and each first call is lost. And card 2's attempt is removed, where the call that removes its Job is lost, and its pod does not go.
///
/// Expected behavior:
/// - the list took no longer than 20 seconds, each start no longer than 55, and the removal no longer than 35;
/// - each took at least most of that, but for the second start, so that the bound is the one that holds.
#[test]
fn what_the_launcher_is_asked_returns_in_time() {
    let (answer, lose) = (ClusterPlay::Answer, ClusterPlay::LoseTheCall);
    let refuse = ClusterPlay::Refuse(403, "Forbidden");
    let pool = OverACluster::default();
    pool.launcher.start(&claim(2)).unwrap();
    pool.fail_at([1, 2].map(|card| Fault::Removing(attempt(card))).into());
    pool.cluster.answer_after(SLOW);

    let (listed, list) = pool.timed(Launcher::held);
    pool.cluster
        .play(vec![lose.clone(), answer.clone(), lose.clone(), refuse]);
    let (first, start) = pool.timed(|launcher| launcher.start(&claim(1)));
    pool.cluster.play(vec![
        lose.clone(),
        answer.clone(),
        answer.clone(),
        lose.clone(),
    ]);
    let (second, found) = pool.timed(|launcher| launcher.start(&claim(2)));
    pool.cluster.play(vec![answer.clone(), answer, lose]);
    let (removed, removal) = pool.timed(|launcher| launcher.remove(attempt(2)));

    assert!(listed.is_ok() && removed.is_err(), "{listed:?} {removed:?}");
    assert_eq!([first, second], [Ok(()), Ok(())]);
    for (took, longest) in [(list, A_LIST), (start, A_START), (removal, A_REMOVAL)] {
        let (longest, most) = (
            Duration::from_secs(longest),
            Duration::from_secs(longest - 5),
        );
        assert!(
            (most..=longest).contains(&took),
            "{took:?}, not {longest:?}"
        );
    }
    assert!(found <= Duration::from_secs(A_START), "{found:?}");
}

/// A whole round of a runner waits for its cluster for four minutes at the most, however much its pool holds and is handed, since it begins nothing more once a minute is over, before its `claim` and after it.
///
/// Scenario: a pool holds the attempts of cards 1 to 8. The sessions of cards 1 to 4 crash, those of cards 5 to 8 are stopped, and cards 9 to 12 are offered; no pod goes once it is asked to, and the cluster takes nine seconds to answer each call. The runner goes round.
///
/// Expected behavior:
/// - the round took no longer than 230 seconds by the launcher's clock, which is under four minutes, and longer than the two minutes in which it begins anything;
/// - it did not come to all that it was to do, so it is the two minutes that ended it: the claims of cards 9 and 10 were begun, once the four that were stopped had been waited for together, and those of cards 11 and 12 were not.
#[test]
fn a_round_waits_for_its_cluster_four_minutes_at_the_most() {
    let pool = OverACluster::default();
    let program = ProgramOfAPool::new(runner().id);
    for card in 1..=8 {
        program.offer(claim(card));
    }
    for _ in 0..2 {
        let outcome = runner().round(&program, &pool.launcher, last_time);
        assert_eq!(outcome, Outcome::default());
    }
    for card in 1..=4 {
        pool.end(attempt(card), End::Crashed);
    }
    for card in 5..=8 {
        program.stop(attempt(card));
        program.offer(claim(card + 4));
    }
    pool.fail_at((1..=8).map(|card| Fault::Removing(attempt(card))).collect());
    pool.cluster.answer_after(SLOW);
    let before = pool.now();

    let outcome = runner().round(&program, &pool.launcher, clock_of(&pool));

    let took = pool.now().duration_since(before).as_secs();
    assert!((120..=A_ROUND).contains(&took), "{took}");
    const { assert!(A_ROUND <= 240) };
    assert_eq!(outcome.halted, None);
    let begun = (9..=12).filter(|card| pool.started(attempt(*card)) > 0);
    assert_eq!(begun.collect::<Vec<_>>(), [9, 10]);
}

/// The chart gives a runner that is told to end longer than its longest way out, so that its cluster never kills it before it retired: until then its pool has an active runner that calls no more.
///
/// Scenario: the longest way out is counted from the waits that the tests above hold, and from the longest that a call of the program takes, as what makes it says; and the Deployment of the pool's runner is read in each rendered copy of the chart.
///
/// Expected behavior:
/// - a call of the program is given up after 45 seconds, which the count takes;
/// - each copy gives the runner's pod longer than the whole count to end.
#[test]
fn the_chart_gives_a_runner_longer_to_end_than_its_longest_way_out() {
    let token = "fo_pool_acme_made-up".to_owned();
    let server = Server::given(("http://127.0.0.1:1", "a test"), (token, "a test"));
    let program = ProgramOverHttp::new(server.unwrap(), runner().pool.id);
    assert_eq!(program.bound(), Some(Duration::from_secs(A_CALL)));

    for (values, chart) in Chart::each() {
        let pod = &chart.one("Deployment")["spec"]["template"]["spec"];
        let grace = pod["terminationGracePeriodSeconds"].as_u64();
        assert!(grace > Some(A_WAY_OUT), "{values}: {grace:?}");
    }
}

/// A roll-out of the chart's ends the pool's runner before it starts the next, so that no two of them register for one pool, each in the other's place, and so that one that is to end by the new rule of admission starts nothing beside the one that came by it.
///
/// Scenario: the Deployment of the pool's runner is read in each rendered copy of the chart.
///
/// Expected behavior:
/// - each has one runner, and the strategy by which a cluster ends the old pod before it makes the new one, and no other word of how it rolls out.
#[test]
fn a_roll_out_ends_the_pools_runner_before_it_starts_the_next() {
    for (values, chart) in Chart::each() {
        let runner = &chart.one("Deployment")["spec"];
        assert_eq!(runner["replicas"], json!(1), "{values}");
        assert_eq!(runner["strategy"], json!({"type": "Recreate"}), "{values}");
    }
}

/// However many attempts are stopped at once, a round waits for them once, so that what lasts of them holds back no claim of another card.
///
/// Scenario: a pool holds the attempts of cards 1 to 12, all of which are stopped; no pod goes once it is asked to, and the cluster takes nine seconds to answer each call. The twelve are removed together; and then a runner goes round, which is offered card 13's attempt.
///
/// Expected behavior:
/// - the twelve removals failed, and took no longer than the 35 seconds that one takes, and at least most of it;
/// - in the round, the twelve failed again, and the session of card 13's attempt began.
#[test]
fn twelve_removals_that_last_hold_back_no_claim_of_another_card() {
    let pool = OverACluster::default();
    let program = ProgramOfAPool::new(runner().id);
    let twelve: Vec<AttemptRef> = (1..=12).map(attempt).collect();
    for card in 1..=12 {
        program.offer(claim(card));
    }
    for _ in 0..2 {
        let outcome = runner().round(&program, &pool.launcher, last_time);
        assert_eq!(outcome, Outcome::default());
    }
    for stopped in &twelve {
        program.stop(*stopped);
    }
    program.offer(claim(13));
    pool.fail_at(twelve.iter().copied().map(Fault::Removing).collect());
    pool.cluster.answer_after(SLOW);

    let (removed, took) = pool.timed(|launcher| Ok(launcher.remove_all(&twelve, || true)));
    let outcome = runner().round(&program, &pool.launcher, clock_of(&pool));

    let Removed { gone, unremoved } = removed.unwrap();
    assert_eq!(gone, []);
    let failed: Vec<_> = unremoved.iter().map(|one| one.attempt).collect();
    assert_eq!(failed, twelve);
    let took = took.as_secs();
    assert!((A_REMOVAL - 5..=A_REMOVAL).contains(&took), "{took}");
    let failed: Vec<_> = outcome.unremoved.iter().map(|one| one.attempt).collect();
    assert_eq!(failed, twelve);
    assert_eq!(pool.started(attempt(13)), 1);
}

/// Returns the status of a pod that no machine took.
fn no_machine() -> Value {
    json!({"phase": "Pending", "conditions": [
        {"type": "PodScheduled", "status": "False", "message": "0/3 nodes: the cluster's own words"},
    ]})
}

/// Returns the log line of `pod`, which is of card 1's attempt, as `outcome` says, without its words.
fn told_of(outcome: &str, pod: &str) -> Value {
    json!({
        "level": "WARN", "event": "launcher.pod", "outcome": outcome,
        "card": attempt(1).card, "turn": "1", "attempt": "1", "pod": pod,
    })
}

/// Returns `lines` without the words of each, none of which are the cluster's own.
fn but_their_words(lines: &[Value]) -> Vec<Value> {
    let without = |line: &Value| {
        let mut line = line.clone();
        let words = line.as_object_mut().unwrap().remove("message").unwrap();
        assert!(!words.to_string().contains("own words"), "{words}");
        line
    };
    lines.iter().map(without).collect()
}

/// A person is told once of a pod that no machine took in ten minutes, once more where its Job is gone and nobody else ends it, and once of a Job that is no attempt's.
///
/// Scenario: a pool holds card 1's attempt, whose pod no machine takes, and a Job of another name with the pool's labels. It is listed at once, after nine minutes, after ten and after eleven. Then somebody removes the Job of the attempt, and leaves its pod; the pool is listed then, after ten minutes more and after eleven; and the other Job goes, is made again, and the pool is listed after each.
///
/// Expected behavior:
/// - the first list writes one line, which names the other Job;
/// - the third list writes one, with the attempt and its pod, as one that waits; the sixth one more, as one that is left;
/// - the last writes the other Job's again, since it is there anew;
/// - no other list writes any, each line is at `warn`, and none holds a word of what the cluster said of the pod.
#[test]
fn a_person_is_told_once_of_what_waits_and_of_what_is_no_attempts() {
    let pool = OverACluster::over(ClusterInMemory::default());
    pool.launcher.start(&claim(1)).unwrap();
    pool.cluster.show(attempt(1), json!({}), vec![no_machine()]);
    let other = format!("{JOBS}/nightly");
    let of_the_pool = json!({"firstorder-organisation": "acme", "firstorder-pool": "main"});
    let nightly = json!({"metadata": {"name": "nightly", "labels": of_the_pool}});
    pool.cluster.put(&other, nightly.clone());
    let lists = |after: u64| {
        pool.let_pass(Duration::from_mins(after));
        written(|| drop(pool.launcher.held()))
    };

    let waits = [0, 9, 1, 1].map(lists);
    let pod = json!({"metadata": {"name": "left", "labels": labels(1)}, "status": no_machine()});
    for path in pool.cluster.paths() {
        if path != other {
            pool.cluster.take(&path);
        }
    }
    pool.cluster.put(&format!("{PODS}/left"), pod);
    let left = [0, 10, 1].map(lists);
    pool.cluster.take(&other);
    let gone = lists(0);
    pool.cluster.put(&other, nightly);
    let anew = lists(0);

    let passed_over = json!({
        "level": "WARN", "event": "launcher.job", "outcome": "passed_over", "job": "nightly",
    });
    let pod = format!("{}-0", super::NAME);
    let waits = waits.each_ref().map(|lines| but_their_words(lines));
    let expected = [
        vec![passed_over.clone()],
        vec![],
        vec![told_of("untaken", &pod)],
        vec![],
    ];
    assert_eq!(waits, expected);
    let left = left.each_ref().map(|lines| but_their_words(lines));
    assert_eq!(left, [vec![], vec![told_of("left", "left")], vec![]]);
    assert_eq!(gone, Vec::<Value>::new());
    assert_eq!(but_their_words(&anew), [passed_over]);
}

/// A person is told once of a session that has not begun ten minutes after a machine took its pod, as where its Secret was never made, and no more once it begins: the list says of it that it runs all along.
///
/// Scenario: a pool holds card 1's attempt, whose pod no machine takes, and card 2's, which runs. It is listed at once, and after nine minutes. Then a machine takes card 1's pod, which waits there; the pool is listed then, after nine minutes, after ten and after eleven. Then card 1's session begins, and the pool is listed then, and after ten minutes more.
///
/// Expected behavior:
/// - the list ten minutes after the machine took the pod writes one line, at `warn`, with the attempt and its pod, and no word of what the cluster said;
/// - no other list writes any, and each says that both attempts run.
#[test]
fn a_person_is_told_once_of_a_session_that_does_not_begin() {
    let pool = OverACluster::over(ClusterInMemory::default());
    for card in [1, 2] {
        pool.launcher.start(&claim(card)).unwrap();
        pool.cluster.show(attempt(card), json!({}), vec![running()]);
    }
    let waiting =
        json!({"reason": "CreateContainerConfigError", "message": "the cluster's own words"});
    let taken = json!({
        "phase": "Pending",
        "conditions": [{"type": "PodScheduled", "status": "True"}],
        "containerStatuses": [{"name": "session", "state": {"waiting": waiting}}],
    });
    let both = [1, 2].map(|card| Held {
        attempt: attempt(card),
        standing: Standing::Runs,
    });
    let lists = |after: u64| {
        pool.let_pass(Duration::from_mins(after));
        written(|| {
            let mut held = pool.launcher.held().unwrap();
            held.sort_by_key(|one| one.attempt.card);
            assert_eq!(held, both, "after {after} more minutes");
        })
    };
    let shown = |status: Value, after: &[u64]| -> Vec<Vec<Value>> {
        pool.cluster.show(attempt(1), json!({}), vec![status]);
        let lines = after.iter().map(|after| lists(*after));
        lines.map(|lines| but_their_words(&lines)).collect()
    };

    let untaken = shown(no_machine(), &[0, 9]);
    let unbegun = shown(taken, &[0, 9, 1, 1]);
    let begun = shown(running(), &[0, 10]);

    let none = Vec::<Value>::new();
    let told = vec![told_of("unbegun", &format!("{}-0", super::NAME))];
    assert_eq!(untaken, [none.clone(), none.clone()]);
    assert_eq!(unbegun, [none.clone(), none.clone(), told, none.clone()]);
    assert_eq!(begun, [none.clone(), none]);
}

/// A person is told once of a Job that has had no pod for ten minutes, as where the cluster may make it none, and never of one that is over, whose pod may be long gone.
///
/// Scenario: a pool holds card 1's attempt, whose Job gets no pod, and card 2's, whose Job has none and completed. It is listed at once, and after nine minutes, ten and eleven.
///
/// Expected behavior:
/// - the list after ten minutes writes one line, at `warn`, with card 1's attempt and its Job;
/// - no other list writes any.
#[test]
fn a_person_is_told_once_of_a_job_that_has_no_pod() {
    let pool = OverACluster::over(ClusterInMemory::default());
    for card in [1, 2] {
        pool.launcher.start(&claim(card)).unwrap();
    }
    let completed = json!({"conditions": [{"type": "Complete", "status": "True"}]});
    pool.cluster.show(attempt(2), completed, Vec::new());

    let lines = [0, 9, 1, 1].map(|after| {
        pool.let_pass(Duration::from_mins(after));
        but_their_words(&written(|| drop(pool.launcher.held())))
    });

    let podless = json!({
        "level": "WARN", "event": "launcher.pod", "outcome": "podless",
        "card": attempt(1).card, "turn": "1", "attempt": "1", "job": super::NAME,
    });
    assert_eq!(lines, [vec![], vec![], vec![podless], vec![]]);
}

/// Each call of the cluster that failed is one line, which names the call, with a code and no word of the cluster's; and nothing that an attempt starts from is in a line, or in what the launcher says of a failure: no token, no order and no signature.
///
/// Scenario: an attempt is started and removed, each time with calls that a cluster refuses in words that repeat what the attempt starts from, or does not answer: the call for its Job, for its Secret, the one that reads the Job, the list and the removal. And its claim is started without the order that was signed.
///
/// Expected behavior:
/// - each of the five calls that failed has its lines, each with the status, or with `away`;
/// - no line holds the attempt's token, a word of its order, its signature, or what the cluster said; and no failure of a start holds one of the first three.
#[test]
fn no_line_and_no_failure_holds_what_an_attempt_starts_from() {
    const TOKEN: &str = "fo_attempt_acme_never-told";
    const OPENING: &str = "Words of the order alone.";
    const SAID: &str = r#"{"kind": "Status", "apiVersion": "v1", "metadata": {}, "status": "Failure", "code": 422, "reason": "Invalid", "message": "fo_attempt_acme_never-told Words of the order alone."}"#;
    let claim = HandedClaim {
        attempt_token: TOKEN.to_owned().try_into().unwrap(),
        ..claim_with(1, |order| order["opening"] = json!(OPENING))
    };
    let (answer, lose) = (ClusterPlay::Answer, ClusterPlay::LoseTheCall);
    let refuse = ClusterPlay::Page(422, SAID);
    let pool = OverACluster::default();
    let mut said = Vec::new();
    let mut heard = Vec::new();

    let lines = written(|| {
        pool.cluster
            .play(vec![lose.clone(), refuse.clone(), refuse.clone()]);
        heard.push(pool.launcher.start(&claim).is_ok());
        pool.cluster
            .play(vec![answer.clone(), lose.clone(), refuse.clone()]);
        said.push(format!("{:?}", pool.launcher.start(&claim)));
        let unsigned = HandedClaim {
            signed_order: None,
            ..claim.clone()
        };
        said.push(format!("{:?}", pool.launcher.start(&unsigned)));
        pool.launcher.start(&claim).unwrap();
        pool.cluster.play(vec![refuse.clone()]);
        heard.push(pool.launcher.held().is_err());
        pool.cluster.play(vec![answer.clone(), answer, refuse]);
        heard.push(pool.launcher.remove(attempt(1)).is_err());
    });

    assert_eq!(heard, [true; 3]);

    let calls: Vec<_> = lines
        .iter()
        .map(|line| {
            assert_eq!(line["event"], "launcher.call", "{line}");
            [&line["call"], &line["code"]].map(|word| word.as_str().unwrap())
        })
        .collect();
    assert_eq!(
        calls,
        [
            ["make_job", "away"],
            ["make_job", "422"],
            ["read_job", "422"],
            ["make_secret", "away"],
            ["make_secret", "422"],
            ["list", "422"],
            ["remove_job", "422"],
        ]
    );
    let signature = "A".repeat(86);
    let lines: Vec<_> = lines.iter().map(Value::to_string).collect();
    for text in &lines {
        for held in [TOKEN, OPENING, &signature, "Invalid"] {
            assert!(!text.contains(held), "{text}");
        }
    }
    // The second start, whose Secret was refused, and the one with no signed order.
    for text in &said {
        assert!(text.starts_with("Err"), "{text}");
        for held in [TOKEN, OPENING, &signature] {
            assert!(!text.contains(held), "{text}");
        }
    }
}
