// SPDX-License-Identifier: Apache-2.0
//! The one invitation that no caller asks for, and that no check judges: whoever runs the program makes it on the database, since nobody of the organisation could invite its first admin.

use access_domain::Email;
use access_domain::sign_in::{Binding, Invitation, InvitationCode};
use access_ports::{Failure, SignIns};
use wire::Time;
use wire::board::ActorId;

/// A member who was invited by whoever runs the program, with what is told of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invited {
    /// Who they are, as an actor of the organisation.
    pub member: ActorId,
    /// The code of their invitation, answered this once.
    pub code: InvitationCode,
    /// Their address, beside which alone the code signs them in.
    pub address: Email,
    /// When the invitation ends.
    pub ends: Time,
}

/// Why [`invite_unjudged`] did not invite a member: nothing was written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Uninvitable {
    /// The organisation is not there: the store keeps none, or it was removed.
    NoOrganisation,
    /// Nobody was found to invite, or the actor who was is no member of the organisation, as neither an automation nor the platform is.
    NoMember,
    /// The member is bound to an identity, and signs in by it. An admin of the organisation unbinds them first, which invites them again.
    Bound,
}

/// Invites `member`, an actor of the organisation of `store`, or nobody where its caller found none, in `unit`, a unit of the board's store that its caller began, and which its caller finishes, by whoever runs the program: keeps an invitation that lasts from the unit's time, in place of the one that the member held, whose code opens nothing from then on; and returns the code of the new one, written from `random`, 32 bytes that its caller drew at random, with the member, their address and when it ends.
///
/// The organisation is judged first, and the member after it, so that a caller who found nobody is told where that is for want of an organisation.
///
/// It is asked by no caller of the organisation's, and so nobody is judged here: whoever holds an address of the database asks, as the database role that it names, the migrations' or the callers', and either may write the same rows already. Only the program's own command calls it; a caller invites by [`invite`](crate::invite), which asks the check.
///
/// # Errors
///
/// The store's failure, as each of its calls says: [`Failure::Corrupt`] where the members hold an actor who is no person. The unit is then dropped, as where the member is not invited, and keeps nothing.
pub async fn invite_unjudged<S: SignIns>(
    store: &S,
    unit: S::Unit,
    member: Option<ActorId>,
    random: &[u8; 32],
) -> Result<Result<(S::Unit, Invited), Uninvitable>, Failure> {
    let unit = store.lock_tokens(unit).await?;
    let (unit, now) = store.now(unit).await?;
    let (unit, is_there) = store.organisation_is_there(unit).await?;
    if !is_there {
        return Ok(Err(Uninvitable::NoOrganisation));
    }
    let Some(member) = member else {
        return Ok(Err(Uninvitable::NoMember));
    };
    let (unit, found) = store.of_member(unit, member).await?;
    let Some(found) = found else {
        return Ok(Err(Uninvitable::NoMember));
    };
    match found.binding {
        Binding::Bound(_) => return Ok(Err(Uninvitable::Bound)),
        Binding::Uninvited | Binding::Invited(_) => {}
    }
    let (invitation, code) = Invitation::made(random, now);
    let ends = invitation.ends;
    let invited = Binding::Invited(invitation);
    let unit = store.keep_binding(unit, member, &invited).await?;
    let address = found.address;
    Ok(Ok((
        unit,
        Invited {
            member,
            code,
            address,
            ends,
        },
    )))
}
