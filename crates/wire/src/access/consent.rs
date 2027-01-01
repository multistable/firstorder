// SPDX-License-Identifier: Apache-2.0
//! A consent, which a member (of an organisation) brought back from an outside service, where whoever owns an account there gave the program's app to it: its id; and the line of the log of an installation that one bound, which names no card.
//!
//! The line does not say the consent's code, nor whom the service knows the person or the account as, since the log is kept for good.

use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::board::{ActorId, id};
use crate::sample::Sample;
use crate::{Code, Refusal};

id!(
    /// A consent's id, which whatever keeps the consent makes at random, and by which whatever acts on it names it: so the code that came with the consent is never what names it.
    ConsentId,
    "consent"
);

/// The payload of `installation.bound`: an installation of the program's app was bound to the organisation, by the consent of a member who may manage its installations, so that what the service sends of that installation is the organisation's from then on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct InstallationBound {
    /// The member who brought the consent back, by their actor's id.
    pub member: ActorId,
    /// The installation, by the number that the service gives it, as the service writes it.
    pub installation: String,
}

impl Sample for InstallationBound {
    fn samples() -> Vec<Self> {
        vec![Self {
            member: ActorId::numbered(4),
            installation: "42".to_owned(),
        }]
    }
}
