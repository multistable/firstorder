// SPDX-License-Identifier: Apache-2.0
//! The making of an organisation: its row, the platform's actor, its agents' and its first member, in one unit, which its caller finishes; and the first admin's grant, in the same unit.

use access_domain::DefaultRole;
use access_ports::{Failure, NewOrganisation, Organisation, Store};
use wire::access::{At, GrantGiven, GrantId, Kind, To};
use wire::board::ActorId;

/// What became of an organisation that a use case was asked to make, with `T`, what the use case hands on of one that it made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Made<T> {
    /// The organisation was made.
    New(T),
    /// An organisation of the id was kept already, and was not removed: nothing was written.
    Kept,
    /// An organisation of the id was removed: its id is never given again, and nothing was written.
    Removed,
}

/// The actors that an organisation is made with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Founders {
    /// The platform's actor.
    pub platform: ActorId,
    /// The actor of the person named first in it, its first member.
    pub first: ActorId,
    /// The actor of the agents that build.
    pub build: ActorId,
    /// The actor of the agents that investigate.
    pub investigate: ActorId,
}

/// Makes the organisation `new` of `store`, the organisation that the store was built for, in `unit`, which its caller began bound to no organisation, and which its caller finishes: its row, and then, bound to its id, the platform's actor, the actor of the agents of each kind (of session) and the actor of the person named first in it, each kept with the id that `ids` gives where the store keeps none, and that person's membership. It hands back the unit with the actors as the store keeps them, so that what a context above writes of the new organisation is kept with it, or not at all. Where an organisation of the id is kept already, removed or not, it writes nothing, and drops the unit.
///
/// # Errors
///
/// The store's failure, as each of its calls says; the unit is then dropped, and keeps nothing.
pub async fn make_organisation<S: Store>(
    store: &S,
    unit: S::Unit,
    new: &NewOrganisation,
    ids: Founders,
) -> Result<Made<(S::Unit, Founders)>, Failure> {
    let (unit, kept) = store.organisation(unit).await?;
    match kept {
        Organisation::New => {}
        Organisation::Kept => return Ok(Made::Kept),
        Organisation::Removed => return Ok(Made::Removed),
    }
    let (unit, platform) = store.platform(unit, ids.platform).await?;
    let (unit, build) = store.agent(unit, Kind::Build, ids.build).await?;
    let (unit, investigate) = store
        .agent(unit, Kind::Investigate, ids.investigate)
        .await?;
    let (unit, first) = store.actor(unit, &new.first, ids.first).await?;
    let unit = store.member(unit, first).await?;
    let founders = Founders {
        platform,
        first,
        build,
        investigate,
    };
    Ok(Made::New((unit, founders)))
}

/// Gives the person named first in a new organisation the role `admin` at the organisation, by the grant `id`, in `unit`, in which [`make_organisation`] made it with `founders`. The platform's actor gives it, and nobody is judged, since a new organisation holds no grant that a giver could be judged on. It answers the line that access owes the log, `grant.given`, for its caller to append in the unit.
///
/// # Errors
///
/// The store's failure, as each of its calls says; the unit is then dropped, and keeps nothing.
pub async fn give_first_admin<S: Store>(
    store: &S,
    unit: S::Unit,
    founders: Founders,
    id: GrantId,
) -> Result<(S::Unit, GrantGiven), Failure> {
    let role = DefaultRole::Admin
        .id()
        .parse()
        .map_err(|refusal: wire::Refusal| Failure::Corrupt(refusal.to_string()))?;
    let given = GrantGiven {
        grant: id,
        to: To::Member(founders.first).into(),
        role,
        at: At::Organisation.into(),
    };
    let unit = store.lock_grants(unit).await?;
    let unit = store.keep_grant(unit, &given, founders.platform).await?;
    Ok((unit, given))
}
