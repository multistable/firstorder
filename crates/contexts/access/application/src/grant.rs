// SPDX-License-Identifier: Apache-2.0
//! A grant given and a grant revoked: each judged on the grants that its caller holds, read under the grants' lock, before anything is written, then its row, and the line of the log that access owes for it, returned and never appended. And who holds `admin` at the organisation, read outside any unit.

use std::collections::BTreeSet;

use access_domain::DefaultRole;
use access_domain::check::{Board, CallerGrants, Grant, Resource, Target};
use access_ports::{Failure, FoundGrant, Store};
use wire::Open;
use wire::access::{
    At, Caller, GrantGiven, GrantId, GrantRevoked, OrganisationId, Permission, RoleId, To,
};
use wire::board::ActorId;

use crate::check::{Asked, Refused, by_being_one, check};

/// Where a grant gives its role: at the organisation, or at one board, as its caller knows the board. Access keeps no board, so its caller answers for the board: that there is one of its id, and whether it is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// The organisation, and so every board of it.
    Organisation,
    /// One board, and no other.
    Board(Board),
}

impl Place {
    /// Returns the place as a grant's line names it.
    fn at(&self) -> At {
        match self {
            Self::Organisation => At::Organisation,
            Self::Board(board) => At::Board(board.id.clone()),
        }
    }

    /// Returns the place as the check is asked on it, in `organisation`.
    fn resource(&self, organisation: &OrganisationId) -> Resource {
        Resource {
            organisation: organisation.clone(),
            target: match self {
                Self::Organisation => Target::Organisation,
                Self::Board(board) => Target::Board(board.clone()),
            },
        }
    }
}

/// A grant to give.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewGrant {
    /// Its id, which its giver makes.
    pub id: GrantId,
    /// The member (of the organisation) whom it gives its role to. Its caller answers for the actor being one.
    pub member: ActorId,
    /// The role, by its id.
    pub role: RoleId,
    /// Where it gives it.
    pub place: Place,
}

/// Why a grant was not given: nothing was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotGiven {
    /// The check refused its giver.
    Refused(Refused),
    /// No default role has the id of its role, so what it would give cannot be judged.
    UnknownRole,
}

/// Why a grant was not revoked: nothing was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotRevoked {
    /// The check refused whoever would revoke it. It is told before the store is asked for the grant, or once the grant's role is known, so that nobody who may revoke nothing at the place learns which grants there are.
    Refused(Refused),
    /// No grant of the id is kept at the place.
    NotKept,
    /// The grant was revoked already, and stays so.
    Revoked,
    /// No default role has the id of the grant's role, as where a newer release gave it, so what it gives cannot be judged.
    UnknownRole,
}

/// Gives the grant `new`, by `caller`, whose credential names `organisation`, in `unit`, a unit of the board's store that its caller began, and finishes with the line of the log that access owes: `grant.given`, returned, and appended by nobody here. The grants are locked first, and the giver is judged on theirs as the lock leaves them, so that of two givers at once the second is judged on what the first kept: they must be permitted `grant.give` at the place, and hold there every permission of the role; and an organisation's role is given at the organisation alone.
///
/// The caller answers for the board of the place, and for the member. An extension is refused, since no grant is kept for one yet; an automation is judged on the grant that it holds by being one.
///
/// # Errors
///
/// [`Failure::Misused`] where `organisation` is not the store's; and the store's failure, as each of its calls says, `Corrupt` among them where the member is none or the id is kept already. The unit is then dropped, as where the grant is not given, and keeps nothing.
pub async fn give<S: Store>(
    store: &S,
    unit: S::Unit,
    caller: &Caller,
    organisation: &OrganisationId,
    new: &NewGrant,
) -> Result<Result<(S::Unit, GrantGiven), NotGiven>, Failure> {
    let (unit, asker) = asking(store, unit, caller, organisation).await?;
    let Some(role) = DefaultRole::read(&new.role) else {
        return Ok(Err(NotGiven::UnknownRole));
    };
    let place = new.place.resource(organisation);
    let permit = match check(&asker, Asked::Give(role), &place) {
        Ok(permit) => permit,
        Err(refused) => return Ok(Err(NotGiven::Refused(refused))),
    };
    let given = GrantGiven {
        grant: new.id,
        to: To::Member(new.member).into(),
        role: new.role.clone(),
        at: new.place.at().into(),
    };
    let unit = store.keep_grant(unit, &given, permit.actor()).await?;
    Ok(Ok((unit, given)))
}

/// Revokes the grant `id`, which stands at `place`, by `caller`, whose credential names `organisation`, in `unit`, as [`give`] gives one: under the grants' lock, judged first, and with the line that access owes, `grant.revoked`, returned. Whoever could give the grant there may revoke it: they must be permitted `grant.revoke` at the place, and hold there every permission of its role. The grant is kept, as revoked.
///
/// The caller answers for the board of the place, as it does for a grant given. A grant of the id that stands at another place is not kept at this one, so that its place is told to nobody who asked at another.
///
/// # Errors
///
/// As [`give`]'s, but that no member and no id are told by a failure.
pub async fn revoke<S: Store>(
    store: &S,
    unit: S::Unit,
    caller: &Caller,
    organisation: &OrganisationId,
    id: GrantId,
    place: &Place,
) -> Result<Result<(S::Unit, GrantRevoked), NotRevoked>, Failure> {
    let (unit, asker) = asking(store, unit, caller, organisation).await?;
    let resource = place.resource(organisation);
    let may = Asked::Permission(Permission::GrantRevoke);
    if let Err(refused) = check(&asker, may, &resource) {
        return Ok(Err(NotRevoked::Refused(refused)));
    }
    let (unit, found) = store.grant(unit, id).await?;
    let here = Open::Known(place.at());
    let given = match found {
        FoundGrant::Live(given) if given.at == here => given,
        FoundGrant::Revoked(given) if given.at == here => return Ok(Err(NotRevoked::Revoked)),
        FoundGrant::NotKept | FoundGrant::Live(_) | FoundGrant::Revoked(_) => {
            return Ok(Err(NotRevoked::NotKept));
        }
    };
    let Some(role) = DefaultRole::read(&given.role) else {
        return Ok(Err(NotRevoked::UnknownRole));
    };
    let permit = match check(&asker, Asked::Revoke(role), &resource) {
        Ok(permit) => permit,
        Err(refused) => return Ok(Err(NotRevoked::Refused(refused))),
    };
    let unit = store.revoke_grant(unit, id, permit.actor()).await?;
    Ok(Ok((unit, GrantRevoked { grant: id })))
}

/// Returns who holds `admin` at the organisation by a grant that is not revoked, each once, in the order in which each was first given such a grant, and of those given at one time, by their grants' ids. It reads the grants outside any unit, and takes no lock. No other grant is read here, not `admin` at one board either: whoever asks judges by one role (of a person) on every board, and what a default role gives at one board has no place in it.
///
/// # Errors
///
/// The store's failure: [`Failure::Corrupt`] where any grant of the organisation does not read.
pub async fn admins<S: Store>(store: &S) -> Result<Vec<ActorId>, Failure> {
    let live = store.live_grants().await?;
    let mut listed = BTreeSet::new();
    Ok(live
        .iter()
        .filter_map(admin)
        .filter(|admin| listed.insert(*admin))
        .collect())
}

/// Returns the member whom `given` gives `admin` at the organisation, where it is that grant.
fn admin(given: &GrantGiven) -> Option<ActorId> {
    match (&given.to, &given.at) {
        (Open::Known(To::Member(member)), Open::Known(At::Organisation))
            if DefaultRole::read(&given.role) == Some(DefaultRole::Admin) =>
        {
            Some(*member)
        }
        (Open::Known(_) | Open::Unknown(_), Open::Known(_) | Open::Unknown(_)) => None,
    }
}

/// Locks the grants in `unit`, and returns `caller`, of `organisation`, as the check is handed them, with the grants that are theirs as the lock leaves them. The store is asked for none of an automation's, which holds one alone, by being one.
///
/// # Errors
///
/// [`Failure::Misused`] where `organisation` is not the store's, before the unit is asked anything; and the store's failure, as its calls say.
async fn asking<S: Store>(
    store: &S,
    unit: S::Unit,
    caller: &Caller,
    organisation: &OrganisationId,
) -> Result<(S::Unit, CallerGrants), Failure> {
    if !store.is_of(organisation) {
        return Err(Failure::Misused(
            "The caller who gives or revokes a grant is of another organisation than the store's: a grant is given and revoked in its caller's organisation alone.",
        ));
    }
    let actor = *caller.actor();
    let unit = store.lock_grants(unit).await?;
    let (unit, grants) = if let Some(grant) = by_being_one(caller) {
        (unit, vec![grant])
    } else {
        let (unit, lines) = store.grants(unit, actor).await?;
        let theirs = lines
            .iter()
            .filter_map(|line| Grant::of(line, To::Member(actor)));
        (unit, theirs.collect())
    };
    let asker = CallerGrants {
        caller: caller.clone(),
        organisation: organisation.clone(),
        grants,
        declared: BTreeSet::new(),
        cited: None,
        board: None,
    };
    Ok((unit, asker))
}
