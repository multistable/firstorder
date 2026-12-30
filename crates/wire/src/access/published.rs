// SPDX-License-Identifier: Apache-2.0
//! A permission as the published list gives it to whoever reads the list: its name, and the three facts that it is published with.

use schemars::JsonSchema;
use serde::Serialize;

use super::Permission;
use crate::{Open, Sample};

/// One permission of the program's list, with what is published of it. It says what may be done, and nothing of who may do it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct PublishedPermission {
    /// The permission, by its name.
    pub permission: Open<Permission>,
    /// Whether only a person's own act may do it.
    pub personal: bool,
    /// Whether it changes the organisation's configuration.
    pub configuration: bool,
    /// Whether a person's relation to one card may give it on that card.
    pub by_relation: bool,
}

impl From<Permission> for PublishedPermission {
    fn from(permission: Permission) -> Self {
        Self {
            permission: permission.into(),
            personal: permission.personal(),
            configuration: permission.configuration(),
            by_relation: permission.by_relation(),
        }
    }
}

impl Sample for PublishedPermission {
    /// Returns one that a relation gives, one that is personal and one of the configuration.
    fn samples() -> Vec<Self> {
        [
            Permission::CardRead,
            Permission::CardAccept,
            Permission::GrantGive,
        ]
        .map(Self::from)
        .to_vec()
    }
}
