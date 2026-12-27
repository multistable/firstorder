// SPDX-License-Identifier: Apache-2.0
//! An organisation as it leaves the program: the line of its making, which names no card, and what the commands that make organisations and list them answer.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::OrganisationId;
use crate::board::ActorId;
use crate::{Sample, Time};

/// The payload of `org.created`: an organisation was made, with its first admin. It is the first line of the organisation's log. When it was made is the line's own time. `org create` answers it too, of the organisation that it made.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OrgCreated {
    /// The organisation's id.
    pub organisation: OrganisationId,
    /// Its first admin, by their actor's id.
    pub admin: ActorId,
}

/// What `migrate` answers of the organisations that it was given, each by its id, in the order that it was given them: with none given, both are empty.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Migrated {
    /// Those that it made.
    pub made: Vec<OrganisationId>,
    /// Those that the database kept already, which it left as they were.
    pub kept: Vec<OrganisationId>,
}

/// What `org list` answers: the organisations that the database keeps, by ascending id, at most [`Organisations::MOST`] of them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Organisations {
    /// The organisations, by ascending id.
    pub organisations: Vec<KeptOrganisation>,
    /// The last id listed, where the database keeps organisations after it: `--after` it lists the next. Absent where none is left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<OrganisationId>,
}

impl Organisations {
    /// The most organisations that one answer lists.
    pub const MOST: usize = 100;

    /// Returns the answer of `kept`, organisations by ascending id: the first [`Organisations::MOST`] of them, with the last one's id under `after` where more follow it, so that whoever reads one more than the answer holds learns whether any is left.
    #[must_use]
    pub fn of(mut kept: Vec<KeptOrganisation>) -> Self {
        let more = kept.len() > Self::MOST;
        kept.truncate(Self::MOST);
        let last = kept.last().map(|last| last.id.clone());
        Self {
            organisations: kept,
            after: last.filter(|_| more),
        }
    }
}

/// One organisation that the database keeps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct KeptOrganisation {
    /// Its id.
    pub id: OrganisationId,
    /// When it was made.
    pub made: Time,
    /// When it was removed, after which its id is never given again. Absent where it was not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removed: Option<Time>,
}

impl Sample for OrgCreated {
    fn samples() -> Vec<Self> {
        vec![Self {
            organisation: OrganisationId("acme".to_owned()),
            admin: ActorId::numbered(3),
        }]
    }
}

impl Sample for Migrated {
    /// Returns a run that made one organisation and found another kept.
    fn samples() -> Vec<Self> {
        vec![Self {
            made: vec![OrganisationId("acme".to_owned())],
            kept: vec![OrganisationId("beta".to_owned())],
        }]
    }
}

impl Sample for Organisations {
    /// Returns a whole list, of an organisation that stands and of one that was removed, and one that others follow.
    fn samples() -> Vec<Self> {
        let standing = KeptOrganisation {
            id: OrganisationId("acme".to_owned()),
            made: Time::sample(),
            removed: None,
        };
        let removed = KeptOrganisation {
            id: OrganisationId("beta".to_owned()),
            removed: Some(Time::sample()),
            ..standing.clone()
        };
        vec![
            Self {
                organisations: vec![standing.clone(), removed],
                after: None,
            },
            Self {
                after: Some(standing.id.clone()),
                organisations: vec![standing],
            },
        ]
    }
}
