// SPDX-License-Identifier: Apache-2.0
//! The two events of an organisation's pause: it was paused, and it was resumed. Neither names a card. The entry says who did it, its actor, and when, its time.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::sample::Sample;

/// The payload of `org.paused`: a person paused the organisation. Until it is resumed, no turn of it begins, and each that runs is stopped.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OrgPaused {
    /// Why, in their own words. Absent where they gave no reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// The payload of `org.resumed`: a person resumed the organisation, which was paused. Its turns may begin again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OrgResumed {
    /// Why, in their own words. Absent where they gave no reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl Sample for OrgPaused {
    /// Returns a pause with its reason, and one with none.
    fn samples() -> Vec<Self> {
        [Some("The checkout is failing.".to_owned()), None]
            .map(|reason| Self { reason })
            .into()
    }
}

impl Sample for OrgResumed {
    /// Returns a resume with its reason, and one with none.
    fn samples() -> Vec<Self> {
        [Some("The checkout works again.".to_owned()), None]
            .map(|reason| Self { reason })
            .into()
    }
}
