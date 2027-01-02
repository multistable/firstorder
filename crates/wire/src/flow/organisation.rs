// SPDX-License-Identifier: Apache-2.0
//! The two events of an organisation's pause, it was paused and it was resumed, neither of which names a card: the entry says who did it, its actor, and when, its time. And how an organisation stands, as its members are told it: that pause while it stands, whether its policy names a repository, and whether a turn was ever begun.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Time;
use crate::board::ActorId;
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

/// How an organisation stands, as whoever may read its boards is told it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OrganisationState {
    /// Its pause, while it is paused. Absent while it is not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paused: Option<StandingPause>,
    /// Whether the policy in force names a repository; not whether the forge's app reaches it.
    pub has_repository: bool,
    /// Whether a turn of any card was ever begun.
    pub had_turn: bool,
}

/// The pause of an organisation, while it stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StandingPause {
    /// Since when.
    pub since: Time,
    /// Who paused it.
    pub by: ActorId,
    /// Their name, as the policy in force writes it. Absent where it lists nobody of that actor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Why, in their own words. Absent where they gave no reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// That the reason holds hidden text. Absent where it holds none.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reason_hides: bool,
    /// How many turns have an attempt that a pool claimed and that is not known to be gone yet.
    pub stopping: u32,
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

impl Sample for OrganisationState {
    /// Returns an organisation that stands paused by each sample pause, and one that is not paused, whose policy names no repository and no turn of which was ever begun.
    fn samples() -> Vec<Self> {
        let paused = StandingPause::samples().into_iter().map(|paused| Self {
            paused: Some(paused),
            has_repository: true,
            had_turn: true,
        });
        let new = Self {
            paused: None,
            has_repository: false,
            had_turn: false,
        };
        paused.chain([new]).collect()
    }
}

impl Sample for StandingPause {
    /// Returns a pause with each field that it may leave out, whose reason holds hidden text, and one with none of them.
    fn samples() -> Vec<Self> {
        let whole = Self {
            since: Time::sample(),
            by: ActorId::numbered(5),
            name: Some("Ada".to_owned()),
            reason: Some("The checkout is failing.\u{e0041}".to_owned()),
            reason_hides: true,
            stopping: 2,
        };
        let bare = Self {
            name: None,
            reason: None,
            reason_hides: false,
            stopping: 0,
            ..whole.clone()
        };
        vec![whole, bare]
    }
}
