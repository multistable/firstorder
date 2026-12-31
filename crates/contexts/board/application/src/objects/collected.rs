// SPDX-License-Identifier: Apache-2.0
//! The collections of an organisation's configuration that a door reads, each by its spec: where its objects stand in the policy, what its reader must hold, and what is in force where a spec is silent.

use std::collections::BTreeMap;

use serde::Serialize;
use wire::access::{OrganisationId, Permission};
use wire::object::{Id, InForce, SettingsSpec};
use wire::policy::{Policy, Settings, Tag};

/// The spec of a collection's objects, which says all that a read of the collection needs to know of it.
pub trait Collected: Serialize + Send + Sized {
    /// The collection, as an address names it, and as the store keeps what it keeps of its objects.
    const COLLECTION: &'static str;

    /// The permission that whoever reads the collection must hold at the organisation: the one that each of its reads declares in the table of the endpoints, as a test that lists each collection holds.
    const READ: Permission;

    /// Returns the spec of each object of the collection that `policy` holds, by its id.
    fn taken(policy: Policy) -> BTreeMap<Id, Self>;

    /// Returns each value in force that the spec of the object `id` leaves out, by its field's name, with where it comes from, in the organisation `organisation`.
    fn left_out(&self, organisation: &OrganisationId, id: &Id) -> BTreeMap<String, InForce>;
}

/// The settings are one object, which every organisation has.
impl Collected for SettingsSpec {
    const COLLECTION: &'static str = SettingsSpec::COLLECTION;
    const READ: Permission = Permission::SettingsRead;

    fn taken(policy: Policy) -> BTreeMap<Id, Self> {
        BTreeMap::from([(Self::id(), policy.settings)])
    }

    fn left_out(&self, organisation: &OrganisationId, _: &Id) -> BTreeMap<String, InForce> {
        let (_, left_out) = self.in_force(&Settings::of_the_program(organisation));
        left_out
    }
}

impl Collected for Tag {
    const COLLECTION: &'static str = Tag::COLLECTION;
    const READ: Permission = Permission::PolicyRead;

    fn taken(policy: Policy) -> BTreeMap<Id, Self> {
        let tags = policy.tags.tag.into_iter();
        tags.map(|(id, tag)| (Id::from(&id), tag)).collect()
    }

    fn left_out(&self, _: &OrganisationId, _: &Id) -> BTreeMap<String, InForce> {
        self.defaults()
    }
}
