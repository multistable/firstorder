// SPDX-License-Identifier: Apache-2.0
//! A member invited, signed in and unbound: each judged on the members as the store reads them under the tokens' lock, and kept in the same unit, so that of two at once the second is judged on what the first kept. The line of the log that access owes is returned, and never appended.

use access_domain::check::{Resource, Target};
use access_domain::sign_in::{
    self, Admitted, Binding, Invitation, InvitationCode, Member, NotAdmitted, NotBound, Proven,
    Returned,
};
use access_ports::{Failure, SignIns};
use wire::Time;
use wire::access::{IdentityUnlinked, Permission};
use wire::board::ActorId;

use crate::check::{Asker, Refused, permitted};

/// Why a member was not invited: nothing was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotInvited {
    /// The check refused whoever asked. It is told before the store is asked for the member, so that nobody who may not manage the members learns from it who is one.
    Refused(Refused),
    /// The actor is no member of the organisation.
    NoMember,
    /// The member is bound to an identity, and signs in by it. They are unbound first, which invites them again.
    Bound,
}

/// Why a member was not unbound: nothing was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotUnbound {
    /// The check refused whoever asked, as it does for [`NotInvited::Refused`].
    Refused(Refused),
    /// The actor is no member of the organisation.
    NoMember,
    /// The member is bound to no identity.
    NotBound,
}

/// Invites `member`, by `asker`, in `unit`, a unit of the board's store that its caller began: keeps an invitation that lasts from the unit's time, in place of the one that the member held, whose code opens nothing from then on; and returns the code of the new one, written from `random`, 32 bytes that its caller drew at random. The code is answered this once, for `asker` to pass on by hand, and nothing answers it again. Whoever asks must be permitted `member.manage` at the organisation.
///
/// # Errors
///
/// [`Failure::Misused`] where the organisation of `asker` is not the store's; and the store's failure, as each of its calls says. The unit is then dropped, as where the member is not invited, and keeps nothing.
pub async fn invite<S: SignIns>(
    store: &S,
    unit: S::Unit,
    asker: &Asker<'_>,
    member: ActorId,
    random: &[u8; 32],
) -> Result<Result<(S::Unit, InvitationCode), NotInvited>, Failure> {
    let (unit, now, found) = match managed(store, unit, asker, member).await? {
        Ok(managed) => managed,
        Err(refused) => return Ok(Err(NotInvited::Refused(refused))),
    };
    let Some(found) = found else {
        return Ok(Err(NotInvited::NoMember));
    };
    match found.binding {
        Binding::Bound(_) => return Ok(Err(NotInvited::Bound)),
        Binding::Uninvited | Binding::Invited(_) => {}
    }
    let (invitation, code) = Invitation::made(random, now);
    let invited = Binding::Invited(invitation);
    let unit = store.keep_binding(unit, member, &invited).await?;
    Ok(Ok((unit, code)))
}

/// Returns who is signed in by what `proven` holds of them, for the request that `returned` holds, in `unit`, a unit of the board's store that its caller began, as the domain's judgement says, at the unit's time; and keeps the binding of a member who signs in for the first time, in place of their invitation. For such a member the answer holds the payload of the line of the log that is owed, `identity.linked`. The members are read under the tokens' lock, so that of two who first sign in as one member at once the second is judged on what the first kept.
///
/// Whoever is not signed in is told one thing for every case of [`NotAdmitted`], which its caller sees to.
///
/// # Errors
///
/// [`Failure::Misused`] where the request names another organisation than the store's; and the store's failure, as each of its calls says. The unit is then dropped, as where nobody is signed in, and keeps nothing.
pub async fn admit<S: SignIns>(
    store: &S,
    unit: S::Unit,
    proven: &Proven,
    returned: &Returned,
) -> Result<Result<(S::Unit, Admitted), NotAdmitted>, Failure> {
    if !store.is_of(&returned.request().organisation) {
        return Err(Failure::Misused(
            "The request to sign in names another organisation than the store's: a person signs in to the organisation that they asked to sign in to.",
        ));
    }
    let unit = store.lock_tokens(unit).await?;
    let (unit, now) = store.now(unit).await?;
    let (unit, members) = store
        .signing_in(unit, proven.identity(), proven.verified())
        .await?;
    let admitted = match sign_in::admit(proven, returned, &members, now) {
        Ok(admitted) => admitted,
        Err(refused) => return Ok(Err(refused)),
    };
    let unit = match admitted.first() {
        Some((bound, _)) => store.keep_binding(unit, admitted.member(), bound).await?,
        None => unit,
    };
    Ok(Ok((unit, admitted)))
}

/// Unbinds `member`, by `asker`, in `unit`, as [`invite`] invites one: keeps an invitation in place of their binding, so that the identity that they were bound to signs them in no more, and ends every browser's sign-in of theirs, so that whoever was signed in by it is signed in no more; and returns the code of the invitation, answered this once, and the payload of the line of the log that is owed for it, `identity.unlinked`. Whoever asks must be permitted `member.manage` at the organisation.
///
/// # Errors
///
/// As [`invite`]'s.
pub async fn unbind<S: SignIns>(
    store: &S,
    unit: S::Unit,
    asker: &Asker<'_>,
    member: ActorId,
    random: &[u8; 32],
) -> Result<Result<(S::Unit, InvitationCode, IdentityUnlinked), NotUnbound>, Failure> {
    let (unit, now, found) = match managed(store, unit, asker, member).await? {
        Ok(managed) => managed,
        Err(refused) => return Ok(Err(NotUnbound::Refused(refused))),
    };
    let Some(found) = found else {
        return Ok(Err(NotUnbound::NoMember));
    };
    let (invitation, code) = Invitation::made(random, now);
    let unbound = match sign_in::unbind(&found, invitation) {
        Ok(unbound) => unbound,
        Err(NotBound) => return Ok(Err(NotUnbound::NotBound)),
    };
    let unit = store.keep_binding(unit, member, unbound.binding()).await?;
    let unit = store.end_sign_ins(unit, member).await?;
    Ok(Ok((unit, code, unbound.owed().clone())))
}

/// Asks whether `asker` may manage the members, and, where they may, locks the tokens in `unit`, and returns the unit's time, read after the lock, and `member` as the store reads them, where they are one; or the check's refusal, before the store is asked for the member.
///
/// # Errors
///
/// [`Failure::Misused`] where the organisation of `asker` is not the store's, before the unit is asked anything; and the store's failure, as its calls say.
async fn managed<S: SignIns>(
    store: &S,
    unit: S::Unit,
    asker: &Asker<'_>,
    member: ActorId,
) -> Result<Result<(S::Unit, Time, Option<Member>), Refused>, Failure> {
    let organisation = Resource {
        organisation: asker.organisation.clone(),
        target: Target::Organisation,
    };
    let manage = [Permission::MemberManage];
    let (unit, judged) = permitted(store, unit, asker, &manage, &organisation).await?;
    if let Err(refused) = judged {
        return Ok(Err(refused));
    }
    let unit = store.lock_tokens(unit).await?;
    let (unit, now) = store.now(unit).await?;
    let (unit, found) = store.of_member(unit, member).await?;
    Ok(Ok((unit, now, found)))
}
