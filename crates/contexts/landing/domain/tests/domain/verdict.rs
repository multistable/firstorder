// SPDX-License-Identifier: Apache-2.0
//! Laws 7 to 10: the verdict on a change, which may merge one pull of the program's at its latest commit, waits on what keeps it, or ended; the statuses that tags require of a repository's pull; the named statuses that failed and that nothing requires; and a verdict that the reads' order never changes.

use firstorder_landing_domain::{
    Apply, Change, Ended, Flaw, Kept, Pulls, Status, Unrequired, Verdict, WAITS_AT_MOST_SECONDS,
    WhoActs, verdict,
};
use proptest::prelude::*;
use serde_json::{Value, json};
use wire::Time;
use wire::landing::{Commit, Login, PullRead, PullRef};
use wire::policy::Repositories;

use crate::fixtures::{
    COMMIT, Given, HOUR, PLAIN, PROGRAM, judge, number, pull, read, status, table,
};

/// The repository that lands first.
const CORE: &str = "multistable/firstorder";

/// The repository that lands second.
const SITE: &str = "multistable/site";

/// Returns the table that names [`CORE`] and then [`SITE`], each requiring `ci-ok` and merging directly.
fn both() -> Repositories {
    table(&json!([
        {"name": CORE, "required": ["ci-ok"], "merge": "direct"},
        {"name": SITE, "required": ["ci-ok"], "merge": "direct"},
    ]))
}

/// Returns a run of `name` in `state`, finished at eight o'clock.
fn run(name: &str, state: &str) -> Value {
    json!({"name": name, "state": state, "at": "2026-12-20T08:00:00Z"})
}

/// Returns open pull `at` of `repository`, with `runs`, changed by `changes`.
fn open(repository: &str, at: u32, runs: &[Value], changes: &Value) -> PullRead {
    let mut whole = json!({"statuses": runs});
    for (key, value) in changes.as_object().unwrap() {
        whole[key] = value.clone();
    }
    pull(repository, at, "open", &whole)
}

/// Returns open pull `at` of `repository`, whose `ci-ok` passed, and nothing else.
fn passed(repository: &str, at: u32) -> PullRead {
    open(repository, at, &[run("ci-ok", "passed")], &json!({}))
}

/// Returns the verdict that may merge pull `at` of `repository`, at [`COMMIT`], naming `unrequired`.
fn may_merge(repository: &str, at: u32, unrequired: Vec<Unrequired>) -> Verdict {
    Verdict::MayMerge {
        pull: number(repository, at),
        commit: COMMIT.parse::<Commit>().unwrap(),
        unrequired,
    }
}

/// Returns the verdict that waits on `kept`, naming no status.
fn waits(kept: Vec<Kept>) -> Verdict {
    Verdict::Waits {
        kept,
        unrequired: Vec::new(),
    }
}

/// Returns the status `kept` of pull `at` of `repository`.
fn kept(repository: &str, at: u32, kept: Status) -> Kept {
    Kept::Status {
        pull: number(repository, at),
        status: kept,
    }
}

/// Returns the check `name`.
fn check(name: &str) -> Kept {
    Kept::Check(name.parse().unwrap())
}

/// A change with a flaw waits on its flaws alone: neither its pulls' statuses nor the checks that hold up `merge` are said, and it has not ended merged though each of its pulls that was read merged; a failed status that nothing requires is still named.
///
/// Scenario: `multistable/firstorder`'s pull passed, `multistable/site`'s is a draft whose `ci-ok` and `lint` failed, and the board gives the check `signoff`; then `multistable/firstorder`'s pull 1 and `multistable/site`'s pull 2 merged, and the read did not reach `multistable/site`'s pull 3.
///
/// Expected behavior:
/// - the first waits on the draft alone, and names `lint`;
/// - the second waits on pull 3, unread.
#[test]
fn a_flawed_change_waits_on_its_flaws_alone() {
    let draft = open(
        SITE,
        2,
        &[run("ci-ok", "failed"), run("lint", "failed")],
        &json!({"draft": true}),
    );
    let given = Given {
        checks: &["signoff"],
        ..PLAIN
    };
    let merged = Change {
        pulls: Pulls::new(
            vec![
                pull(CORE, 1, "merged", &json!({})),
                pull(SITE, 2, "merged", &json!({})),
            ],
            vec![number(SITE, 3)],
        )
        .unwrap(),
        require: Vec::new(),
        checks: Vec::new(),
    };
    let began: Time = read(json!("2026-12-20T09:00:00Z"));
    let program: Login = PROGRAM.parse().unwrap();

    assert_eq!(
        judge(&[passed(CORE, 1), draft], &both(), &given),
        Verdict::Waits {
            kept: vec![Kept::Flaw(Flaw::Draft(number(SITE, 2)))],
            unrequired: vec![Unrequired {
                pull: number(SITE, 2),
                status: status("lint"),
            }],
        }
    );
    assert_eq!(
        verdict(&merged, &both(), &program, began, began.plus_seconds(HOUR)),
        waits(vec![Kept::Flaw(Flaw::Unread(number(SITE, 3)))])
    );
}

/// A pull closed without merging is judged by its repository, before and after a merge: beside another pull of its repository that is open or merged it is nothing, and the change ends merged; alone in its repository it is a flaw, a person's, and nothing of a later repository merges.
///
/// Scenario: in `multistable/firstorder`, pull 1 closed and pull 2 open, passed; then pull 2 merged. Then `multistable/firstorder`'s pull 1 closed, alone in its repository, beside `multistable/site`'s pull 2 open, passed; then pull 2 merged. Then pull 1 closed, the change's only pull.
///
/// Expected behavior:
/// - the first may merge pull 2, and the second ended merged;
/// - the third and the fourth wait on pull 1, closed, which a person acts on;
/// - the last waits on pull 1, closed, and not on there being no pull.
#[test]
fn a_closed_pull_is_judged_by_its_repository_before_and_after_a_merge() {
    let closed = || pull(CORE, 1, "closed", &json!({}));
    let flawed = waits(vec![Kept::Flaw(Flaw::Closed(number(CORE, 1)))]);

    assert_eq!(
        judge(&[closed(), passed(CORE, 2)], &both(), &PLAIN),
        may_merge(CORE, 2, Vec::new())
    );
    assert_eq!(
        judge(
            &[closed(), pull(CORE, 2, "merged", &json!({}))],
            &both(),
            &PLAIN
        ),
        Verdict::Ended {
            ended: Ended::Merged,
            unrequired: Vec::new(),
        }
    );
    assert_eq!(judge(&[closed(), passed(SITE, 2)], &both(), &PLAIN), flawed);
    assert_eq!(
        judge(
            &[closed(), pull(SITE, 2, "merged", &json!({}))],
            &both(),
            &PLAIN
        ),
        flawed
    );
    assert_eq!(judge(&[closed()], &both(), &PLAIN), flawed);
    assert_eq!(
        Kept::Flaw(Flaw::Closed(number(CORE, 1))).acts(),
        Some(WhoActs::Person)
    );
}

/// A change may merge the open pull of its first repository not landed, at the latest commit that was read, where nothing keeps it.
///
/// Scenario: `multistable/firstorder`'s pull passed, at a commit of its own; `multistable/site`'s passed too.
///
/// Expected behavior:
/// - the change may merge `multistable/firstorder`'s pull, at that commit.
#[test]
fn a_change_may_merge_its_first_pull_at_the_commit_that_was_read() {
    let commit = "0123456789abcdef0123456789abcdef01234567";
    let core = open(
        CORE,
        1,
        &[run("ci-ok", "passed")],
        &json!({"commit": commit}),
    );

    assert_eq!(
        judge(&[core, passed(SITE, 2)], &both(), &PLAIN),
        Verdict::MayMerge {
            pull: number(CORE, 1),
            commit: commit.parse().unwrap(),
            unrequired: Vec::new(),
        }
    );
}

/// The program never merges a pull that a person opened: where it is the first repository's, the change waits for a person to merge it, after whatever else keeps it.
///
/// Scenario: `multistable/firstorder`'s pull, opened by the person `ada`, passed; then its `ci-ok` failed.
///
/// Expected behavior:
/// - the first waits on a person's merge, which a person acts on;
/// - the second waits on the failed `ci-ok`, then on a person's merge.
#[test]
fn the_program_never_merges_a_persons_pull() {
    let ada = json!({"author": {"person": "ada"}});
    let person = Kept::PersonMerges(number(CORE, 1));

    assert_eq!(
        judge(
            &[open(CORE, 1, &[run("ci-ok", "passed")], &ada)],
            &both(),
            &PLAIN
        ),
        waits(vec![person.clone()])
    );
    assert_eq!(person.acts(), Some(WhoActs::Person));
    assert_eq!(
        judge(
            &[open(CORE, 1, &[run("ci-ok", "failed")], &ada)],
            &both(),
            &PLAIN
        ),
        waits(vec![kept(CORE, 1, Status::Failed(status("ci-ok"))), person])
    );
}

/// Each check that the board gives as holding up `merge` keeps the change, in the board's order, after what keeps its first repository, whether or not anyone has set it; the board says who acts on it.
///
/// Scenario: `multistable/firstorder`'s pull passed, and the board gives `signoff` and then `design`, which a tag requires before `merge` and nobody has set; then the pull's `ci-ok` failed, with the same checks; then, under a table whose first repository is applied by the statuses that begin `apply/`, a merge there whose apply has not reported, with the same checks; then the board gives none.
///
/// Expected behavior:
/// - the first waits on `signoff` and then `design`, neither saying who acts;
/// - the second waits on the failed `ci-ok`, then on both checks;
/// - the third waits on the apply, then on both checks;
/// - the last may merge.
#[test]
fn each_check_that_holds_up_merge_keeps_the_change_after_its_first_repository() {
    let given = Given {
        checks: &["signoff", "design"],
        ..PLAIN
    };
    let failed = open(CORE, 1, &[run("ci-ok", "failed")], &json!({}));
    let applied = table(&json!([
        {"name": SITE, "required": [], "merge": "direct", "applied_by": "apply/"},
        {"name": CORE, "required": ["ci-ok"], "merge": "direct"},
    ]));

    assert_eq!(
        judge(&[passed(CORE, 1)], &both(), &given),
        waits(vec![check("signoff"), check("design")])
    );
    assert_eq!(check("design").acts(), None);
    assert_eq!(
        judge(&[failed], &both(), &given),
        waits(vec![
            kept(CORE, 1, Status::Failed(status("ci-ok"))),
            check("signoff"),
            check("design"),
        ])
    );
    assert_eq!(
        judge(
            &[pull(SITE, 7, "merged", &json!({})), passed(CORE, 1)],
            &applied,
            &given
        ),
        waits(vec![
            Kept::Apply {
                pull: number(SITE, 7),
                apply: Apply::Unreported("apply/".parse().unwrap()),
            },
            check("signoff"),
            check("design"),
        ])
    );
    assert_eq!(
        judge(&[passed(CORE, 1)], &both(), &PLAIN),
        may_merge(CORE, 1, Vec::new())
    );
}

/// A change's landing ended merged once each of its repositories landed, whatever checks the board still gives.
///
/// Scenario: `multistable/firstorder`'s and `multistable/site`'s pulls merged, and the board gives `signoff`.
///
/// Expected behavior:
/// - the landing ended merged.
#[test]
fn a_change_ends_merged_once_each_of_its_repositories_landed() {
    let given = Given {
        checks: &["signoff"],
        ..PLAIN
    };
    let reads = [
        pull(CORE, 1, "merged", &json!({})),
        pull(SITE, 2, "merged", &json!({})),
    ];

    assert_eq!(
        judge(&reads, &both(), &given),
        Verdict::Ended {
            ended: Ended::Merged,
            unrequired: Vec::new(),
        }
    );
}

/// A change that waits runs out of time once three days passed since its landing began, with what it still waited on, the checks among them, and still names the failed statuses that nothing requires; a change with a flaw runs out of time as well; a change that may merge never does.
///
/// Scenario: `multistable/firstorder`'s pull, whose `ci-ok` and `lint` failed, with the board's check `signoff`, is judged a second short of three days in, and at three days; then the same pull as a draft, at three days; then one that passed, with no check, at four days.
///
/// Expected behavior:
/// - a second short, it waits on the failed `ci-ok` and on `signoff`, and names `lint`;
/// - at three days, its landing ended out of time, with the failed `ci-ok` and `signoff`, and names `lint`;
/// - the draft's ended out of time, with the draft, and names `lint`;
/// - the one that passed, with no check, may merge.
#[test]
fn a_change_that_waits_three_days_runs_out_of_time() {
    let failed = |changes: &Value| {
        open(
            CORE,
            1,
            &[run("ci-ok", "failed"), run("lint", "failed")],
            changes,
        )
    };
    let at = |waited: u32| Given {
        checks: &["signoff"],
        waited,
        ..PLAIN
    };
    let still = vec![
        kept(CORE, 1, Status::Failed(status("ci-ok"))),
        check("signoff"),
    ];
    let lint = vec![Unrequired {
        pull: number(CORE, 1),
        status: status("lint"),
    }];
    let out = |kept: Vec<Kept>| Verdict::Ended {
        ended: Ended::OutOfTime(kept),
        unrequired: lint.clone(),
    };

    assert_eq!(
        judge(
            &[failed(&json!({}))],
            &both(),
            &at(WAITS_AT_MOST_SECONDS - 1)
        ),
        Verdict::Waits {
            kept: still.clone(),
            unrequired: lint.clone(),
        }
    );
    assert_eq!(
        judge(&[failed(&json!({}))], &both(), &at(WAITS_AT_MOST_SECONDS)),
        out(still)
    );
    assert_eq!(
        judge(
            &[failed(&json!({"draft": true}))],
            &both(),
            &at(WAITS_AT_MOST_SECONDS)
        ),
        out(vec![Kept::Flaw(Flaw::Draft(number(CORE, 1)))])
    );
    assert_eq!(
        judge(
            &[passed(CORE, 1)],
            &both(),
            &Given {
                waited: 4 * 24 * 60 * 60,
                ..PLAIN
            }
        ),
        may_merge(CORE, 1, Vec::new())
    );
}

/// A status that a tag in effect requires before `merge` is owed by the pull of the repository that it names, after that repository's own and once; a requirement of a repository with no pull in the change, of none, before another stage, or of a check owes nothing here.
///
/// Scenario: the tags require `design` of `multistable/firstorder`, `ci-ok` of it again, `visual` of `multistable/site`, which has no pull in the change, `copy` of no repository, `late` of `multistable/firstorder` before `landing`, and the check `mockups` before `merge`; `multistable/firstorder`'s pull, alone, has `ci-ok` pending; then `ci-ok` and `design` passed.
///
/// Expected behavior:
/// - the first waits on `ci-ok`, then `design`, each once;
/// - the second may merge.
#[test]
fn a_status_that_a_tag_requires_is_owed_by_the_pull_of_its_repository() {
    let given = Given {
        require: json!([
            {"status": "design", "repository": CORE, "before": "merge"},
            {"status": "ci-ok", "repository": CORE, "before": "merge"},
            {"status": "visual", "repository": SITE, "before": "merge"},
            {"status": "copy", "before": "merge"},
            {"status": "late", "repository": CORE, "before": "landing"},
            {"check": "mockups", "before": "merge"},
        ]),
        ..PLAIN
    };
    let pending = open(
        CORE,
        1,
        &[json!({"name": "ci-ok", "state": "pending"})],
        &json!({}),
    );
    let done = open(
        CORE,
        1,
        &[run("ci-ok", "passed"), run("design", "passed")],
        &json!({}),
    );

    assert_eq!(
        judge(&[pending], &both(), &given),
        waits(vec![
            kept(CORE, 1, Status::Waiting(status("ci-ok"))),
            kept(CORE, 1, Status::Waiting(status("design"))),
        ])
    );
    assert_eq!(
        judge(&[done], &both(), &given),
        may_merge(CORE, 1, Vec::new())
    );
}

/// A named status that failed on an open pull, as law 1 reads one, and that nothing requires of that pull keeps nothing, and the verdict names it, whatever the verdict and whichever the repository: once, with its pull, in the order of the repositories' names and of the names' first runs. One that runs, only skipped or passed is not named, nor one that a tag requires of that pull's repository; one that another repository, or a tag of another repository, requires is named.
///
/// Scenario: under the table that names `multistable/site` first, requiring `ci-ok` and `lint` of it and `ci-ok` of `multistable/firstorder`, where tags require `design` and `spell` of `multistable/firstorder`: `multistable/site`'s pull passed `ci-ok` and `lint` and failed `spell`; `multistable/firstorder`'s passed `ci-ok`, failed `lint` twice, runs `preview`, skipped `docs`, was cancelled and skipped in `flaky`, and failed `design`. Then the same, with `multistable/site`'s pull merged.
///
/// Expected behavior:
/// - the first may merge `multistable/site`'s pull, and names `lint` and `flaky` of `multistable/firstorder`, then `spell` of `multistable/site`;
/// - the second waits on `design` failed and on `spell`, which has not reported, and names `lint` and `flaky`.
#[test]
fn a_failed_status_that_nothing_requires_keeps_nothing_and_the_verdict_names_it() {
    let given = Given {
        require: json!([
            {"status": "design", "repository": CORE, "before": "merge"},
            {"status": "spell", "repository": CORE, "before": "merge"},
        ]),
        ..PLAIN
    };
    let site_first = table(&json!([
        {"name": SITE, "required": ["ci-ok", "lint"], "merge": "direct"},
        {"name": CORE, "required": ["ci-ok"], "merge": "direct"},
    ]));
    let core = open(
        CORE,
        1,
        &[
            run("ci-ok", "passed"),
            run("lint", "failed"),
            json!({"name": "preview", "state": "pending"}),
            run("docs", "skipped"),
            run("lint", "failed"),
            run("flaky", "cancelled"),
            run("flaky", "skipped"),
            run("design", "failed"),
        ],
        &json!({}),
    );
    let site = open(
        SITE,
        2,
        &[
            run("ci-ok", "passed"),
            run("lint", "passed"),
            run("spell", "failed"),
        ],
        &json!({}),
    );
    let named = |pull: PullRef, name: &str| Unrequired {
        pull,
        status: status(name),
    };
    let lint_and_flaky = vec![
        named(number(CORE, 1), "lint"),
        named(number(CORE, 1), "flaky"),
    ];

    assert_eq!(
        judge(&[site, core.clone()], &site_first, &given),
        Verdict::MayMerge {
            pull: number(SITE, 2),
            commit: COMMIT.parse().unwrap(),
            unrequired: [
                lint_and_flaky.clone(),
                vec![named(number(SITE, 2), "spell")]
            ]
            .concat(),
        }
    );
    assert_eq!(
        judge(
            &[pull(SITE, 2, "merged", &json!({})), core],
            &site_first,
            &given
        ),
        Verdict::Waits {
            kept: vec![
                kept(CORE, 1, Status::Failed(status("design"))),
                kept(CORE, 1, Status::Waiting(status("spell"))),
            ],
            unrequired: lint_and_flaky,
        }
    );
}

/// Only the table orders a change's repositories: the same pulls, under the table's two orders, give the first repository of each.
///
/// Scenario: `multistable/firstorder`'s and `multistable/site`'s pulls both passed, read in one order, under the table that names `multistable/firstorder` first, and then under the one that names `multistable/site` first.
///
/// Expected behavior:
/// - the first may merge `multistable/firstorder`'s pull, and the second `multistable/site`'s.
#[test]
fn only_the_tables_order_orders_the_repositories() {
    let reads = [passed(CORE, 1), passed(SITE, 2)];
    let reversed = table(&json!([
        {"name": SITE, "required": ["ci-ok"], "merge": "direct"},
        {"name": CORE, "required": ["ci-ok"], "merge": "direct"},
    ]));

    assert_eq!(
        judge(&reads, &both(), &PLAIN),
        may_merge(CORE, 1, Vec::new())
    );
    assert_eq!(
        judge(&reads, &reversed, &PLAIN),
        may_merge(SITE, 2, Vec::new())
    );
}

/// The changes whose verdicts the property draws its orders of: one that may merge naming a failed status that nothing requires, one that waits on a status, one with a flaw, one whose first repository is unread, and one that ended merged.
fn changes() -> Vec<(Vec<PullRead>, Vec<PullRef>)> {
    let lint = open(
        SITE,
        2,
        &[run("ci-ok", "passed"), run("lint", "failed")],
        &json!({}),
    );
    let failed = open(CORE, 1, &[run("ci-ok", "failed")], &json!({}));
    let draft = open(SITE, 3, &[run("ci-ok", "passed")], &json!({"draft": true}));
    vec![
        (
            vec![
                passed(CORE, 1),
                lint.clone(),
                pull(SITE, 1, "closed", &json!({})),
            ],
            vec![],
        ),
        (vec![failed, lint.clone()], vec![]),
        (vec![passed(CORE, 1), lint.clone(), draft], vec![]),
        (vec![lint], vec![number(CORE, 4), number(CORE, 2)]),
        (
            vec![
                pull(CORE, 1, "merged", &json!({})),
                pull(SITE, 2, "merged", &json!({})),
            ],
            vec![],
        ),
    ]
}

/// Returns the verdict on the change whose pulls are `reads` and `unread`, under [`both`], with no requirement and no check, an hour into its landing.
fn judged(reads: Vec<PullRead>, unread: Vec<PullRef>) -> Verdict {
    let change = Change {
        pulls: Pulls::new(reads, unread).unwrap(),
        require: Vec::new(),
        checks: Vec::new(),
    };
    let began: Time = read(json!("2026-12-20T09:00:00Z"));
    let program: Login = PROGRAM.parse().unwrap();
    verdict(&change, &both(), &program, began, began.plus_seconds(HOUR))
}

/// Draws one of [`changes`], with its reads and its unread pulls each in an order of their own.
fn shuffled() -> impl Strategy<Value = (usize, Vec<PullRead>, Vec<PullRef>)> {
    (0..changes().len()).prop_flat_map(|at| {
        let (reads, unread) = changes().swap_remove(at);
        (
            Just(at),
            Just(reads).prop_shuffle(),
            Just(unread).prop_shuffle(),
        )
    })
}

proptest! {
    /// A verdict is the same for its change's reads in any order, and for its unread pulls in any order.
    ///
    /// Scenario: each of five changes, one that may merge, one that waits on a status, one with a draft, one whose first repository's pulls are unread, and one that ended merged, has its reads and its unread pulls shuffled.
    ///
    /// Expected behavior:
    /// - the verdict on the shuffled change is the verdict on the change as written.
    #[test]
    fn a_verdict_is_the_same_for_its_reads_in_any_order((at, reads, unread) in shuffled()) {
        let (written, unwritten) = changes().swap_remove(at);

        prop_assert_eq!(judged(reads, unread), judged(written, unwritten));
    }
}
