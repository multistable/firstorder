// SPDX-License-Identifier: Apache-2.0
//! Law 27: a change with an open pull in a repository of which `repositories.toml` does not say what it requires waits, and lands nothing.

use firstorder_landing_domain::{Flaw, Kept, Verdict, WhoActs};
use serde_json::{Value, json};
use wire::policy::Repositories;

use super::{CORE, SITE, may_merge, open, passed, run, waits};
use crate::fixtures::{PLAIN, judge, number, pull, table};

/// Returns the table that names [`CORE`], which requires `ci-ok`, and then [`SITE`], whose entry says `said` beside its name.
fn table_where_site(said: &Value) -> Repositories {
    let mut site = json!({"name": SITE});
    for (key, value) in said.as_object().unwrap() {
        site[key] = value.clone();
    }
    table(&json!([{"name": CORE, "required": ["ci-ok"]}, site]))
}

/// Returns the verdict that waits on [`SITE`]'s pull 2, since what its repository requires is not known, naming no status.
fn unknown() -> Verdict {
    waits(vec![Kept::Flaw(Flaw::RequiredUnknown(number(SITE, 2)))])
}

/// Where a repository's entry leaves `required` out, what a pull there must pass is not known, and never none: no change with an open pull there lands, in any of its repositories, and the verdict says why; an entry that says that the repository requires nothing lets it land.
///
/// Scenario: `multistable/site`'s entry leaves `required` out, and its pull 2 passed `ci-ok`, alone; then beside `multistable/firstorder`'s pull 1, which passed; then pull 2, alone, failed `lint`. Then its entry says that it requires `[]`, and pull 2 is alone.
///
/// Expected behavior:
/// - the first and the second each wait on pull 2, since what its repository requires is not known, which a person acts on;
/// - the third waits on the same, and names no failed status that nothing requires, since the repository may require it;
/// - the last may merge pull 2.
#[test]
fn a_change_lands_nothing_where_what_a_repository_requires_is_not_known() {
    let silent = table_where_site(&json!({}));
    let red = open(
        SITE,
        2,
        &[run("ci-ok", "passed"), run("lint", "failed")],
        &json!({}),
    );

    assert_eq!(judge(&[passed(SITE, 2)], &silent, &PLAIN), unknown());
    assert_eq!(
        judge(&[passed(CORE, 1), passed(SITE, 2)], &silent, &PLAIN),
        unknown()
    );
    assert_eq!(judge(&[red], &silent, &PLAIN), unknown());
    assert_eq!(
        Kept::Flaw(Flaw::RequiredUnknown(number(SITE, 2))).acts(),
        Some(WhoActs::Person)
    );
    assert_eq!(
        judge(
            &[passed(SITE, 2)],
            &table_where_site(&json!({"required": []})),
            &PLAIN
        ),
        may_merge(SITE, 2, Vec::new())
    );
}

/// A pull that merged owes no status, so that one in a repository of which what it requires is not known keeps nothing of its change.
///
/// Scenario: `multistable/site`'s entry leaves `required` out, its pull 2 merged, and `multistable/firstorder`'s pull 1, open, passed.
///
/// Expected behavior:
/// - the change may merge `multistable/firstorder`'s pull.
#[test]
fn a_merged_pull_where_what_is_required_is_not_known_keeps_nothing() {
    let reads = [pull(SITE, 2, "merged", &json!({})), passed(CORE, 1)];

    assert_eq!(
        judge(&reads, &table_where_site(&json!({})), &PLAIN),
        may_merge(CORE, 1, Vec::new())
    );
}
