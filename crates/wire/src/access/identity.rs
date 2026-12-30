// SPDX-License-Identifier: Apache-2.0
//! The two lines of a binding (of a member) to the identity by which they sign in, a member bound and a member unbound, which name no card.
//!
//! Neither holds the subject, by which the issuer knows the person: the log is kept for good, and what names a person leaves with their row. When it was is each line's own time. The two payloads are of one shape, so the kind of a line alone tells one from the other.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::ActorId;
use crate::sample::Sample;

/// The payload of `identity.linked`: a member was bound to an identity, by which alone they sign in from then on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct IdentityLinked {
    /// The member, by their actor's id.
    pub member: ActorId,
    /// The issuer that knows them by the identity, by its name.
    pub issuer: String,
}

/// The payload of `identity.unlinked`: a member was unbound, and the identity that they were bound to signs nobody in until it is bound again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct IdentityUnlinked {
    /// The member, by their actor's id.
    pub member: ActorId,
    /// The issuer that knew them by the identity, by its name.
    pub issuer: String,
}

impl Sample for IdentityLinked {
    fn samples() -> Vec<Self> {
        vec![Self {
            member: ActorId::numbered(4),
            issuer: "https://issuer.example".to_owned(),
        }]
    }
}

impl Sample for IdentityUnlinked {
    fn samples() -> Vec<Self> {
        vec![Self {
            member: ActorId::numbered(4),
            issuer: "https://issuer.example".to_owned(),
        }]
    }
}
