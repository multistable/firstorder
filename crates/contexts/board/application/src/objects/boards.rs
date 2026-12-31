// SPDX-License-Identifier: Apache-2.0
//! The boards as a collection, whose objects are boards: what its reads take of the policy, and which of the boards their caller reads, each asked of access's check on the board itself, and never of the organisation, so that a board that is hidden from the caller is told by no read.

use std::collections::BTreeMap;

use access_application::{Grants, Missing};
use wire::Refusal;
use wire::access::{OrganisationId, Permission};
use wire::object::{BoardSpec, Id, InForce};
use wire::policy::{Policy, default_board};

use super::collected::{Collected, On};
use super::no_object;
use crate::act::permitted::asking::Asking;
use crate::act::permitted::unpermitted;
use crate::failed::read_failed;
use crate::in_force::access_failed;

/// A board's spec is what its entry of the policy says of it, and its object's id is the board's.
impl Collected for BoardSpec {
    const COLLECTION: &'static str = BoardSpec::COLLECTION;
    const READ: Permission = Permission::BoardRead;
    const ON: On = On::Board;

    fn taken(policy: Policy) -> BTreeMap<Id, Self> {
        let entries = policy.boards.board.into_iter();
        entries.map(|entry| (entry.id, entry.spec)).collect()
    }

    fn left_out(&self, _: &OrganisationId, id: &Id) -> BTreeMap<String, InForce> {
        let (_, left_out) = self.in_force(id, default_board());
        left_out
    }
}

/// Returns `unit` where the caller of `asking` reads the board `id` as it is configured, by `read`, the permission that a read of its collection asks, on the grants that the unit reads by `access`. The check is asked whether or not the policy states the board, and of one that it does not state as of a closed one.
///
/// # Errors
///
/// `no_object` where the board is hidden from the caller, in the words of one that is not there; `not_permitted` where they see it and do not hold the permission; and `busy` or `bug` where access's store failed.
pub(super) async fn read_on<Unit, G: Grants<Unit>>(
    access: &G,
    unit: Unit,
    asking: &Asking<'_>,
    read: Permission,
    id: &Id,
) -> Result<Unit, Box<Refusal>> {
    let (unit, judged) = asking
        .reads_board(access, unit, read, &id.into())
        .await
        .map_err(|failure| read_failed(access_failed(failure)))?;
    match judged {
        Ok(()) => Ok(unit),
        Err(refused) if refused.missing == Missing::Resource => Err(no_object()),
        Err(refused) => Err(unpermitted(&refused)),
    }
}

/// Returns, of `specs`, those of the boards that the caller of `asking` reads, each judged as [`read_on`] judges one, and nothing of any other.
///
/// # Errors
///
/// `busy` or `bug` where access's store failed.
pub(super) async fn read_of<Unit, G: Grants<Unit>, C: Collected>(
    access: &G,
    mut unit: Unit,
    asking: &Asking<'_>,
    specs: BTreeMap<Id, C>,
) -> Result<BTreeMap<Id, C>, Box<Refusal>> {
    let mut given = BTreeMap::new();
    for (id, spec) in specs {
        let (asked, judged) = asking
            .reads_board(access, unit, C::READ, &(&id).into())
            .await
            .map_err(|failure| read_failed(access_failed(failure)))?;
        unit = asked;
        if judged.is_ok() {
            given.insert(id, spec);
        }
    }
    Ok(given)
}
