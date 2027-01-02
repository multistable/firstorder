// SPDX-License-Identifier: Apache-2.0
//! What whoever reads a card may do there, as the card's view tells them.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Open;
use crate::access::{GrantGiven, Permission, RoleId};
use crate::board::AskId;
use crate::sample::Sample;

/// What whoever reads a card may do on it, as the program would judge a command of theirs now: for a page, which offers its reader no act that they would be refused for want of a permission. It gives nothing, since each command is judged again as it comes; and it says nothing of what the card itself refuses, as a closed card is not closed again, which its other fields tell.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MayView {
    /// The widest role that their grants give them on the card's board, by its id. Absent where none gives them anything there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<RoleId>,
    /// Each permission that they hold on the card, of those that the commands to a card and its reads ask, in the order of `permissions.json`. One that no command asks is not among them, whatever their role holds; nor is one that they hold only as whom an ask is put to, of which `answers` tells.
    pub holds: Vec<Open<Permission>>,
    /// The open asks on the card that they may answer, by their ids, in that order.
    pub answers: Vec<AskId>,
}

impl Sample for MayView {
    /// Returns what an engineer may do who may answer one ask, and what a reader may whom no grant gives anything on the card's board.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                role: Some(GrantGiven::samples().remove(0).role),
                holds: vec![Permission::CardRead.into(), Permission::CardComment.into()],
                answers: vec![AskId::numbered(50)],
            },
            Self {
                role: None,
                holds: Vec::new(),
                answers: Vec::new(),
            },
        ]
    }
}
