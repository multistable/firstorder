// SPDX-License-Identifier: Apache-2.0
//! Law 5: what landing refuses in a policy: a status that a tag requires of no repository, of one that `repositories.toml` does not name, or before another stage than `merge`; and a repository that `repositories.toml` names twice.

use firstorder_landing_domain::policy::problems;
use serde_json::json;
use wire::policy::Policy;
use wire::{Location, Problem, Sample};

use crate::fixtures::read;

/// Returns the sample policy, with no tag that requires anything, whose `repositories.toml` names each of `names` in turn.
fn naming(names: &[&str]) -> Policy {
    let mut policy = Policy::samples().remove(0);
    for tag in policy.tags.tag.values_mut() {
        tag.require.clear();
    }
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

/// A status that a tag requires is a problem where it names no repository, at the requirement; where `repositories.toml` does not name its repository, at the repository; and where it holds up another stage than `merge`, at the stage. Landing's problems come with those of `tags.toml` first, in the order of the tags and of their requirements, then those of `repositories.toml`.
///
/// Scenario: the table names `multistable/firstorder`, and then `multistable/firstorder` again; the tag `mockup` requires the status `design` of no repository, `visual` of `elsewhere/tool`, `preview` of `multistable/firstorder` before `landing`, `sketch` of no repository before `brief`, `ok` of `multistable/firstorder` before `merge`, and the check `mockups` before `merge`; the tag `a-first` requires `early` of no repository.
///
/// Expected behavior:
/// - the problems are, in this order: `a-first`'s first requirement; `mockup`'s first, at the requirement; its second, at its repository; its third, at its stage; its fourth at the requirement and then at its stage; and the table's second entry, at its name;
/// - `ok` and the check are no problem;
/// - each says which status, and why.
#[test]
fn a_required_status_names_a_repository_of_the_table_and_holds_up_merge() {
    let mut policy = naming(&["multistable/firstorder", "multistable/firstorder"]);
    policy.tags = read(json!({"tag": {
        "mockup": {"means": "m", "require": [
            {"status": "design", "before": "merge"},
            {"status": "visual", "repository": "elsewhere/tool", "before": "merge"},
            {"status": "preview", "repository": "multistable/firstorder", "before": "landing"},
            {"status": "sketch", "before": "brief"},
            {"status": "ok", "repository": "multistable/firstorder", "before": "merge"},
            {"check": "mockups", "before": "merge"},
        ]},
        "a-first": {"means": "m", "require": [{"status": "early", "before": "merge"}]},
    }}));
    let tags = |tag: &str, steps: &[&str], message: String| {
        let steps: Vec<&str> = ["tag", tag, "require"]
            .iter()
            .chain(steps)
            .copied()
            .collect();
        Problem::new("tags.toml", Location::value(&steps), &message)
    };
    let none = |status: &str| {
        format!(
            "The status `{status}` is required of no repository: a required status names, as `repository`, the repository whose pull owes it, since a status reports on one repository's pulls."
        )
    };
    let stage = |status: &str| {
        format!(
            "The status `{status}` is required before another stage than `merge`: a status holds up a merge alone, and nothing reads it before another stage."
        )
    };

    assert_eq!(
        problems(&policy),
        [
            tags("a-first", &["0"], none("early")),
            tags("mockup", &["0"], none("design")),
            tags(
                "mockup",
                &["1", "repository"],
                "The status `visual` is required of `elsewhere/tool`, which `repositories.toml` does not name, so that no pull of a change could owe it.".to_owned()
            ),
            tags("mockup", &["2", "before"], stage("preview")),
            tags("mockup", &["3"], none("sketch")),
            tags("mockup", &["3", "before"], stage("sketch")),
            Problem::new(
                "repositories.toml",
                Location::value(&["repository", "1", "name"]),
                "The repository `multistable/firstorder` is named by an earlier entry too: a repository has one entry, since a pull's repository names it.",
            ),
        ]
    );
}
