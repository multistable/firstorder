// SPDX-License-Identifier: Apache-2.0
//! The organisations of the cell that have work for the engine: a line past the engine's place, or a card that is due.

use std::collections::{BTreeMap, BTreeSet};

use board_application::heads;
use flow_ports::Cell;
use wire::access::OrganisationId;

use crate::Failure;

/// Returns each organisation of the cell that has work for the engine, once, by ascending id: one whose log's head is past the engine's place in it, or that holds a card due now, by the store's time. Where the engine has followed nothing in an organisation, its place there is none, which every line is past.
///
/// However many organisations the cell has, it makes three reads, each bound to none: every head, by the board's cell's side, `board`; then every place, and which organisations hold cards due, by the flow's, `flow`. The heads come first: the engine alone moves a place, never past the organisation's head, and it moves none during the call, so a line written between the reads is found at the next call.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails to read the heads, and [`Failure::Flow`] where the flow's store fails to read the places or which organisations hold cards due.
pub async fn organisations_with_work<B, F>(
    board: &B,
    flow: &F,
) -> Result<Vec<OrganisationId>, Failure>
where
    B: board_application::Cell,
    F: Cell,
{
    let heads = heads(board).await.map_err(Failure::Board)?;
    let places = flow.places().await.map_err(Failure::Flow)?;
    let due = flow.organisations_due().await.map_err(Failure::Flow)?;
    let places: BTreeMap<_, _> = places.into_iter().collect();
    let mut working: BTreeSet<OrganisationId> = due.into_iter().collect();
    for (organisation, head) in heads {
        if head > places.get(&organisation).copied() {
            working.insert(organisation);
        }
    }
    Ok(working.into_iter().collect())
}
