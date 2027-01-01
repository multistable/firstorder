// SPDX-License-Identifier: Apache-2.0
//! An organisation made with its log and its policy: access's rows of it, the default policy as its number 1, the files that its maker gives it as the next, its first admin's grant and first token, and the first two lines of its log, in one unit.

use std::collections::BTreeMap;
use std::slice;

use access_application::{
    First, Founders, Made, NewOrganisation, Token, When, first_token, give_first_admin,
};
use board_ports::{Failure, Line, Store};
use wire::access::{Caller, GrantId, OrgCreated, OrganisationId};
use wire::log::Event;
use wire::policy::default_policy;

use crate::in_force::access_failed;
use crate::policy::keep_files_in;

/// An organisation to make whole, with the ids that its maker draws for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Making {
    /// Its own id.
    pub organisation: OrganisationId,
    /// What it is made from: the person named first in it.
    pub new: NewOrganisation,
    /// The ids of the platform's actor, of the agents' and of that person's, where access keeps none.
    pub ids: Founders,
    /// The id of the grant that makes that person its first admin.
    pub grant: GrantId,
    /// The policy files that it is given, each file's text under its name, kept after the default where they differ from it; none where the default alone is its policy.
    pub policy: Option<BTreeMap<String, String>>,
    /// The first token of that person, of this organisation; none where none is kept.
    pub token: Option<Token>,
}

/// What became of an organisation that [`make_organisation`] was asked to make whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MadeWhole<T> {
    /// It was made, and what its maker answers of it.
    New(T),
    /// An organisation of the id is kept already, and nothing was written.
    Kept,
    /// The organisation of the id was removed, whose id is never given again, and nothing was written.
    Removed,
    /// The id holds a policy already and no organisation, and nothing was written, so that the policy stays the one in force.
    PolicyKept,
}

/// Makes the organisation of `making` in `unit`, which its caller began bound to no organisation, and which its caller finishes: by access's use cases on `access`, its row, the platform's actor, the agents' and the person named first in it, a member and its first admin, with the first token that `making` gives them; and on `board`, the default policy, which is its number 1, the files that `making` gives, as the next policy where they differ from the default, and the first lines of its log, which make its head: `org.created`, and then the grant's `grant.given`. Neither line names a card; the platform's actor does both, through the engine's door, and the policy 1 judges them, whatever files follow it. It hands back the unit with the first line's payload. Where an organisation of the id is kept already, removed or not, or the id holds a policy with none, it drops the unit, which then keeps nothing.
///
/// # Errors
///
/// [`Failure::Misused`] where `access` or `board` is another organisation's store, where the token names another organisation, and for files that do not read as a policy; and either store's failure, access's read as the board's case of the same name. The unit is then dropped, and keeps nothing.
pub async fn make_organisation<S, A>(
    board: &S,
    access: &A,
    unit: S::Unit,
    making: &Making,
) -> Result<MadeWhole<(S::Unit, OrgCreated)>, Failure>
where
    S: Store,
    A: access_application::Store<Unit = S::Unit>,
{
    if !access.is_of(&making.organisation) {
        return Err(Failure::Misused(
            "The organisation to make is not the store's: a store makes its own alone.",
        ));
    }
    let made = access_application::make_organisation(access, unit, &making.new, making.ids)
        .await
        .map_err(access_failed)?;
    let (unit, founders) = match made {
        Made::New(made) => made,
        Made::Kept => return Ok(MadeWhole::Kept),
        Made::Removed => return Ok(MadeWhole::Removed),
    };
    let unit = board.lock_policy(unit).await?;
    let (unit, kept) = board.policy(unit).await?;
    if kept.is_some() {
        return Ok(MadeWhole::PolicyKept);
    }
    let (unit, policy) = board.keep_policy(unit, &default_policy()).await?;
    let unit = match &making.policy {
        Some(files) => keep_files_in(board, unit, files).await?.0,
        None => unit,
    };
    let (unit, given) = give_first_admin(access, unit, founders, making.grant)
        .await
        .map_err(access_failed)?;
    let unit = match &making.token {
        Some(token) => keep_first_token(access, unit, making, founders, token).await?,
        None => unit,
    };
    let (unit, _) = board.now(unit).await?;
    let created = OrgCreated {
        organisation: making.organisation.clone(),
        admin: founders.first,
    };
    let platform = Caller::Platform {
        actor: founders.platform,
    };
    let line = |event| Line {
        card: None,
        event,
        actor: founders.platform,
        via: platform.via(),
        policy,
        cause: None,
    };
    let lines = [
        line(Event::OrgCreated(created.clone())),
        line(Event::GrantGiven(given)),
    ];
    let (unit, _) = board.append(unit, &lines).await?;
    Ok(MadeWhole::New((unit, created)))
}

/// Keeps `token` for the person named first in the organisation of `making`, in `unit`, in which it is made with `founders`, by access's use case, and hands the unit back. It asks for no other token of theirs, since a new organisation holds none.
///
/// # Errors
///
/// [`Failure::Misused`] where the token names another organisation, or none was kept, which nothing here leads to; and access's store's failure, read as the board's case of the same name. The unit is then dropped, and keeps nothing.
async fn keep_first_token<A: access_application::Store>(
    access: &A,
    unit: A::Unit,
    making: &Making,
    founders: Founders,
    token: &Token,
) -> Result<A::Unit, Failure> {
    let first = slice::from_ref(&making.new.first);
    let (unit, kept) = first_token(access, unit, first, When::Always, founders.first, token)
        .await
        .map_err(access_failed)?;
    match kept {
        First::Kept(_) => Ok(unit),
        First::Held | First::NoOwner => Err(Failure::Misused(
            "No first token was kept, though one was asked for whatever else is held.",
        )),
    }
}
