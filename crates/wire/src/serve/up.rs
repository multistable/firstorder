// SPDX-License-Identifier: Apache-2.0
//! What `up` answers once a signal stops it.

use schemars::JsonSchema;
use serde::Serialize;

use crate::Sample;
use crate::access::OrganisationId;
use crate::policy::Email;

/// What `up` answers once a signal stops it: what it said as it began to serve.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Up {
    /// The address that it listened on, as a host and a port: the loopback's, on the port that the credentials file held for its database, or on one that the system chose where the file held none or that one could not be had.
    pub listened: String,
    /// The organisation that it made, or found there with this person as its admin.
    pub organisation: OrganisationId,
    /// The organisation's admin whom it served: the user who ran it, by their address.
    pub person: Email,
}

impl Sample for Up {
    fn samples() -> Vec<Self> {
        vec![Self {
            listened: "127.0.0.1:54321".to_owned(),
            organisation: OrganisationId::named("local"),
            person: Email::named("ada@localhost"),
        }]
    }
}
