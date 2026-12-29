// SPDX-License-Identifier: Apache-2.0
//! The permit, which only the check makes, and its refusal, which names its step, what is missing and who can grant it.

use std::fmt::{self, Display, Formatter};

use wire::access::Permission;
use wire::board::ActorId;

use super::{Grant, Resource};
use crate::{DefaultRole, Relation};

/// What allowed a permit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Allowed {
    /// A grant of a role that holds the permission.
    Grant(Grant),
    /// A relation to the card that gives it.
    Relation(Relation),
    /// The table of a turn's kind: on its own card, or on its card's board a create or the board's search.
    Kind,
}

/// What the check hands a command where its caller may act: who, which permission, on what, and what allowed it.
///
/// Only the check makes one: no code outside it can build a permit, so no command that takes one runs unchecked. Of these two, the first compiles, since it asks a permit for each value that it holds, and the second, which builds one of the same values, is refused:
///
/// ```
/// use firstorder_access_domain::check::{Allowed, Permit, Resource, Target};
/// use wire::access::Permission;
///
/// fn holds(permit: &Permit) -> bool {
///     permit.actor() == "6f9619ff-8b86-4011-b42d-00c04fc964ff".parse().unwrap()
///         && permit.cited().is_none()
///         && permit.permission() == Permission::CardAccept
///         && *permit.resource()
///             == Resource { organisation: "acme".parse().unwrap(), target: Target::Organisation }
///         && *permit.allowed() == Allowed::Kind
/// }
/// ```
///
/// ```compile_fail,E0451
/// use firstorder_access_domain::check::{Allowed, Permit, Resource, Target};
/// use wire::access::Permission;
///
/// let forged = Permit {
///     actor: "6f9619ff-8b86-4011-b42d-00c04fc964ff".parse().unwrap(),
///     cited: None,
///     permission: Permission::CardAccept,
///     resource: Resource { organisation: "acme".parse().unwrap(), target: Target::Organisation },
///     allowed: Allowed::Kind,
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Permit {
    /// The caller's actor.
    pub(super) actor: ActorId,
    /// The person whose words the caller cited, where it was checked as them.
    pub(super) cited: Option<ActorId>,
    /// The permission.
    pub(super) permission: Permission,
    /// What it was asked on.
    pub(super) resource: Resource,
    /// What allowed it.
    pub(super) allowed: Allowed,
}

impl Permit {
    /// Returns the caller's actor.
    #[must_use]
    pub const fn actor(&self) -> ActorId {
        self.actor
    }

    /// Returns the person whose words the caller cited, where the check took it as them.
    #[must_use]
    pub const fn cited(&self) -> Option<ActorId> {
        self.cited
    }

    /// Returns the permission.
    #[must_use]
    pub const fn permission(&self) -> Permission {
        self.permission
    }

    /// Returns what the permission was asked on.
    #[must_use]
    pub const fn resource(&self) -> &Resource {
        &self.resource
    }

    /// Returns what allowed it.
    #[must_use]
    pub const fn allowed(&self) -> &Allowed {
        &self.allowed
    }
}

/// The step of a check: the four that it takes, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The caller and the resource are of one organisation, and the caller may see the resource, or is given the very permission that is asked by a relation to a card that is hidden from them.
    Organisation,
    /// The caller's credential allows the permission.
    Ceiling,
    /// Where the permission is personal, the act is a person's own.
    Personal,
    /// A grant or a relation gives the permission.
    Given,
}

/// Writes the step's one word, as a log line names it.
impl Display for Step {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Organisation => "organisation",
            Self::Ceiling => "ceiling",
            Self::Personal => "personal",
            Self::Given => "given",
        })
    }
}

/// What a refused caller lacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    /// The resource, to this caller: it is of another organisation, or on a board that the caller may read neither as granted nor through a relation to the card. It is refused as an unknown one is, so that the refusal tells nothing.
    Resource,
    /// The turn's own card: a turn acts on its own card alone, and another card of its own board is refused as not its own, before any other reason.
    OwnCard,
    /// A credential whose ceiling holds the permission.
    Ceiling,
    /// A live attempt, which the code `not_live` answers: a turn whose attempt has ended acts no more, whatever it asks or cites, but where its command to another card is refused first, as not its own.
    NotLive,
    /// A person's own act.
    OwnAct,
    /// A grant or a relation that gives the permission.
    Grant,
    /// The permission, at the place of a grant that would give a role which holds it.
    Exceeds,
    /// A place where the role may be given: the organisation's roles are given at the organisation alone, and every role at the organisation or at a board.
    Place,
}

/// Writes what is missing in one word, as a refusal's details name it.
impl Display for Missing {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Resource => "resource",
            Self::OwnCard => "own_card",
            Self::Ceiling => "ceiling",
            Self::NotLive => "not_live",
            Self::OwnAct => "own_act",
            Self::Grant => "grant",
            Self::Exceeds => "exceeds",
            Self::Place => "place",
        })
    }
}

/// A refusal of the check: its step, the permission, what is missing, and the roles whose holders can grant what is missing. A person answers it, by a grant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Denied {
    /// The step that refused.
    pub step: Step,
    /// The permission that was asked, or that a grant would exceed.
    pub permission: Permission,
    /// What is missing.
    pub missing: Missing,
    /// The roles whose holders can give a grant that would allow it; none where no grant would.
    pub ask: Vec<DefaultRole>,
}
