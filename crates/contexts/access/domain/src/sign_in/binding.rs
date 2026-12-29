// SPDX-License-Identifier: Apache-2.0
//! The binding of a member to the one identity by which they sign in: made when they first sign in, by their verified address and their invitation's code; asked alone from then on; and undone when an admin unbinds them.
//!
//! An issuer may give a person's address to someone else, and never their subject. So an address finds a member once, and the identity ever after.

use wire::Time;
use wire::board::ActorId;

use super::claims::{Identity, Issuer, Proven};
use super::invitation::Invitation;
use super::request::Returned;
use crate::Email;

/// Where the binding (of a member) stands. A member who is bound holds no invitation, so that no code is taken twice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Binding {
    /// They are not bound, and were not invited.
    Uninvited,
    /// They are not bound, and may be, by this invitation.
    Invited(Invitation),
    /// They are bound to this identity, by which alone they sign in.
    Bound(Identity),
}

/// A member (of an organisation), as signing in asks of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// The actor that they are.
    pub actor: ActorId,
    /// Their address.
    pub address: Email,
    /// Where their binding stands.
    pub binding: Binding,
}

/// What the line of the log says that is owed for a member who was bound. It never holds the subject, since the log is kept for good and what names a person leaves with their row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Linked {
    /// The member.
    pub member: ActorId,
    /// The issuer that knows them by the identity.
    pub issuer: Issuer,
}

/// What the line of the log says that is owed for a member who was unbound, which never holds the subject either.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unlinked {
    /// The member.
    pub member: ActorId,
    /// The issuer that knew them by the identity.
    pub issuer: Issuer,
}

/// Who is signed in, and what is to be kept of it.
///
/// Only [`admit`] makes one: no code outside it can build it, so nobody is taken for signed in who was not judged. Of these two, the first compiles, since it reads the member of one that it is given, and the second, which builds one of a member, is refused:
///
/// ```
/// use firstorder_access_domain::sign_in::Admitted;
/// use wire::board::ActorId;
///
/// fn read(admitted: &Admitted) -> ActorId {
///     admitted.member()
/// }
/// ```
///
/// ```compile_fail,E0451
/// use firstorder_access_domain::sign_in::Admitted;
/// use wire::board::ActorId;
///
/// fn forged(member: ActorId) -> Admitted {
///     Admitted { member, first: None }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Admitted {
    /// The member who is signed in.
    member: ActorId,
    /// What is to be kept of a member who signs in for the first time.
    first: Option<(Binding, Linked)>,
}

impl Admitted {
    /// Returns the member who is signed in.
    #[must_use]
    pub const fn member(&self) -> ActorId {
        self.member
    }

    /// Returns, for a member who signs in for the first time, their binding from now on, to keep in place of the one that they had, and the line that is owed; none for a member who was bound already, of whom nothing changes.
    #[must_use]
    pub const fn first(&self) -> Option<&(Binding, Linked)> {
        self.first.as_ref()
    }
}

/// Why whoever proved an identity is not signed in, in the order in which it is judged. No case holds a value.
///
/// Every case but [`NotAdmitted::Unverified`] depends on who is a member. They are apart for the program's own record, and whoever asked is told one thing for all of them: otherwise somebody who was given an address would learn that a member had it before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotAdmitted {
    /// The issuer does not say that it verified the person's address.
    Unverified,
    /// No member has the address.
    NoMember,
    /// The member who has the address is bound to another identity.
    BoundToAnother,
    /// The member who has the address was not invited.
    NotInvited,
    /// The request showed no code, or another than that of the member's invitation.
    Code,
    /// The member's invitation has ended.
    CodeEnded,
}

/// Returns who is signed in by the identity that `proven` holds, at `at`, among `members`: those of the organisation of the request that `returned` holds, whom its store finds by that identity or by the address that was verified.
///
/// At most one member of an organisation has an address, since an address is one actor's, and at most one is bound to an identity; so the order of `members` changes no answer. The second is what the store of the bindings is designed to hold, and no store keeps a binding yet. It is designed to hold one thing more, which cannot be judged here: of two who first sign in as one member at once, each is answered as bound, and one binding is to be kept and the other person refused.
///
/// The identity is asked first, and settles it: where a member is bound to it, neither the address nor the code is looked at.
///
/// # Errors
///
/// The first case of [`NotAdmitted`] that holds, where no member is bound to the identity.
pub fn admit(
    proven: &Proven,
    returned: &Returned<'_>,
    members: &[Member],
    at: Time,
) -> Result<Admitted, NotAdmitted> {
    let bound = Binding::Bound(proven.identity().clone());
    if let Some(known) = members.iter().find(|member| member.binding == bound) {
        return Ok(Admitted {
            member: known.actor,
            first: None,
        });
    }
    let address = proven.verified().ok_or(NotAdmitted::Unverified)?;
    let member = members
        .iter()
        .find(|member| &member.address == address)
        .ok_or(NotAdmitted::NoMember)?;
    let invitation = match &member.binding {
        Binding::Bound(_) => return Err(NotAdmitted::BoundToAnother),
        Binding::Uninvited => return Err(NotAdmitted::NotInvited),
        Binding::Invited(invitation) => invitation,
    };
    if returned.request().invitation != Some(invitation.code) {
        return Err(NotAdmitted::Code);
    }
    if at >= invitation.ends {
        return Err(NotAdmitted::CodeEnded);
    }
    let owed = Linked {
        member: member.actor,
        issuer: proven.identity().issuer.clone(),
    };
    Ok(Admitted {
        member: member.actor,
        first: Some((bound, owed)),
    })
}

/// A member who was unbound, and what is to be kept of it.
///
/// Only [`unbind`] makes one: no code outside it can build it. Of these two, the first compiles, since it reads what one that it is given holds, and the second, which builds one of the same, is refused:
///
/// ```
/// use firstorder_access_domain::sign_in::{Binding, Unbound, Unlinked};
///
/// fn read(unbound: &Unbound) -> (&Binding, &Unlinked) {
///     (unbound.binding(), unbound.owed())
/// }
/// ```
///
/// ```compile_fail,E0451
/// use firstorder_access_domain::sign_in::{Binding, Unbound, Unlinked};
///
/// fn forged(binding: Binding, owed: Unlinked) -> Unbound {
///     Unbound { binding, owed }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unbound {
    /// Their binding from now on, to keep in place of the one that they had.
    binding: Binding,
    /// The line that is owed.
    owed: Unlinked,
}

impl Unbound {
    /// Returns their binding from now on, to keep in place of the one that they had.
    #[must_use]
    pub const fn binding(&self) -> &Binding {
        &self.binding
    }

    /// Returns the line that is owed.
    #[must_use]
    pub const fn owed(&self) -> &Unlinked {
        &self.owed
    }
}

/// Why a member is not unbound: they are not bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotBound;

/// Returns `member` unbound, and invited again by `invitation`, which was made for this, so that they, or whoever has their address and its code, are bound next.
///
/// Whether whoever asks may unbind a member is for the check of a permission, which the caller asks first.
///
/// # Errors
///
/// [`NotBound`] where `member` is not bound.
pub fn unbind(member: &Member, invitation: Invitation) -> Result<Unbound, NotBound> {
    match &member.binding {
        Binding::Uninvited | Binding::Invited(_) => Err(NotBound),
        Binding::Bound(identity) => Ok(Unbound {
            binding: Binding::Invited(invitation),
            owed: Unlinked {
                member: member.actor,
                issuer: identity.issuer.clone(),
            },
        }),
    }
}
