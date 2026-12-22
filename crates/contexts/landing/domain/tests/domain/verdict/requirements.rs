// SPDX-License-Identifier: Apache-2.0
//! Laws 8 and 9: the named statuses that a tag requires of a repository's pull, and those that failed and that nothing requires of it, which the verdict names.

use firstorder_landing_domain::{Status, Unrequired, Verdict};
use serde_json::json;
use wire::landing::PullRef;

use super::{CORE, SITE, both, kept, may_merge, open, run, waits};
use crate::fixtures::{COMMIT, Given, PLAIN, judge, number, pull, status, table};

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
            latest: COMMIT.parse().unwrap(),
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
