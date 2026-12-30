// SPDX-License-Identifier: Apache-2.0
//! What the store keeps of an object of the policy, beside the policy.

use std::collections::BTreeMap;

use wire::object::{Generation, Id, ManagedBy};

use crate::KeptPolicy;

/// What the store keeps of an object of the policy beside the policy, which holds its spec: what no file of the policy says of it. Its etag is no part of it, since it is worked out at each read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptObject {
    /// How many writes to its spec it has had, from 1.
    pub generation: Generation,
    /// Who manages it. None while it is managed by hand.
    pub manager: Option<ManagedBy>,
}

impl KeptObject {
    /// What every store answers of an object of which it keeps nothing, as one that came with a policy's files: it is at its first generation, and managed by hand.
    pub const UNWRITTEN: Self = Self {
        generation: Generation::FIRST,
        manager: None,
    };
}

/// The last policy kept, and what the store keeps beside it of one of its objects, both as they stood at one moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyAndObject {
    /// The policy, whose files hold the object's spec.
    pub policy: KeptPolicy,
    /// What the store keeps of the object beside it.
    pub object: KeptObject,
}

/// The last policy kept, and what the store keeps beside it of the objects of one collection, all as they stood at one moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyAndObjects {
    /// The policy, whose files hold each object's spec, and alone say which objects there are.
    pub policy: KeptPolicy,
    /// What the store keeps of each object of the collection, by its id. An object that is not here is [`KeptObject::UNWRITTEN`], and one that is here and not in the policy is no object.
    pub objects: BTreeMap<Id, KeptObject>,
}
