// SPDX-License-Identifier: Apache-2.0
//! The file `repositories.toml`: the repositories that a change may touch, in their order, each as its entry writes it: its id, its number at the forge, its name, the statuses that it requires, how it merges, and the statuses that report its apply, where it has one.
//!
//! An entry may leave out each value but its name, and what it leaves out stays left out: [`Repositories`] holds what the file says, which is what is read, shown and written of a repository. The file may be absent: a policy without it names no repository, so its install lands nothing. What a key means is landing's, which `docs/spec/landing.md` states.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::landing::{RepositoryName, RepositoryNumber, StatusBeginning, StatusName};
use crate::object::{Id, RepositorySpec};
use crate::sample::Sample;

/// The file `repositories.toml`: each repository, as `[[repository]]` lists it, in the order in which a change lands.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Repositories {
    /// The repositories, in the order that the file lists them. Absent where the file lists none.
    #[serde(default)]
    pub repository: Vec<RepositoryEntry>,
}

impl Repositories {
    /// Returns the spec of each repository by its id, as [`RepositoryEntry::object_id`] gives it: of two entries of one id the first, and none of an entry that no id is known of. Landing refuses a policy that holds either.
    #[must_use]
    pub fn by_id(self) -> BTreeMap<Id, RepositorySpec> {
        let mut by_id = BTreeMap::new();
        for entry in self.repository {
            if let Some(id) = entry.object_id() {
                by_id.entry(id).or_insert(entry.spec);
            }
        }
        by_id
    }
}

/// One repository that a change may touch, as its entry of `repositories.toml` writes it: its id, where the entry gives one, and each value that the entry gives and none that it leaves out.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(from = "Written")]
pub struct RepositoryEntry {
    /// The id that the entry gives the repository, a slug as every object's is. Absent where it gives none, and the repository's name then gives it.
    pub id: Option<Id>,
    /// What the entry says of the repository beside it.
    pub spec: RepositorySpec,
}

impl RepositoryEntry {
    /// Returns the repository's id, under which it is an object: the one that the entry gives, or else the second part of the repository's name, as it is, where that is a slug. None where it is not.
    #[must_use]
    pub fn object_id(&self) -> Option<Id> {
        self.id
            .clone()
            .or_else(|| self.spec.name.second().parse().ok())
    }
}

/// The keys of an entry, each written out: a reader of a spec that stands beside the id in one table would refuse no key that it does not know.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    /// The key of [`RepositoryEntry::id`].
    id: Option<Id>,
    /// The key of [`RepositorySpec::forge_id`].
    forge_id: Option<RepositoryNumber>,
    /// The key of [`RepositorySpec::name`].
    name: RepositoryName,
    /// The key of [`RepositorySpec::required`].
    required: Option<Vec<StatusName>>,
    /// The key of [`RepositorySpec::merge`].
    merge: Option<Merge>,
    /// The key of [`RepositorySpec::applied_by`].
    applied_by: Option<StatusBeginning>,
}

impl From<Written> for RepositoryEntry {
    fn from(written: Written) -> Self {
        let Written {
            id,
            forge_id,
            name,
            required,
            merge,
            applied_by,
        } = written;
        Self {
            id,
            spec: RepositorySpec {
                forge_id,
                name,
                required,
                merge,
                applied_by,
            },
        }
    }
}

/// How a repository merges a pull, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Merge {
    /// The forge merges the pull as it stands.
    Direct,
    /// A queue takes the pull, tests it on the latest base, and merges it.
    Queue,
}

impl Sample for Repositories {
    /// Returns the table that an absent file gives, which names no repository; and a table of three repositories, none of which gives an id or its number at the forge: the first merged through a queue, the second directly, and the third directly, landed once its apply passed.
    fn samples() -> Vec<Self> {
        let repository = |name: &str, required: &[&str], merge, applied_by: Option<&str>| {
            let required = required.iter().map(|name| StatusName::named(name));
            RepositoryEntry {
                id: None,
                spec: RepositorySpec {
                    forge_id: None,
                    name: RepositoryName::named(name),
                    required: Some(required.collect()),
                    merge: Some(merge),
                    applied_by: applied_by.map(StatusBeginning::named),
                },
            }
        };
        vec![
            Self::default(),
            Self {
                repository: vec![
                    repository("multistable/firstorder", &["ci-ok"], Merge::Queue, None),
                    repository(
                        "multistable/site",
                        &["ci-ok", "preview"],
                        Merge::Direct,
                        None,
                    ),
                    repository(
                        "multistable/infrastructure",
                        &["plan"],
                        Merge::Direct,
                        Some("apply/"),
                    ),
                ],
            },
        ]
    }
}
