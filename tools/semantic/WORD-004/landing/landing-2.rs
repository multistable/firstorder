// SPDX-License-Identifier: Apache-2.0
//! What landing refuses in a policy, as law 5 of landing's page states: a status that a tag requires of no repository, of one that `repositories.toml` does not name, or before another stage than `merge`; and a repository that `repositories.toml` names twice. Beside it, the entries of `repositories.toml` that name a repository, which every rule of landing that asks whether the policy names one reads here alone.
//!
//! It is pure: the policy comes as a value. Whoever checks a policy refuses it by `wire::policy::refusal` of these problems, beside those of the other contexts.

use wire::board::Stage;
use wire::landing::RepositoryName;
use wire::policy::{Policy, PolicyFile, Repositories, Repository, Requirement};
use wire::{Location, Problem};

/// Returns the entries of `table` that name `repository`, its name compared as it is written, character by character, in the table's order: none where the policy does not name it, and one at most where landing refuses nothing in the policy.
pub(crate) fn naming<'a>(
    table: &'a Repositories,
    repository: &'a RepositoryName,
) -> impl Iterator<Item = &'a Repository> + 'a {
    table
        .repository
        .iter()
        .filter(move |entry| entry.name == *repository)
}

/// Returns what landing refuses in `policy`, as its problems: first those of `tags.toml`, in the order of the tags and of their requirements, each requirement's of its repository before its stage's; then a repository whose name an earlier entry of `repositories.toml` has, at the later entry's name, in the order of the entries. Empty where landing refuses nothing.
#[must_use]
pub fn problems(policy: &Policy) -> Vec<Problem> {
    required(policy).into_iter().chain(twice(policy)).collect()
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
                        "The status `{status}` is required of no repository: a required status names, as `repository`, the repository whose pull owes it, since the forge reports a check on one repository's pulls."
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

/// Returns a problem for each repository whose name an earlier entry of `repositories.toml` has, at the later entry's name, in the order of the entries.
fn twice(policy: &Policy) -> Vec<Problem> {
    let repositories = &policy.repositories.repository;
    repositories
        .iter()
        .enumerate()
        .filter(|(index, repository)| {
            repositories
                .get(..*index)
                .unwrap_or_default()
                .iter()
                .any(|earlier| earlier.name == repository.name)
        })
        .map(|(index, repository)| {
            Problem::new(
                PolicyFile::Repositories.name(),
                Location::value(&["repository", &index.to_string(), "name"]),
                &format!(
                    "The repository `{}` is named by an earlier entry too: a repository has one entry, since a pull's repository names it.",
                    repository.name
                ),
            )
        })
        .collect()
}
