// SPDX-License-Identifier: Apache-2.0
//! What landing refuses in a policy, as law 27 of landing's page states: a status that a tag requires of no repository, of one that `repositories.toml` does not name, or before another stage than `merge`; and a repository of `repositories.toml` that an earlier entry is already, by its name, its id or its number at the forge, or that has no id. Beside it, the entries of `repositories.toml` that name a repository, which every rule of landing that asks whether the policy names one, or whether what one requires is known, reads here alone.
//!
//! It is pure: the policy comes as a value. Whoever checks a policy refuses it by `wire::policy::refusal` of these problems, beside those of the other contexts.

use wire::board::Stage;
use wire::landing::{RepositoryName, RepositoryNumber};
use wire::object::RepositorySpec;
use wire::policy::{Policy, PolicyFile, Repositories, RepositoryEntry, Requirement};
use wire::{Location, Problem};

/// Returns what each entry of `table` that names `repository` says of it, its name compared as it is written, character by character, in the table's order: none where the policy does not name it, and one at most where landing refuses nothing in the policy.
pub(crate) fn naming<'a>(
    table: &'a Repositories,
    repository: &'a RepositoryName,
) -> impl Iterator<Item = &'a RepositorySpec> + 'a {
    table
        .repository
        .iter()
        .map(|entry| &entry.spec)
        .filter(move |spec| spec.name == *repository)
}

/// Returns whether `table` names `repository` and does not say which statuses it requires, so that what a pull there must pass is not known.
pub(crate) fn requires_unknown(table: &Repositories, repository: &RepositoryName) -> bool {
    naming(table, repository).any(|spec| spec.required.is_none())
}

/// Returns what landing refuses in `policy`, as its problems: first those of `tags.toml`, in the order of the tags and of their requirements, each requirement's of its repository before its stage's; then those of `repositories.toml`, in the order of its entries: an entry whose name an earlier one has, at its name, and nothing else of it; or else one whose id an earlier one has, at its `id`, or at the entry where its name gave it that id, or that has none, at the entry; and one whose number at the forge an earlier one has, at its `forge_id`. Empty where landing refuses nothing.
#[must_use]
pub fn problems(policy: &Policy) -> Vec<Problem> {
    required(policy)
        .into_iter()
        .chain(entries(policy))
        .collect()
}

/// Returns the problems of each status that a tag requires: one that names no repository, at the requirement; one whose repository `repositories.toml` does not name, at that repository; and one before another stage than `merge`, at the stage.
fn required(policy: &Policy) -> Vec<Problem> {
    let mut found = Vec::new();
    for (tag, declared) in &policy.tags.tag {
        for (index, requirement) in declared.require.iter().enumerate() {
            let (status, repository, before) = match requirement {
                Requirement::Status {
                    status,
                    repository,
                    before,
                } => (status, repository, before),
                Requirement::Check {
                    check: _,
                    before: _,
                } => continue,
            };
            let index = index.to_string();
            let at = |last: &[&str]| {
                let steps: Vec<&str> = ["tag", tag.as_str(), "require", index.as_str()]
                    .into_iter()
                    .chain(last.iter().copied())
                    .collect();
                Location::value(&steps)
            };
            match repository {
                None => found.push(Problem::new(
                    PolicyFile::Tags.name(),
                    at(&[]),
                    &format!(
                        "The status `{status}` is required of no repository: a required status names, as `repository`, the repository whose pull owes it, since a status reports on one repository's pulls."
                    ),
                )),
                Some(repository)
                    if naming(&policy.repositories, repository).next().is_none() =>
                {
                    found.push(Problem::new(
                        PolicyFile::Tags.name(),
                        at(&["repository"]),
                        &format!(
                            "The status `{status}` is required of `{repository}`, which `repositories.toml` does not name, so that no pull of a change could owe it."
                        ),
                    ));
                }
                Some(_) => {}
            }
            match before {
                Stage::Merge => {}
                Stage::Brief | Stage::Build | Stage::Landing | Stage::Done => {
                    found.push(Problem::new(
                        PolicyFile::Tags.name(),
                        at(&["before"]),
                        &format!(
                            "The status `{status}` is required before another stage than `merge`: a status holds up a merge alone, and nothing reads it before another stage."
                        ),
                    ));
                }
            }
        }
    }
    found
}

/// Returns the problems of the entries of `repositories.toml`, in their order, as [`problems`] says.
fn entries(policy: &Policy) -> Vec<Problem> {
    let entries = &policy.repositories.repository;
    entries
        .iter()
        .enumerate()
        .flat_map(|(index, entry)| {
            let earlier = entries.get(..index).unwrap_or_default();
            let index = index.to_string();
            let at = |key: Option<&str>, message: String| {
                let steps: Vec<&str> = ["repository", &index].into_iter().chain(key).collect();
                Problem::new(
                    PolicyFile::Repositories.name(),
                    Location::value(&steps),
                    &message,
                )
            };
            let name = &entry.spec.name;
            if earlier.iter().any(|other| other.spec.name == *name) {
                return vec![at(
                    Some("name"),
                    format!(
                        "The repository `{name}` is named by an earlier entry too: a repository has one entry, since a pull's repository names it."
                    ),
                )];
            }
            let id = no_id_of_its_own(entry, earlier).map(|(key, message)| at(key, message));
            let taken = |number: &RepositoryNumber| {
                let mut others = earlier.iter().map(|other| other.spec.forge_id);
                others.any(|other| other == Some(*number))
            };
            let number = entry.spec.forge_id.filter(taken).map(|number| {
                at(
                    Some("forge_id"),
                    format!(
                        "The repository `{name}` has the number {number} at the forge, and so does an earlier entry: a number is one repository's, whatever its name, so that two entries of one number are one repository."
                    ),
                )
            });
            id.into_iter().chain(number).collect()
        })
        .collect()
}

/// Returns why `entry` has no id of its own, with the key to mend, `id` where the entry gives it and none where it does not: an entry of `earlier` has the id that it gives, or that its name gives it; or neither gives it one. None where it has one of its own.
fn no_id_of_its_own(
    entry: &RepositoryEntry,
    earlier: &[RepositoryEntry],
) -> Option<(Option<&'static str>, String)> {
    let name = &entry.spec.name;
    let Some(id) = entry.object_id() else {
        return Some((
            None,
            format!(
                "The repository `{name}` has no `id`, and the second part of its name is none that a repository may have: an id is a lower-case letter, then lower-case letters, digits and hyphens, the last a letter or a digit, 63 characters at most. Give it an `id`, by which the program's own addresses name it."
            ),
        ));
    };
    let mut others = earlier.iter().filter_map(RepositoryEntry::object_id);
    if !others.any(|other| other == id) {
        return None;
    }
    Some(if entry.id.is_some() {
        (
            Some("id"),
            format!(
                "The repository `{name}` has the id `{id}`, and so does an earlier entry: an id is one repository's."
            ),
        )
    } else {
        (
            None,
            format!(
                "The repository `{name}` has no `id`, and the one that its name gives it, `{id}`, is an earlier entry's. Give it an `id` of its own."
            ),
        )
    })
}
