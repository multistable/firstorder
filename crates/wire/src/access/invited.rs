// SPDX-License-Identifier: Apache-2.0
//! What `org invite` answers: a member invited by whoever runs the program, with where their code was written and never the code.

use schemars::JsonSchema;
use serde::Serialize;

use super::OrganisationId;
use crate::board::ActorId;
use crate::policy::Email;
use crate::{Sample, Time};

/// What `org invite` answers: whom it invited, and where the code is that signs them in for the first time. The code is in the file alone, and never here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct OrgInvited {
    /// The organisation's id.
    pub organisation: OrganisationId,
    /// The member who is invited, by their actor's id.
    pub member: ActorId,
    /// Their address, so that whoever invites them knows whom to hand the file to.
    pub address: Email,
    /// The file that holds the code and nothing else, by its path as the line gave it.
    pub file: String,
    /// When the code ends: from this instant on it signs nobody in.
    pub ends: Time,
}

impl Sample for OrgInvited {
    fn samples() -> Vec<Self> {
        vec![Self {
            organisation: OrganisationId::named("acme"),
            member: ActorId::numbered(3),
            address: Email::named("ada@localhost"),
            file: "code".to_owned(),
            ends: Time::sample(),
        }]
    }
}
