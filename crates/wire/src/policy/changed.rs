// SPDX-License-Identifier: Apache-2.0
//! A change of the policy, as its line in the organisation's log tells it, which names no card: the number that the policy took, the manager that wrote it, and each object that it wrote or removed.
//!
//! Who wrote it, when, and the number of the policy that judged the write are the line's own actor, time and `policy`: the payload copies none of them. It holds each spec whole, so that the log alone tells what an object was at each number of the policy from its first change on.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::Open;
use crate::board::PolicyNumber;
use crate::object::{Id, ManagedBy, Manager, ManagerId, SettingsSpec};
use crate::sample::Sample;

/// The payload of `policy.changed`: a write of the policy's objects was kept, and made the next number of the policy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PolicyChanged {
    /// The number that the policy took with this change.
    pub number: PolicyNumber,
    /// The manager that wrote it, which the line's actor stands for. Absent where a person wrote it by hand.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manager: Option<ManagedBy>,
    /// Each object that changed, and no other.
    pub changed: Vec<ChangedObject>,
}

/// An object of the policy as a change left it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ChangedObject {
    /// Its collection, as an address names it.
    pub collection: String,
    /// Its id.
    pub id: Id,
    /// Its spec now, whole, as a client wrote it. Absent where the change removed the object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub written: Option<Map<String, Value>>,
    /// Who manages it from this change on. Absent where it is managed by hand, or was removed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_by: Option<ManagedBy>,
}

impl Sample for PolicyChanged {
    /// Returns the settings written by a Terraform workspace, which manages them from then; and the settings emptied and a board removed, by hand, in one change.
    fn samples() -> Vec<Self> {
        let workspace = ManagedBy {
            manager: Open::Known(Manager::Terraform),
            id: ManagerId::named("infra-main"),
        };
        let spec = json!({"name": "Acme", "unseen_ask_after_hours": 4});
        let settings = |written, managed_by| ChangedObject {
            collection: SettingsSpec::COLLECTION.to_owned(),
            id: SettingsSpec::id(),
            written,
            managed_by,
        };
        vec![
            Self {
                number: PolicyNumber::new(NonZeroU32::MIN.saturating_add(1)),
                manager: Some(workspace.clone()),
                changed: vec![settings(spec.as_object().cloned(), Some(workspace))],
            },
            Self {
                number: PolicyNumber::new(NonZeroU32::MIN.saturating_add(2)),
                manager: None,
                changed: vec![
                    settings(Some(Map::new()), None),
                    ChangedObject {
                        collection: "boards".to_owned(),
                        id: Id::named("core"),
                        written: None,
                        managed_by: None,
                    },
                ],
            },
        ]
    }
}
