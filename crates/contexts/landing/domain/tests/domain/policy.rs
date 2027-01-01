// SPDX-License-Identifier: Apache-2.0
//! Law 27: what landing refuses in a policy: a status that a tag requires of no repository, of one that `repositories.toml` does not name, or before another stage than `merge`; and an entry of `repositories.toml` that an earlier one is already, by its name, its id or its number at the forge, or that has no id.

use firstorder_landing_domain::policy::problems;
use serde_json::{Value, json};
use wire::policy::Policy;
use wire::{Location, Problem, Sample};

use crate::fixtures::read;

/// Returns the sample policy, with no tag that requires anything, whose `repositories.toml` names each of `names` in turn.
fn naming(names: &[&str]) -> Policy {
    let entries = names
        .iter()
        .map(|name| json!({"name": name, "required": [], "merge": "direct"}));
    holding(&entries.collect())
}

/// Returns the sample policy, with no tag that requires anything, whose `repositories.toml` holds the list `entries`.
fn holding(entries: &Value) -> Policy {
    let mut policy = Policy::samples().remove(0);
    for tag in policy.tags.tag.values_mut() {
        tag.require.clear();
    }
    policy.repositories = read(json!({"repository": entries}));
    policy
}

/// Returns the problem of `repositories.toml` at `steps` within its entries, which says `message`.
fn problem(steps: &[&str], message: &str) -> Problem {
    let steps: Vec<&str> = ["repository"].iter().chain(steps).copied().collect();
    Problem::new("repositories.toml", Location::value(&steps), message)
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

/// A number at the forge is one repository's, whatever its name, so that an entry whose number an earlier one has is a problem at its `forge_id`; two entries that say none have no such problem.
///
/// Scenario: the table names `acme/core` with the number 1, `acme/core-renamed` with the number 1, `acme/site` with the number 2, and `acme/docs` and `acme/tools` with none.
///
/// Expected behavior:
/// - the second entry is the one problem, at its `forge_id`, which says the repository, the number and why two may not have it.
#[test]
fn a_second_entry_of_one_number_at_the_forge_is_a_problem() {
    let policy = holding(&json!([
        {"name": "acme/core", "forge_id": 1},
        {"name": "acme/core-renamed", "forge_id": 1},
        {"name": "acme/site", "forge_id": 2},
        {"name": "acme/docs"},
        {"name": "acme/tools"},
    ]));

    assert_eq!(
        problems(&policy),
        [problem(
            &["1", "forge_id"],
            "The repository `acme/core-renamed` has the number 1 at the forge, and so does an earlier entry: a number is one repository's, whatever its name, so that two entries of one number are one repository."
        )]
    );
}

/// Each entry has an id of its own: the one that it gives, or else its name's second part. One whose id an earlier entry has is a problem, at its `id` where it gives it and at the entry where its name does; and so is an entry whose name gives none, which asks for one. An entry whose name an earlier one has is that problem alone.
///
/// Scenario: the table names `acme/core`; `other/core`, with no id; `other/site` with the id `core`; `acme/Infrastructure.live`, with no id; `acme/Docs.live`, with the id `docs`; `acme/docs`, with no id; and `acme/core` again, with no id.
///
/// Expected behavior:
/// - the second entry is a problem, at the entry, that asks for an id, since `core` is the first's;
/// - the third is one at its `id`;
/// - the fourth is one, at the entry, that asks for an id and says what an id is;
/// - the fifth is none, and the sixth is one at the entry, since the fifth gave itself `docs`;
/// - the last is named twice, and that alone.
#[test]
fn an_entry_with_no_id_of_its_own_is_a_problem_that_asks_for_one() {
    let policy = holding(&json!([
        {"name": "acme/core"},
        {"name": "other/core"},
        {"name": "other/site", "id": "core"},
        {"name": "acme/Infrastructure.live"},
        {"name": "acme/Docs.live", "id": "docs"},
        {"name": "acme/docs"},
        {"name": "acme/core"},
    ]));

    assert_eq!(
        problems(&policy),
        [
            problem(
                &["1"],
                "The repository `other/core` has no `id`, and the one that its name gives it, `core`, is an earlier entry's. Give it an `id` of its own."
            ),
            problem(
                &["2", "id"],
                "The repository `other/site` has the id `core`, and so does an earlier entry: an id is one repository's."
            ),
            problem(
                &["3"],
                "The repository `acme/Infrastructure.live` has no `id`, and the second part of its name is none that a repository may have: an id is a lower-case letter, then lower-case letters, digits and hyphens, the last a letter or a digit, 63 characters at most. Give it an `id`, by which the program's own addresses name it."
            ),
            problem(
                &["5"],
                "The repository `acme/docs` has no `id`, and the one that its name gives it, `docs`, is an earlier entry's. Give it an `id` of its own."
            ),
            problem(
                &["6", "name"],
                "The repository `acme/core` is named by an earlier entry too: a repository has one entry, since a pull's repository names it."
            ),
        ]
    );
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
