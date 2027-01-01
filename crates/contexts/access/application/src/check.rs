// SPDX-License-Identifier: Apache-2.0
//! The check (of a permission) as access's use cases ask it: the one file outside access's domain that asks it in what the program runs, which writes the one log line of a refused check, and hands up a refusal of its own.
//!
//! A context above asks it of whoever sends a command by [`permitted`], on the grants that the command's unit reads; and by [`holding`] it learns what a caller holds, to tell them of it, which refuses nothing and writes no line.

use std::collections::{BTreeMap, BTreeSet};

use access_domain::check::{self, CallerGrants, Denied, Grant, Missing, Permit, Resource, Step};
use access_domain::{DefaultRole, automations_grant, declares, role};
use access_ports::{Failure, Grants};
use wire::access::{At, Caller, OrganisationId, Permission, Role, To, Turn};
use wire::board::{ActorId, BoardId};

/// What is asked of the check.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Asked {
    /// Whether the caller may do one permission.
    Permission(Permission),
    /// Whether the caller may give a grant of one role.
    Give(DefaultRole),
    /// Whether the caller may revoke a grant of one role.
    Revoke(DefaultRole),
}

/// A refusal of the check, made from its parts, whose one log line is written already: whoever answers it to a caller writes no second one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// The step that refused.
    pub step: Step,
    /// The permission that was asked, or that a grant would exceed.
    pub permission: Permission,
    /// What is missing.
    pub missing: Missing,
    /// The roles whose holders can give a grant that would allow it; none where no grant would.
    pub ask: Vec<DefaultRole>,
}

/// Returns whether `asker` may do `what` it asks on `resource`: the check's permit; or its refusal, once one log line at `info` is written of it, the event `access.decision`, which names the caller's organisation and actor, and the permission and the step of the refusal, and nothing else. An allowed check writes no log line.
///
/// # Errors
///
/// The refusal, as the check, or the judgement of a grant's giving or revoking, says.
pub(crate) fn check(
    asker: &CallerGrants,
    what: Asked,
    resource: &Resource,
) -> Result<Permit, Refused> {
    let judged = match what {
        Asked::Permission(permission) => check::check(asker, permission, resource),
        Asked::Give(role) => check::give(asker, role, resource),
        Asked::Revoke(role) => check::revoke(asker, role, resource),
    };
    judged.map_err(|denied| {
        let Denied {
            step,
            permission,
            missing,
            ask,
        } = denied;
        tracing::info!(
            event = "access.decision",
            outcome = "refused",
            org = %asker.organisation,
            actor = %asker.caller.actor(),
            permission = %permission,
            step = %step
        );
        Refused {
            step,
            permission,
            missing,
            ask,
        }
    })
}

/// What a caller holds, as one unit read it: their grants, with all else that the check reads of them. It is for telling the caller what they may do, and judges no act: what they then send is asked of [`permitted`], which reads their grants again and writes the log line of a refusal.
#[derive(Clone, Debug)]
pub struct Holding(CallerGrants);

impl Holding {
    /// Returns whether the check gives the caller `permission` on `resource`, by the same four steps as it judges their command. No log line is written where it does not, since nobody asked to act and nobody is refused.
    #[must_use]
    pub fn holds(&self, permission: Permission, resource: &Resource) -> bool {
        check::check(&self.0, permission, resource).is_ok()
    }

    /// Returns the widest role that the caller's grants give them on the board that holds `resource`, or at the organisation where no board does; none where no grant gives them anything there.
    #[must_use]
    pub fn role(&self, resource: &Resource) -> Option<DefaultRole> {
        check::widest(&self.0, resource)
    }
}

/// Whoever sends a command to a context above, as that context knows them: all that the check reads of them but their grants, which [`permitted`] and [`holding`] read themselves.
#[derive(Clone, Debug)]
pub struct Asker<'a> {
    /// The organisation that the caller's credential names.
    pub organisation: &'a OrganisationId,
    /// The caller.
    pub caller: &'a Caller,
    /// The role (of a person) of each person whom the policy's people file lists, as [`roles`](access_domain::roles) reads it, and of nobody else: whoever holds `admin` by a grant and is not listed is not among them. Whoever asks answers for that, since nothing here tells a role that a grant gave from one that the file gives.
    pub listed: &'a BTreeMap<ActorId, Role>,
    /// The board of a turn's own card.
    pub board: Option<BoardId>,
}

/// Returns whether `asker` may do every one of `permissions` on `resource`, or the check's refusal of the first that it may not: judged on the grants of the caller's person that are not revoked as `unit` reads them, beside the grant that the policy's people file implies: at the organisation, the default role of the name of their role there, and a guest's for whoever it does not list. The grants are read without their lock, so that no command waits for a grant's giving: one revoked by a unit that ends after this read still counts for the command. An automation is judged on the one grant that it holds by being one, and the store is asked for none of its own. A turn declares what its kind does, and an extension nothing, since none says yet what it declares.
///
/// # Errors
///
/// [`Failure::Misused`] where the caller's organisation is not `store`'s, or `permissions` holds none, since a command that asks nothing is permitted nothing, before the unit is asked anything; and the store's failure, as its calls say.
pub async fn permitted<Unit, G: Grants<Unit>>(
    store: &G,
    unit: Unit,
    asker: &Asker<'_>,
    permissions: &[Permission],
    resource: &Resource,
) -> Result<(Unit, Result<(), Refused>), Failure> {
    if permissions.is_empty() {
        return Err(Failure::Misused(
            "The check of a command's caller was asked for no permission: a command asks one at the least.",
        ));
    }
    let (unit, Holding(asking)) = holding(store, unit, asker).await?;
    let refused = permissions
        .iter()
        .find_map(|permission| check(&asking, Asked::Permission(*permission), resource).err());
    Ok((unit, refused.map_or(Ok(()), Err)))
}

/// Returns what `asker` holds, on the grants that [`permitted`] would judge them on were it asked now, as `unit` reads them: one read of the store, of however much is then asked of the answer.
///
/// # Errors
///
/// [`Failure::Misused`] where the caller's organisation is not `store`'s, before the unit is asked anything; and the store's failure, as its calls say.
pub async fn holding<Unit, G: Grants<Unit>>(
    store: &G,
    unit: Unit,
    asker: &Asker<'_>,
) -> Result<(Unit, Holding), Failure> {
    if !store.is_of(asker.organisation) {
        return Err(Failure::Misused(
            "A command's caller is of another organisation than the store's: it is checked in its caller's organisation alone.",
        ));
    }
    let (person, declared) = match asker.caller {
        Caller::Person {
            actor,
            role: _,
            surface: _,
        }
        | Caller::Laptop { actor, role: _ }
        | Caller::Connector {
            connector: _,
            actor,
            role: _,
        } => (Some(*actor), BTreeSet::new()),
        Caller::Turn(Turn {
            actor: _,
            kind,
            card: _,
            number: _,
            live: _,
        }) => (None, declares(*kind)),
        Caller::Extension { actor: _ }
        | Caller::Automation { actor: _ }
        | Caller::Platform { actor: _ } => (None, BTreeSet::new()),
    };
    let (unit, mut grants) = held(store, unit, asker.listed, person).await?;
    grants.extend(by_being_one(asker.caller));
    let asking = CallerGrants {
        caller: asker.caller.clone(),
        organisation: asker.organisation.clone(),
        grants,
        declared,
        board: asker.board.clone(),
    };
    Ok((unit, Holding(asking)))
}

/// Returns the grant that `caller` holds by being what it is, and by no row: an automation's. Every other caller's grants are a person's, which [`held`] reads, or none.
pub(crate) const fn by_being_one(caller: &Caller) -> Option<Grant> {
    match caller {
        Caller::Automation { actor: _ } => Some(automations_grant()),
        Caller::Person {
            actor: _,
            role: _,
            surface: _,
        }
        | Caller::Laptop { actor: _, role: _ }
        | Caller::Turn(_)
        | Caller::Extension { actor: _ }
        | Caller::Connector {
            connector: _,
            actor: _,
            role: _,
        }
        | Caller::Platform { actor: _ } => None,
    }
}

/// Returns the grants of `person`, where there is one: the one that `listed` implies, and beside it those that are not revoked as `unit` reads them, since a grant adds to what the policy gives and never takes from it.
///
/// # Errors
///
/// The store's failure, as its call says.
async fn held<Unit, G: Grants<Unit>>(
    store: &G,
    unit: Unit,
    listed: &BTreeMap<ActorId, Role>,
    person: Option<ActorId>,
) -> Result<(Unit, Vec<Grant>), Failure> {
    let Some(person) = person else {
        return Ok((unit, Vec::new()));
    };
    let (unit, lines) = store.grants(unit, person).await?;
    let live = lines
        .iter()
        .filter_map(|line| Grant::of(line, To::Member(person)));
    let grants = std::iter::once(implied(listed, person)).chain(live);
    Ok((unit, grants.collect()))
}

/// Returns the grant that the policy's people file, as `listed` reads it, implies for `person`: at the organisation, the default role of their role's name, `admin` for an owner, and `guest` for whoever it does not list. It reads `listed` and nothing else, so a role that a grant gave, put there, would outlive the grant; and it stands only while the file is where an organisation's people are kept.
fn implied(listed: &BTreeMap<ActorId, Role>, person: ActorId) -> Grant {
    Grant {
        role: match role(listed, person) {
            Role::Owner => DefaultRole::Admin,
            Role::Engineer => DefaultRole::Engineer,
            Role::Reporter => DefaultRole::Reporter,
            Role::Guest => DefaultRole::Guest,
        },
        at: At::Organisation,
    }
}
