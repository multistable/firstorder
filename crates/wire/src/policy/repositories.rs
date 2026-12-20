// SPDX-License-Identifier: Apache-2.0
//! The file `repositories.toml`: the repositories that a change may touch, in their order, each with the statuses that it requires, how it merges, and the statuses that report its apply, where it has one.
//!
//! The file may be absent: a policy without it names no repository, so its install lands nothing. What a key means is landing's, which `docs/spec/landing.md` states.

use serde::Deserialize;

use crate::landing::{RepositoryName, StatusBeginning, StatusName};
use crate::sample::Sample;

/// The file `repositories.toml`: each repository, as `[[repository]]` lists it, in the order in which a change lands.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Repositories {
    /// The repositories, in the order that the file lists them. Absent where the file lists none.
    #[serde(default)]
    pub repository: Vec<Repository>,
}

/// One repository that a change may touch, and what the policy says of it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Repository {
    /// Its name, as `owner/name`.
    pub name: RepositoryName,
    /// The named statuses that each of its pulls must pass before it merges, by name.
    pub required: Vec<StatusName>,
    /// How it merges.
    pub merge: Merge,
    /// Where it lands once an apply of each merge has passed: the beginning of the names of the named statuses that report the apply on the commit that the merge made. Absent where it lands once merged.
    pub applied_by: Option<StatusBeginning>,
}

/// How a repository merges a pull.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Merge {
    /// The forge merges the pull as it stands.
    Direct,
    /// A queue takes the pull, tests it on the latest base, and merges it.
    Queue,
}

impl Sample for Repositories {
    /// Returns the table that an absent file gives, which names no repository; and a table of three repositories: the first merged through a queue, the second directly, and the third directly, landed once its apply passed.
    fn samples() -> Vec<Self> {
        let repository = |name: &str, required: &[&str], merge| Repository {
            name: RepositoryName::named(name),
            required: required
                .iter()
                .map(|name| StatusName::named(name))
                .collect(),
            merge,
            applied_by: None,
        };
        vec![
            Self::default(),
            Self {
                repository: vec![
                    repository("multistable/firstorder", &["ci-ok"], Merge::Queue),
                    repository("multistable/site", &["ci-ok", "preview"], Merge::Direct),
                    Repository {
                        applied_by: Some(StatusBeginning::named("apply/")),
                        ..repository("multistable/infrastructure", &["plan"], Merge::Direct)
                    },
                ],
            },
        ]
    }
}
