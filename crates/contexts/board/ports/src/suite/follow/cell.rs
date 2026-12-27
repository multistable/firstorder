// SPDX-License-Identifier: Apache-2.0
//! The clause of the cell's side's read: bound to no organisation, it reads the head of every organisation's log, of what units kept alone, while each organisation's own store still reads its own alone.

use std::num::NonZeroU16;

use wire::access::OrganisationId;

use crate::suite::Stores;
use crate::suite::given::{board, card, created_on, kept_policy, note, organisation, policy, sure};
use crate::{Cell, Store};

/// The cell's side reads the head of every organisation's log, once and by the organisations' ids, of what units kept alone, and waits for no unit that holds a head; beside it, each organisation's own store reads its own head alone.
///
/// The cell's side reads across organisations by design, so what it returns does not hang on a row rule; what it must still not return is a line that no unit kept, or an organisation twice or out of its place. Each organisation's store, beside it, must return nothing of another's, whichever database role runs it.
///
/// Scenario: on one database, the cell's side reads the heads before any line. Then `gamma`, `beta` and `acme`, against the order of their ids, each keep a policy of the board `main` and create the card 1 on it: `gamma` alone, `beta` in one unit with two notes on it, and `acme` in one with one. A unit of `acme` notes its card 1 and holds the line, and with it `acme`'s head, while the cell's side reads the heads and each organisation's store reads its own; then the unit finishes, and the cell's side reads them again.
///
/// Expected behavior:
/// - before any line, no organisation that is read has a head;
/// - then the heads are `acme`'s 2, `beta`'s 3 and `gamma`'s 1, each once, by id and not as they were kept, and without the line that `acme`'s unit holds, for which the read does not wait;
/// - each organisation's own store reads its own of these alone;
/// - once the unit is kept, `acme`'s head is 3, and the others' are as they were.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_cells_side_reads_every_organisations_head<S: Stores>(stores: &S) {
    let cell = stores.cell();
    let main = board("main");
    let ids = ["acme", "beta", "gamma"].map(organisation);
    let [acme, beta, gamma] = &ids;
    let before = sure(cell.heads().await, "heads");

    for (id, notes) in [(gamma, 0), (beta, 2), (acme, 1)] {
        let store = stores.store_of(id);
        kept_policy(&store, &policy(&["main"])).await;
        let after = vec![note(card(1), "noted").event; notes];
        created_on(&store, &main, card(1), 1, &after).await;
    }
    let ours = stores.store_of(acme);
    let unit = sure(ours.begin().await, "begin");
    let (unit, _) = sure(ours.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(ours.now(unit).await, "now");
    let (holding, _) = sure(ours.append(unit, &[note(card(1), "held")]).await, "append");

    let beside = started(&cell).await;
    let mut each_own = Vec::new();
    for id in &ids {
        let followed = stores.store_of(id).follow(None, NonZeroU16::MIN).await;
        each_own.push(sure(followed, "follow").head.map(|head| head.get().get()));
    }
    sure(ours.finish(holding).await, "finish");
    let after = started(&cell).await;

    assert_eq!(
        before
            .iter()
            .filter(|(_, head)| head.is_some())
            .collect::<Vec<_>>(),
        Vec::<&(OrganisationId, _)>::new()
    );
    assert_eq!(
        beside,
        [(acme.clone(), 2), (beta.clone(), 3), (gamma.clone(), 1)]
    );
    assert_eq!(each_own, [Some(2), Some(3), Some(1)]);
    assert_eq!(
        after,
        [(acme.clone(), 3), (beta.clone(), 3), (gamma.clone(), 1)]
    );
}

/// Returns each organisation whose log holds a line, with its head's number, as the cell's side reads them and in its order: an organisation whose head is none is left out, since a store may keep one of its own making.
async fn started<C: Cell>(cell: &C) -> Vec<(OrganisationId, u64)> {
    sure(cell.heads().await, "heads")
        .into_iter()
        .filter_map(|(id, head)| head.map(|head| (id, head.get().get())))
        .collect()
}
