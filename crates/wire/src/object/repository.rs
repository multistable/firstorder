// SPDX-License-Identifier: Apache-2.0
//! A repository as an object: its collection, the spec that a client writes of it, and each value in force that the spec leaves out, with where it comes from.
//!
//! What the forge alone knows of a repository is no value here until something reads the forge for it: the object says that it comes from there, and gives none, so that nobody takes what is not known for nothing.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Open;
use crate::landing::{RepositoryName, RepositoryNumber, StatusBeginning, StatusName};
use crate::object::{Etag, Generation, Id, InForce, ManagedBy, Manager, ManagerId, Object, Source};
use crate::policy::Merge;
use crate::sample::Sample;

/// What a client writes of a repository: each field that it gives, and none that it leaves out.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RepositorySpec {
    /// Its number at the forge, by which it is still the same repository under another name or another owner; set when the repository is connected, and never changed. No two repositories have one. Absent where nobody gave it, and it is then the forge's to say.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "forge", "x-fixed" = true))]
    pub forge_id: Option<RepositoryNumber>,
    /// Its name at the forge, as `owner/name`, in the forge's own letters: a pull is found to be of the repository by this name, compared character by character. It is written anew where the forge renames the repository.
    pub name: RepositoryName,
    /// The named statuses that each of its pulls must pass before it merges, by name; none of them where it is an empty list. Absent where nobody said, and it is then not known, since the forge may require some: nothing of a change with an open pull there is merged until it is said.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "forge"))]
    pub required: Option<Vec<StatusName>>,
    /// How it merges a pull. Absent where the forge merges it as it stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub merge: Option<Merge>,
    /// Where it lands once an apply of each merge has passed: the beginning of the names of the named statuses that report the apply on the commit that the merge made. Absent where it lands once merged.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub applied_by: Option<StatusBeginning>,
}

impl RepositorySpec {
    /// The collection of an organisation's repositories, as an address names it.
    pub const COLLECTION: &'static str = "repositories";

    /// Returns how the repository merges a pull: as the spec says, or directly where it does not say.
    #[must_use]
    pub fn merges(&self) -> Merge {
        self.merge.unwrap_or(Merge::Direct)
    }

    /// Returns each value in force that the spec leaves out, by its field's name, with where it comes from: its number and what it requires, which are the forge's to say and have no value here, since nothing reads the forge for them; and how it merges, as [`merges`](Self::merges) says. An apply that it leaves out is none, and puts no value in force.
    #[must_use]
    pub fn defaults(&self) -> BTreeMap<String, InForce> {
        // Taken apart whole, so that a field that the spec gains is asked here what its absence puts in force.
        let Self {
            forge_id,
            name: _,
            required,
            merge,
            applied_by: _,
        } = self;
        let of_the_forge = || InForce {
            value: None,
            from: Open::Known(Source::Forge),
        };
        // How a repository merges is a word, which is always written; the default is never taken.
        let merges = || InForce {
            value: Some(serde_json::to_value(self.merges()).unwrap_or_default()),
            from: Open::Known(Source::Binary),
        };
        [
            ("forge_id", forge_id.is_none().then(of_the_forge)),
            ("required", required.is_none().then(of_the_forge)),
            ("merge", merge.is_none().then(merges)),
        ]
        .into_iter()
        .filter_map(|(name, left_out)| Some((name.to_owned(), left_out?)))
        .collect()
    }
}

impl Sample for Object<RepositorySpec> {
    /// Returns a repository of which its name alone was said, by hand; and one that a Terraform workspace manages, at its third generation, whose spec gives each field.
    fn samples() -> Vec<Self> {
        let made = |id: &str, etag: &str, generation, managed_by, spec: RepositorySpec| {
            let defaults = spec.defaults();
            Self::new(
                Id::named(id),
                Etag::new(etag),
                generation,
                managed_by,
                spec,
                defaults,
            )
        };
        let named = RepositorySpec {
            forge_id: None,
            name: RepositoryName::named("acme/core"),
            required: None,
            merge: None,
            applied_by: None,
        };
        let whole = RepositorySpec {
            forge_id: RepositoryNumber::try_from(870_214_563).ok(),
            name: RepositoryName::named("acme/Infrastructure.live"),
            required: Some(vec![StatusName::named("plan")]),
            merge: Some(Merge::Queue),
            applied_by: Some(StatusBeginning::named("apply/")),
        };
        let third = Generation::try_from(3).unwrap_or(Generation::FIRST);
        let workspace = ManagedBy {
            manager: Open::Known(Manager::Terraform),
            id: ManagerId::named("infra-main"),
        };
        vec![
            made("core", "e07b52", Generation::FIRST, None, named),
            made("infrastructure", "38ac19", third, Some(workspace), whole),
        ]
    }
}
