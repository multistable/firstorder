// SPDX-License-Identifier: Apache-2.0
//! The organisations of the cell that have work for the engine: a line or an arrival past the engine's place, or a card or an effect that is due; and those in which an engine has worked before.

use std::collections::{BTreeMap, BTreeSet};

use board_application::{heads, newest_arrivals};
use flow_ports::{Cell, Taken};
use wire::Time;
use wire::access::OrganisationId;

use crate::Failure;

/// Returns each organisation of the cell where an engine has a place, since it followed a line there or took an arrival, once, by ascending id, by the cell's side of the flow's store, `flow`: every one, so, whose cards an engine advanced or offered an attempt of.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails to read the places.
pub async fn organisations_followed<F: Cell>(flow: &F) -> Result<Vec<OrganisationId>, Failure> {
    let places = flow.places().await.map_err(Failure::Flow)?;
    Ok(places
        .into_iter()
        .map(|(organisation, _)| organisation)
        .collect())
}

/// Returns each organisation of the cell that has work for the engine, once, by ascending id: one whose log's head or whose inbox's newest arrival is past the engine's place in it, or that holds a card due now, by the store's time, or owes an effect that is due, but for its effects where the forge rests until `rest` and that is after now, since each waits for the rest: so an organisation that owes effects alone takes no part of a beat that would do nothing in it. Where the engine has followed nothing in an organisation, or taken nothing, its place there is none, which every line, or every arrival, is past.
///
/// However many organisations the cell has, it makes four reads, each bound to none, of ids and numbers alone: every head, and every inbox's newest number, by the board's cell's side, `board`; then every place, and which organisations hold cards or owe effects due, by the flow's, `flow`. The board's come first: the engine alone moves a place, never past the organisation's head or its newest arrival, and it moves none during the call, so a line written between the reads, or an arrival kept, is found at the next call.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails to read the heads or the newest arrivals, and [`Failure::Flow`] where the flow's store fails to read the places or which organisations hold cards or owe effects due.
pub async fn organisations_with_work<B, F>(
    board: &B,
    flow: &F,
    rest: Option<Time>,
) -> Result<Vec<OrganisationId>, Failure>
where
    B: board_application::Cell,
    F: Cell,
{
    let heads = heads(board).await.map_err(Failure::Board)?;
    let newest = newest_arrivals(board).await.map_err(Failure::Board)?;
    let places = flow.places().await.map_err(Failure::Flow)?;
    let due = flow.organisations_due(rest).await;
    let due = due.map_err(Failure::Flow)?;
    let places: BTreeMap<_, _> = places.into_iter().collect();
    let mut working: BTreeSet<OrganisationId> = due.into_iter().collect();
    for (organisation, head) in heads {
        if head > places.get(&organisation).and_then(|place| place.followed) {
            working.insert(organisation);
        }
    }
    for (organisation, newest) in newest {
        let taken = places.get(&organisation).and_then(|place| place.taken);
        if Some(newest.get()) > taken.map(Taken::get) {
            working.insert(organisation);
        }
    }
    Ok(working.into_iter().collect())
}
