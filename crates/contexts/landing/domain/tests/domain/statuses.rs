// SPDX-License-Identifier: Apache-2.0
//! Laws 1 to 3: what of the forge's report keeps an open pull from merging, and who acts on each.

use firstorder_landing_domain::{Status, WhoActs, statuses};
use serde_json::{Value, json};
use wire::landing::OpenPull;
use wire::object::RepositorySpec;

use crate::fixtures::{bot, open, person, repository, status};

/// Returns a run of `ci-ok` in `state`, finished at second `second` of noon on 19 December 2026, or with no time where `second` is `None`.
fn run(state: &str, second: Option<u32>) -> Value {
    match second {
        Some(second) => {
            json!({"name": "ci-ok", "state": state, "at": format!("2026-12-19T12:00:{second:02}Z")})
        }
        None => json!({"name": "ci-ok", "state": state}),
    }
}

/// Returns what keeps `pull` in `repository`, whose entry says what it requires.
fn keeping(pull: &OpenPull, repository: &RepositorySpec) -> Vec<Status> {
    statuses(
        pull,
        repository.required.as_deref().unwrap(),
        repository.merges(),
    )
}

/// Returns what keeps a pull whose runs are `runs` in the repository that requires `ci-ok` and merges directly.
fn kept(runs: &[Value]) -> Vec<Status> {
    keeping(&open(&json!({"statuses": runs})), &repository(&json!({})))
}

/// The status `ci-ok`, waiting.
fn waiting() -> Vec<Status> {
    vec![Status::Waiting(status("ci-ok"))]
}

/// The status `ci-ok`, failed.
fn failed() -> Vec<Status> {
    vec![Status::Failed(status("ci-ok"))]
}

/// A required named status waits, and nobody acts, until each of its runs has reported in a state that the program knows.
///
/// Scenario: `ci-ok` is required, and the pull's runs are none; one that passed beside one pending; one that failed beside one pending; and one in the state `stale`, which the program does not know, beside one that passed.
///
/// Expected behavior:
/// - each keeps the pull as `ci-ok` waiting, and nobody acts on it.
#[test]
fn a_required_status_waits_until_each_run_has_reported() {
    let cases = [
        vec![],
        vec![run("passed", Some(1)), run("pending", None)],
        vec![run("failed", Some(1)), run("pending", None)],
        vec![run("stale", Some(1)), run("passed", Some(2))],
    ];

    for runs in cases {
        assert_eq!(kept(&runs), waiting(), "{runs:?}");
    }
    assert_eq!(waiting()[0].acts(), WhoActs::Nobody);
}

/// The latest run that ran, passed or failed, decides a required named status; a run with no time counts as the earliest, and of two that finished at one time, the failed one.
///
/// Scenario: `ci-ok` is required, and its runs are one failed and then one passed later; one passed and then one failed later, in the read's reverse order; one failed with no time and one passed; one passed with no time and one failed; and one passed and one failed at the same second, in each order of the read.
///
/// Expected behavior:
/// - the first and the third pass, and keep nothing;
/// - the second, the fourth and both ties keep the pull as `ci-ok` failed, which its author acts on.
#[test]
fn the_latest_run_that_ran_decides_a_required_status() {
    let passes = [
        vec![run("failed", Some(1)), run("passed", Some(2))],
        vec![run("failed", None), run("passed", Some(1))],
    ];
    let fails = [
        vec![run("failed", Some(2)), run("passed", Some(1))],
        vec![run("passed", None), run("failed", Some(1))],
        vec![run("passed", Some(1)), run("failed", Some(1))],
        vec![run("failed", Some(1)), run("passed", Some(1))],
    ];

    for runs in passes {
        assert_eq!(kept(&runs), [], "{runs:?}");
    }
    for runs in fails {
        assert_eq!(kept(&runs), failed(), "{runs:?}");
    }
    assert_eq!(failed()[0].acts(), WhoActs::Author);
}

/// A required named status none of whose runs ran passes where every run was skipped, and fails where one was cancelled; a run that ran decides over both.
///
/// Scenario: `ci-ok` is required, and its runs are one skipped; two skipped; one cancelled; one skipped and one cancelled; one cancelled and then one passed; and one passed and then one cancelled.
///
/// Expected behavior:
/// - the skipped runs alone pass, and keep nothing;
/// - a cancelled run with no run that ran keeps the pull as `ci-ok` failed;
/// - the passed run decides over the cancelled one, before it or after it, and keeps nothing.
#[test]
fn a_required_status_that_only_skipped_passes_and_one_cancelled_fails() {
    assert_eq!(kept(&[run("skipped", Some(1))]), []);
    assert_eq!(
        kept(&[run("skipped", Some(1)), run("skipped", Some(2))]),
        []
    );
    assert_eq!(kept(&[run("cancelled", Some(1))]), failed());
    assert_eq!(
        kept(&[run("skipped", Some(1)), run("cancelled", Some(2))]),
        failed()
    );
    assert_eq!(
        kept(&[run("cancelled", Some(1)), run("passed", Some(2))]),
        []
    );
    assert_eq!(
        kept(&[run("passed", Some(1)), run("cancelled", Some(2))]),
        []
    );
}

/// A named status that the repository does not require keeps nothing, and a name required twice counts once.
///
/// Scenario: the repository requires `ci-ok` twice; the pull's `ci-ok` passed, and its `lint` failed and its `docs` is pending.
///
/// Expected behavior:
/// - nothing keeps the pull;
/// - with `ci-ok` pending instead, it is kept once, as `ci-ok` waiting.
#[test]
fn a_status_that_the_repository_does_not_require_keeps_nothing() {
    let twice = repository(&json!({"required": ["ci-ok", "ci-ok"]}));
    let others = [
        json!({"name": "lint", "state": "failed", "at": "2026-12-19T12:00:00Z"}),
        json!({"name": "docs", "state": "pending"}),
    ];
    let with = |ci: Value| {
        let runs: Vec<Value> = others.iter().cloned().chain([ci]).collect();
        keeping(&open(&json!({"statuses": runs})), &twice)
    };

    assert_eq!(with(run("passed", Some(1))), []);
    assert_eq!(with(run("pending", None)), waiting());
}

/// A required named status is looked for by its name as it is written, so that a run named with other capitals is another status's.
///
/// Scenario: `ci-ok` is required, and the pull's one run passed under the name `CI-OK`.
///
/// Expected behavior:
/// - the pull is kept as `ci-ok` waiting, since no run of that name has reported.
#[test]
fn a_run_named_with_other_capitals_is_not_the_required_status() {
    let capitals = json!({"name": "CI-OK", "state": "passed", "at": "2026-12-19T12:00:01Z"});

    assert_eq!(kept(&[capitals]), waiting());
}

/// A conflict keeps an open pull, and so does being more than 20 commits behind where the repository merges directly; a queue, which tests the pull on the latest base, takes it however far behind.
///
/// Scenario: a pull whose required `ci-ok` passed is 20 behind, then 21 behind, then 21 behind and in conflict, in a repository that merges directly; then 50 behind and in conflict, and as far behind as a read can say, in one that merges through a queue.
///
/// Expected behavior:
/// - 20 behind keeps nothing, and 21 keeps it as 21 behind, which its author acts on;
/// - the conflict keeps it before being behind, and its author acts on it;
/// - through the queue, only the conflict keeps it, and being behind keeps nothing however far.
#[test]
fn a_conflict_and_a_pull_far_behind_keep_it_where_no_queue_tests_it() {
    let pull = |behind: u32, conflict: bool| {
        open(&json!({
            "behind": behind,
            "conflict": conflict,
            "statuses": [run("passed", Some(1))],
        }))
    };
    let direct = repository(&json!({}));
    let queue = repository(&json!({"merge": "queue"}));

    assert_eq!(keeping(&pull(20, false), &direct), []);
    assert_eq!(keeping(&pull(21, false), &direct), [Status::Behind(21)]);
    assert_eq!(
        keeping(&pull(21, true), &direct),
        [Status::Conflict, Status::Behind(21)]
    );
    assert_eq!(keeping(&pull(50, true), &queue), [Status::Conflict]);
    assert_eq!(keeping(&pull(u32::MAX, false), &queue), []);
    assert_eq!(Status::Behind(21).acts(), WhoActs::Author);
    assert_eq!(Status::Conflict.acts(), WhoActs::Author);
}

/// Each open thread keeps the pull, once for each thread, and its opener acts on it, a bot's thread as a person's.
///
/// Scenario: a pull whose required `ci-ok` passed has two threads that `ada` opened and one that the bot `reviewer` opened.
///
/// Expected behavior:
/// - it is kept by three threads, in the read's order, each its opener's to act on.
#[test]
fn each_open_thread_keeps_the_pull_for_its_opener() {
    let pull = open(&json!({
        "statuses": [run("passed", Some(1))],
        "threads": [{"by": {"person": "ada"}}, {"by": {"bot": "reviewer"}}, {"by": {"person": "ada"}}],
    }));

    let kept = keeping(&pull, &repository(&json!({})));

    assert_eq!(
        kept,
        [
            Status::Thread(person("ada")),
            Status::Thread(bot("reviewer")),
            Status::Thread(person("ada")),
        ]
    );
    assert!(kept.iter().all(|status| status.acts() == WhoActs::Opener));
}

/// The statuses that keep a pull come in one order: the required named statuses as the repository lists them, the conflict, being behind, the threads, and the requests for changes.
///
/// Scenario: the repository requires `lint` and then `ci-ok`, and merges directly; the pull's `ci-ok` failed and its `lint` has not reported; it conflicts, is 30 behind, has a thread by `grace`, and `ada` asked for changes.
///
/// Expected behavior:
/// - it is kept by `lint` waiting, `ci-ok` failed, the conflict, 30 behind, `grace`'s thread and `ada`'s request, in that order;
/// - nobody acts on the first; the author on the second, third, fourth and last; the opener on the thread.
#[test]
fn the_statuses_come_in_their_order_and_each_says_who_acts() {
    let pull = open(&json!({
        "statuses": [run("failed", Some(1))],
        "conflict": true,
        "behind": 30,
        "threads": [{"by": {"person": "grace"}}],
        "reviews": [{"by": {"person": "ada"}, "said": "changes_asked"}],
    }));

    let kept = keeping(&pull, &repository(&json!({"required": ["lint", "ci-ok"]})));

    assert_eq!(
        kept,
        [
            Status::Waiting(status("lint")),
            Status::Failed(status("ci-ok")),
            Status::Conflict,
            Status::Behind(30),
            Status::Thread(person("grace")),
            Status::ChangesAsked(person("ada")),
        ]
    );
    assert_eq!(
        kept.iter().map(Status::acts).collect::<Vec<_>>(),
        [
            WhoActs::Nobody,
            WhoActs::Author,
            WhoActs::Author,
            WhoActs::Author,
            WhoActs::Opener,
            WhoActs::Author,
        ]
    );
}

/// Returns the requests for changes that keep a pull whose required `ci-ok` passed and whose reviews, oldest first, are `reviews`.
fn asked(reviews: &[Value]) -> Vec<Status> {
    keeping(
        &open(&json!({"statuses": [run("passed", Some(1))], "reviews": reviews})),
        &repository(&json!({})),
    )
}

/// A person's request for changes stands while it is their last review, and comes in the order of each reviewer's first review; a bot's keeps nothing.
///
/// Scenario: `ada` asks for changes; then `grace` asks for changes, `ada` asks again and `grace` approves; then the bot `reviewer` asks for changes; then `grace` approves and `ada` and `linus` ask for changes; then `linus`, `ada` and `linus` again ask; then `ada`, `linus` and `ada` again.
///
/// Expected behavior:
/// - `ada`'s request keeps the pull, for its author;
/// - `grace`'s approval takes hers back, and `ada`'s stands, once;
/// - the bot's keeps nothing;
/// - the requests stand in the order of each reviewer's first review: `ada` then `linus`; `linus` then `ada`; and `ada` then `linus`, though `linus` asked last but one.
#[test]
fn a_persons_last_request_for_changes_stands_until_they_approve() {
    let review = |by: &str, said: &str| json!({"by": {"person": by}, "said": said});

    let ada = asked(&[review("ada", "changes_asked")]);

    assert_eq!(ada, [Status::ChangesAsked(person("ada"))]);
    assert_eq!(ada[0].acts(), WhoActs::Author);
    assert_eq!(
        asked(&[
            review("grace", "changes_asked"),
            review("ada", "changes_asked"),
            review("ada", "changes_asked"),
            review("grace", "approved"),
        ]),
        [Status::ChangesAsked(person("ada"))]
    );
    assert_eq!(
        asked(&[json!({"by": {"bot": "reviewer"}, "said": "changes_asked"})]),
        []
    );
    assert_eq!(
        asked(&[
            review("grace", "approved"),
            review("ada", "changes_asked"),
            review("linus", "changes_asked"),
        ]),
        [
            Status::ChangesAsked(person("ada")),
            Status::ChangesAsked(person("linus")),
        ]
    );
    assert_eq!(
        asked(&[
            review("linus", "changes_asked"),
            review("ada", "changes_asked"),
            review("linus", "changes_asked"),
        ]),
        [
            Status::ChangesAsked(person("linus")),
            Status::ChangesAsked(person("ada")),
        ]
    );
    assert_eq!(
        asked(&[
            review("ada", "changes_asked"),
            review("linus", "changes_asked"),
            review("ada", "changes_asked"),
        ]),
        [
            Status::ChangesAsked(person("ada")),
            Status::ChangesAsked(person("linus")),
        ]
    );
}

/// A dismissal takes back an approval by anyone, and a request for changes only where a person with the right to write made it.
///
/// Scenario: `ada` asks for changes, and her request is dismissed by a person who may write; by a person who may only read; by a person from outside; by a bot that may write; and by a dismissal whose maker the forge did not say. Then `ada` asks for changes, approves, and her approval is dismissed by `grace`, from outside, and then by the bot `tidy`. Then `ada` approves, and her approval is dismissed by a dismissal whose maker and matter the forge did not say.
///
/// Expected behavior:
/// - the person who may write takes the request back, and nothing keeps the pull;
/// - each other dismissal of the request leaves `ada`'s request standing;
/// - each dismissed approval leaves no request;
/// - the unsaid dismissal of the approval counts as a request for changes by `ada` that stands.
#[test]
fn a_dismissal_takes_a_request_back_only_by_a_person_who_may_write() {
    let asks = json!({"by": {"person": "ada"}, "said": "changes_asked"});
    let dismissed = |was: &str, by: Value, rights: &str| {
        json!({
            "by": {"person": "ada"},
            "said": "dismissed",
            "dismissal": {"was": was, "by": by, "rights": rights},
        })
    };
    let grace = json!({"person": "grace"});
    let standing = [Status::ChangesAsked(person("ada"))];

    assert_eq!(
        asked(&[
            asks.clone(),
            dismissed("changes_asked", grace.clone(), "write")
        ]),
        []
    );
    for (by, rights) in [
        (grace.clone(), "read"),
        (grace.clone(), "outside"),
        (json!({"bot": "tidy"}), "write"),
    ] {
        assert_eq!(
            asked(&[asks.clone(), dismissed("changes_asked", by, rights)]),
            standing,
            "{rights}"
        );
    }
    assert_eq!(
        asked(&[
            asks.clone(),
            json!({"by": {"person": "ada"}, "said": "dismissed"})
        ]),
        standing
    );
    for by in [grace, json!({"bot": "tidy"})] {
        assert_eq!(
            asked(&[
                asks.clone(),
                json!({"by": {"person": "ada"}, "said": "approved"}),
                dismissed("approved", by.clone(), "outside"),
            ]),
            [],
            "{by}"
        );
    }
    assert_eq!(
        asked(&[
            json!({"by": {"person": "ada"}, "said": "approved"}),
            json!({"by": {"person": "ada"}, "said": "dismissed"}),
        ]),
        standing
    );
}
