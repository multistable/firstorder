// SPDX-License-Identifier: Apache-2.0
//! Law 5: what landing refuses in a policy, a repository that `repositories.toml` names twice.

use firstorder_landing_domain::policy::problems;
use serde_json::json;
use wire::Sample;
use wire::policy::{Location, Policy, Problem};

use crate::fixtures::read;

/// Returns the sample policy, whose `repositories.toml` names each of `names` in turn.
fn naming(names: &[&str]) -> Policy {
    let mut policy = Policy::samples().remove(0);
    policy.repositories = read(json!({"repository": names
        .iter()
        .map(|name| json!({"name": name, "required": [], "merge": "direct"}))
        .collect::<Vec<_>>()}));
    policy
}

/// A repository whose name an earlier entry has is a problem at the later entry's name, one for each later entry, in the order of the entries.
///
/// Scenario: the table names `multistable/firstorder`, `multistable/site`, `multistable/firstorder` again, and `multistable/site` again.
///
/// Expected behavior:
/// - the third and fourth entries are each a problem of `repositories.toml`, at the pointer of their own name, in that order, and say which repository is named again and why it may not be.
#[test]
fn a_repository_named_twice_is_a_problem_at_its_later_entry() {
    let policy = naming(&[
        "multistable/firstorder",
        "multistable/site",
        "multistable/firstorder",
        "multistable/site",
    ]);
    let twice = |index: &str, name: &str| {
        Problem::new(
            "repositories.toml",
            Location::value(&["repository", index, "name"]),
            &format!(
                "The repository `{name}` is named by an earlier entry too: a repository has one entry, since a pull's repository names it."
            ),
        )
    };

    assert_eq!(
        problems(&policy),
        [
            twice("2", "multistable/firstorder"),
            twice("3", "multistable/site"),
        ]
    );
}

/// A table that names each repository once, or none, has no problem.
///
/// Scenario: the table names two repositories, once each; then none.
///
/// Expected behavior:
/// - neither has a problem.
#[test]
fn a_table_that_names_each_repository_once_has_no_problem() {
    assert_eq!(
        problems(&naming(&["multistable/firstorder", "multistable/site"])),
        []
    );
    assert_eq!(problems(&naming(&[])), []);
}
