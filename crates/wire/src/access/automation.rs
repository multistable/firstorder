// SPDX-License-Identifier: Apache-2.0
//! What `automation create` answers: an automation made by whoever runs the program, with the actor that it is, and never its token.

use schemars::JsonSchema;
use serde::Serialize;

use super::OrganisationId;
use crate::Sample;
use crate::board::ActorId;
use crate::object::Id;

/// What `automation create` answers: the automation that it made. Its token is in the new file that the line named, and never here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct AutomationMade {
    /// The organisation's id.
    pub organisation: OrganisationId,
    /// The automation's id, which the line chose, and which the organisation gives once.
    pub id: Id,
    /// The actor that the automation is, which each line of the log that it writes names.
    pub actor: ActorId,
}

impl Sample for AutomationMade {
    fn samples() -> Vec<Self> {
        vec![Self {
            organisation: OrganisationId::named("acme"),
            id: Id::named("deploys"),
            actor: ActorId::numbered(3),
        }]
    }
}
