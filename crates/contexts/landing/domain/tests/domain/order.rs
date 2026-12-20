// SPDX-License-Identifier: Apache-2.0
//! Law 6: the repositories of a change land in the table's order, a repository has landed once its pulls merged and, where it names its apply, the apply passed, and the first repository that has not landed is the one that the verdict judges.

use firstorder_landing_domain::{
    Apply, Ended, Kept, Status, Verdict, WAITS_AT_MOST_SECONDS, WhoActs,
};
use serde_json::{Value, json};
use wire::landing::{Commit, PullRead};
use wire::policy::Repositories;

use crate::fixtures::{COMMIT, Given, HOUR, PLAIN, judge, number, pull, status, table};

/// The repository that lands first, once its apply passed.
const INFRA: &str = "multistable/infrastructure";

/// The repository that lands second.
const CORE: &str = "multistable/firstorder";

/// The repository that lands last.
const SITE: &str = "multistable/site";

/// Returns the table that names [`INFRA`], applied by the statuses that begin `apply/`, then [`CORE`] and [`SITE`], each requiring `ci-ok` and merging directly.
fn ordered() -> Repositories {
    table(&json!([
        {"name": INFRA, "required": ["ci-ok"], "merge": "direct", "applied_by": "apply/"},
        {"name": CORE, "required": ["ci-ok"], "merge": "direct"},
        {"name": SITE, "required": ["ci-ok"], "merge": "direct"},
    ]))
}

/// Returns a run of `name` in `state`, finished at `at` o'clock.
fn run(name: &str, state: &str, at: u32) -> Value {
    json!({"name": name, "state": state, "at": format!("2026-12-20T{at:02}:00:00Z")})
}

/// Returns open pull `at` of `repository`, whose `ci-ok` ended in `state`.
fn open(repository: &str, at: u32, state: &str) -> PullRead {
    pull(
        repository,
        at,
        "open",
        &json!({"statuses": [run("ci-ok", state, 8)]}),
    )
}

/// Returns pull `at` of `repository`, merged, with `runs` on its merge's commit.
fn merged(repository: &str, at: u32, runs: &[Value]) -> PullRead {
    pull(repository, at, "merged", &json!({"statuses": runs}))
}

/// Returns the verdict that may merge pull `at` of `repository`, at [`COMMIT`], naming no status.
fn may_merge(repository: &str, at: u32) -> Verdict {
    Verdict::MayMerge {
        pull: number(repository, at),
        commit: COMMIT.parse::<Commit>().unwrap(),
        unrequired: Vec::new(),
    }
}

/// Returns the verdict that waits on `kept`, naming no status.
fn waits(kept: Vec<Kept>) -> Verdict {
    Verdict::Waits {
        kept,
        unrequired: Vec::new(),
    }
}

/// Returns what keeps the apply of pull `at` of [`INFRA`].
fn apply(at: u32, apply: Apply) -> Kept {
    Kept::Apply {
        pull: number(INFRA, at),
        apply,
    }
}

/// The first repository of the change, in the table's order, that has not landed decides, and a later one never keeps it nor is said: a red of a later repository waits its turn.
///
/// Scenario: the change has an open pull in `multistable/firstorder` and one in `multistable/site`, read site first: both passed; then the first passed and the second failed; then the first failed and the second passed; then the first merged and the second passed.
///
/// Expected behavior:
/// - the first two may merge `multistable/firstorder`'s pull;
/// - the third waits on its failed `ci-ok` alone, which its author acts on;
/// - the fourth may merge `multistable/site`'s pull.
#[test]
fn the_first_repository_not_landed_decides_and_a_later_one_never_keeps_it() {
    let failed = waits(vec![Kept::Status {
        pull: number(CORE, 1),
        status: Status::Failed(status("ci-ok")),
    }]);

    assert_eq!(
        judge(
            &[open(SITE, 2, "passed"), open(CORE, 1, "passed")],
            &ordered(),
            &PLAIN
        ),
        may_merge(CORE, 1)
    );
    assert_eq!(
        judge(
            &[open(SITE, 2, "failed"), open(CORE, 1, "passed")],
            &ordered(),
            &PLAIN
        ),
        may_merge(CORE, 1)
    );
    assert_eq!(
        judge(
            &[open(SITE, 2, "passed"), open(CORE, 1, "failed")],
            &ordered(),
            &PLAIN
        ),
        failed
    );
    assert_eq!(
        Kept::Status {
            pull: number(CORE, 1),
            status: Status::Failed(status("ci-ok")),
        }
        .acts(),
        Some(WhoActs::Author)
    );
    assert_eq!(
        judge(
            &[open(SITE, 2, "passed"), merged(CORE, 1, &[])],
            &ordered(),
            &PLAIN
        ),
        may_merge(SITE, 2)
    );
}

/// A repository that names its apply lands once a named status whose name begins as `applied_by` says has reported on its merge's commit, and each such name passed, as law 1 reads a required one; until then the change waits on the apply, and no later pull is judged or said.
///
/// Scenario: `multistable/infrastructure`'s pull merged, and `multistable/firstorder`'s, open, passed; on the merge's commit: no run; only `ci-ok`, which does not begin `apply/`; `apply/one` pending; `apply/one` passed and `apply/two` failed; `apply/one` failed and then passed; and `apply/one` and `apply/two` passed. Then, with `apply/two` failed, beside a second pull of `multistable/infrastructure`, open, which passed.
///
/// Expected behavior:
/// - with no run, and with `ci-ok` alone, the change waits on the apply that has not reported, for nobody;
/// - with `apply/one` pending, on `apply/one` waiting, for nobody;
/// - with `apply/two` failed, on `apply/two` alone, for a person;
/// - where `apply/one` failed and then passed, and where both passed, `multistable/firstorder`'s pull may merge;
/// - beside the open pull, the change still waits on `apply/two` alone.
#[test]
fn an_applied_repository_lands_once_each_status_of_its_apply_passed() {
    let core = || open(CORE, 1, "passed");
    let on = |runs: &[Value]| judge(&[merged(INFRA, 7, runs), core()], &ordered(), &PLAIN);
    let unreported = apply(7, Apply::Unreported("apply/".parse().unwrap()));

    assert_eq!(on(&[]), waits(vec![unreported.clone()]));
    assert_eq!(
        on(&[run("ci-ok", "passed", 9)]),
        waits(vec![unreported.clone()])
    );
    assert_eq!(
        on(&[json!({"name": "apply/one", "state": "pending"})]),
        waits(vec![apply(7, Apply::Waiting(status("apply/one")))])
    );
    assert_eq!(
        on(&[run("apply/one", "passed", 9), run("apply/two", "failed", 9)]),
        waits(vec![apply(7, Apply::Failed(status("apply/two")))])
    );
    assert_eq!(
        on(&[
            run("apply/one", "failed", 9),
            run("apply/one", "passed", 10)
        ]),
        may_merge(CORE, 1)
    );
    assert_eq!(
        on(&[run("apply/one", "passed", 9), run("apply/two", "passed", 9)]),
        may_merge(CORE, 1)
    );
    assert_eq!(
        judge(
            &[
                merged(INFRA, 7, &[run("apply/two", "failed", 9)]),
                open(INFRA, 8, "passed"),
                core(),
            ],
            &ordered(),
            &PLAIN
        ),
        waits(vec![apply(7, Apply::Failed(status("apply/two")))])
    );
    assert_eq!(unreported.acts(), Some(WhoActs::Nobody));
    assert_eq!(
        apply(7, Apply::Waiting(status("apply/one"))).acts(),
        Some(WhoActs::Nobody)
    );
    assert_eq!(
        apply(7, Apply::Failed(status("apply/two"))).acts(),
        Some(WhoActs::Person)
    );
}

/// A merge whose apply never reports keeps its change waiting until the change runs out of time, and is then a person's; a change whose last repository is applied ends merged only once that apply passed.
///
/// Scenario: `multistable/infrastructure`'s pull alone, merged: with no run on its merge's commit, an hour in and three days in; then with `apply/one` passed.
///
/// Expected behavior:
/// - an hour in, it waits on the apply that has not reported;
/// - three days in, its landing ended out of time, with that apply;
/// - with the apply passed, it ended merged.
#[test]
fn an_apply_that_never_reports_waits_until_the_change_runs_out_of_time() {
    let alone = |runs: &[Value], waited: u32| {
        let given = Given { waited, ..PLAIN };
        judge(&[merged(INFRA, 7, runs)], &ordered(), &given)
    };
    let unreported = apply(7, Apply::Unreported("apply/".parse().unwrap()));

    assert_eq!(alone(&[], HOUR), waits(vec![unreported.clone()]));
    assert_eq!(
        alone(&[], WAITS_AT_MOST_SECONDS),
        Verdict::Ended {
            ended: Ended::OutOfTime(vec![unreported]),
            unrequired: Vec::new(),
        }
    );
    assert_eq!(
        alone(&[run("apply/one", "passed", 9)], HOUR),
        Verdict::Ended {
            ended: Ended::Merged,
            unrequired: Vec::new(),
        }
    );
}
