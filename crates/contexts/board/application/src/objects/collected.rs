// SPDX-License-Identifier: Apache-2.0
//! The collections of an organisation's configuration that a door reads, each by its spec: where its objects stand in the policy, what its reader must hold and on what, and what is in force where a spec is silent.

use std::collections::BTreeMap;

use serde::Serialize;
use wire::access::{OrganisationId, Permission};
use wire::object::{Id, InForce, RepositorySpec, SettingsSpec};
use wire::policy::{Policy, Settings, Tag};

/// What a read of a collection asks its permission on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On {
    /// The organisation, whose own each object is, and no board's: whoever does not hold the permission there reads no object of the collection, and is told so.
    Organisation,
    /// The board that each object is: a read of one is answered to whoever holds the permission on that board, and a list holds those on which its reader does. A board that is hidden from them is as one that is not there.
    Board,
}

/// The spec of a collection's objects, which says all that a read of the collection needs to know of it.
pub trait Collected: Serialize + Send + Sized {
    /// The collection, as an address names it, and as the store keeps what it keeps of its objects.
    const COLLECTION: &'static str;

    /// The permission that whoever reads the collection must hold, on what [`Self::ON`] says: the one that each of its reads declares in the table of the endpoints, as a test that lists each collection holds.
    const READ: Permission;

    /// What the permission is asked on. It has no default, so that a collection whose objects are boards never tells of a closed one by saying nothing.
    const ON: On;

    /// Returns the spec of each object of the collection that `policy` holds, by its id.
    fn taken(policy: Policy) -> BTreeMap<Id, Self>;

    /// Returns each value in force that the spec of the object `id` leaves out, by its field's name, with where it comes from, in the organisation `organisation`.
    fn left_out(&self, organisation: &OrganisationId, id: &Id) -> BTreeMap<String, InForce>;
}

/// The settings are one object, which every organisation has.
impl Collected for SettingsSpec {
    const COLLECTION: &'static str = SettingsSpec::COLLECTION;
    const READ: Permission = Permission::SettingsRead;
    const ON: On = On::Organisation;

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
    const ON: On = On::Organisation;

    fn taken(policy: Policy) -> BTreeMap<Id, Self> {
        let tags = policy.tags.tag.into_iter();
        tags.map(|(id, tag)| (Id::from(&id), tag)).collect()
    }

    fn left_out(&self, _: &OrganisationId, _: &Id) -> BTreeMap<String, InForce> {
        self.defaults()
    }
}

/// An entry of `repositories.toml` with no id that an address may name it by is no object, and the first of two entries that share one is: landing has each such entry mended before a policy is kept, and one kept earlier still reads.
impl Collected for RepositorySpec {
    const COLLECTION: &'static str = RepositorySpec::COLLECTION;
    const READ: Permission = Permission::RepositoryRead;
    const ON: On = On::Organisation;

    fn taken(policy: Policy) -> BTreeMap<Id, Self> {
        policy.repositories.by_id()
    }

    fn left_out(&self, _: &OrganisationId, _: &Id) -> BTreeMap<String, InForce> {
        self.defaults()
    }
}
