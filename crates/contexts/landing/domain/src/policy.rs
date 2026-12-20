// SPDX-License-Identifier: Apache-2.0
//! What landing refuses in a policy, as law 5 of landing's page states: a repository that `repositories.toml` names twice.
//!
//! It is pure: the policy comes as a value. Whoever checks a policy refuses it by `wire::policy::refusal` of these problems, beside those of the other contexts.

use wire::policy::{Location, Policy, PolicyFile, Problem};

/// Returns what landing refuses in `policy`, as its problems: a repository whose name an earlier entry of `repositories.toml` has, at the later entry's name, in the order of the entries. Empty where each repository is named once.
#[must_use]
pub fn problems(policy: &Policy) -> Vec<Problem> {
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
