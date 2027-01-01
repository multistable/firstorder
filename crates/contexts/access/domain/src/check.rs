// SPDX-License-Identifier: Apache-2.0
//! The check of a permission: whether whoever asks may do one thing on one resource, in four steps, answered by a permit that only it makes or by a refusal that names its step; and the judgement of a grant's giving and of its revoking, one rule, which whoever asks passes only for a role that holds nothing they lack at that place. Beside them, the one role by which whoever asks is told what they are at a place, which judges nothing.

mod caller;
mod permit;
mod resource;

use std::collections::BTreeSet;

use wire::access::{Caller, Permission, Turn};
use wire::board::{ActorId, BoardId};

pub use caller::{CallerGrants, Grant};
pub use permit::{Allowed, Denied, Missing, Permit, Step};
pub use resource::{Board, Card, Resource, Target};
pub use wire::access::At;

use crate::{DefaultRole, Relation, automation_holds};

/// What a turn may do on its own card's board, as its kind declares, beside its own card: create a card there, and search the board. [`by_kind`] adds `card.tag` for a kind that declares a create.
const ON_ITS_BOARD: &[Permission] = &[Permission::CardCreate, Permission::BoardRead];

/// Returns whether `asker` may do `permission` on `resource`: a permit, or the refusal of the first of the four steps that refuses.
///
/// 1. Organisation: the caller and the resource are of one organisation, and the resource is not hidden from the caller. What has no board is seen by every caller of its organisation; a board, where a grant of the caller gives something there, at that board or at the organisation, so by an admin and by a guest whom a connector admitted at a desk of that board, and a closed one by nobody through the role `member` or a guest's at the organisation; a card, where a grant or a relation that counts gives the caller `card.read` on it, or such a relation the very permission that is asked, so that whom an ask is put to answers it and reads nothing. A turn sees its own card and its card's board. Anything else is refused as an unknown resource is, but a turn's command to another card of its own board, which is refused as not its own.
/// 2. Ceiling: the credential holds the permission. A person's, at a page, a connector or their own token, holds all; a laptop's, none that is personal or of the configuration, but the organisation's first pool; a turn's, what its kind declares while its attempt is live, and none once it has ended; an extension's, what it declares; an automation's, what [`automation_holds`] says; the platform's, none, since what it does is the program's own.
/// 3. Personal: where the permission is personal, the act is a person's own, at a page, a connector or their own token, and no other caller's.
/// 4. Given: a grant, at the organisation or at the resource's board, of a role that holds the permission there; or a relation to the card that gives it, which counts while its person reads the card's board through a grant, or is a guest there; or, for a turn, its kind: on its own card, and on its card's board a create and the board's search, and `card.tag` where the kind declares a create too.
///
/// # Errors
///
/// Returns the refusal of the first step that refuses.
pub fn check(
    asker: &CallerGrants,
    permission: Permission,
    resource: &Resource,
) -> Result<Permit, Denied> {
    let refused = |step, missing, ask| Denied {
        step,
        permission,
        missing,
        ask,
    };
    if asker.organisation != resource.organisation {
        return Err(refused(Step::Organisation, Missing::Resource, Vec::new()));
    }
    sees(asker, permission, resource)
        .map_err(|missing| refused(Step::Organisation, missing, Vec::new()))?;
    if ended(&asker.caller) {
        return Err(refused(Step::Ceiling, Missing::NotLive, Vec::new()));
    }
    if !ceiling(asker, permission, resource) {
        return Err(refused(Step::Ceiling, Missing::Ceiling, Vec::new()));
    }
    if permission.personal() && !own(&asker.caller) {
        return Err(refused(Step::Personal, Missing::OwnAct, Vec::new()));
    }
    let actor = *asker.caller.actor();
    let (allowed, ask) = if turn(&asker.caller) {
        (by_kind(&asker.declared, permission, resource), Vec::new())
    } else {
        (
            given(actor, &asker.grants, permission, resource),
            givers(permission, resource),
        )
    };
    let allowed = allowed.ok_or_else(|| refused(Step::Given, Missing::Grant, ask))?;
    Ok(Permit {
        actor,
        permission,
        resource: resource.clone(),
        allowed,
    })
}

/// Returns whether `giver` may give a grant of `role` at `place`, the organisation or one of its boards: they must be permitted `grant.give` there, and their grants must give there every permission that the role holds, so that no grant gives more than its giver holds at that place. What the giver's credential may itself do bounds the `grant.give` alone: an extension that holds `admin` gives a role whose permissions include personal acts, which it may not take itself. The permit is the one for `grant.give`.
///
/// # Errors
///
/// Returns `Place` where the role is not given at `place`, since the organisation's roles are given at the organisation alone and nothing is given at a card or a pool; else `grant.give`'s refusal; else one that names the first permission of the role that the giver's grants do not give there, as `Exceeds`, asking those who could grant it.
pub fn give(giver: &CallerGrants, role: DefaultRole, place: &Resource) -> Result<Permit, Denied> {
    of_a_grant(giver, Permission::GrantGive, role, place)
}

/// Returns whether `revoker` may revoke a grant of `role` that stands at `place`: by the rule of [`give`], with `grant.revoke` in the place of `grant.give`, so that nobody revokes a grant that would exceed what they hold there. The permit is the one for `grant.revoke`.
///
/// # Errors
///
/// As [`give`]'s, with `grant.revoke`'s refusal in the place of `grant.give`'s.
pub fn revoke(
    revoker: &CallerGrants,
    role: DefaultRole,
    place: &Resource,
) -> Result<Permit, Denied> {
    of_a_grant(revoker, Permission::GrantRevoke, role, place)
}

/// Returns the widest role that the grants of `asker` give it on the board that holds `resource`, or at the organisation where no board does: the role by which it is told what it is there. None where no grant of it gives anything there, as a turn holds none. It judges nothing: what `asker` may do is what [`check`] says, which reads its credential and its relations too.
#[must_use]
pub fn widest(asker: &CallerGrants, resource: &Resource) -> Option<DefaultRole> {
    if asker.organisation != resource.organisation {
        return None;
    }
    let board = resource.of_board();
    let place = board.as_ref().unwrap_or(resource);
    let actor = *asker.caller.actor();
    let count = asker
        .grants
        .iter()
        .filter(|grant| !granted(grant, actor, place).is_empty());
    count
        .map(|grant| grant.role)
        .max_by_key(|role| role.width())
}

/// Returns whether `asker` may do `permission`, a grant's giving or its revoking, to a grant of `role` at `place`, as [`give`] says.
///
/// # Errors
///
/// As [`give`]'s, with `permission`'s refusal.
fn of_a_grant(
    asker: &CallerGrants,
    permission: Permission,
    role: DefaultRole,
    place: &Resource,
) -> Result<Permit, Denied> {
    let given_there = match &place.target {
        Target::Organisation => true,
        Target::Board(_) => !role.organisations(),
        Target::FirstPool | Target::Card(_) => false,
    };
    if !given_there {
        return Err(Denied {
            step: Step::Given,
            permission,
            missing: Missing::Place,
            ask: Vec::new(),
        });
    }
    let permit = check(asker, permission, place)?;
    let actor = *asker.caller.actor();
    let lacked = role
        .permissions()
        .into_iter()
        .find(|held| given(actor, &asker.grants, *held, place).is_none());
    lacked.map_or(Ok(permit), |lacked| {
        Err(Denied {
            step: Step::Given,
            permission: lacked,
            missing: Missing::Exceeds,
            ask: givers(lacked, place),
        })
    })
}

/// Returns whether `caller` is a turn.
const fn turn(caller: &Caller) -> bool {
    match caller {
        Caller::Turn(_) => true,
        Caller::Person {
            actor: _,
            role: _,
            surface: _,
        }
        | Caller::Laptop { actor: _, role: _ }
        | Caller::Extension { actor: _ }
        | Caller::Automation { actor: _ }
        | Caller::Connector {
            connector: _,
            actor: _,
            role: _,
        }
        | Caller::Platform { actor: _ } => false,
    }
}

/// Returns whether `caller` is a turn whose attempt has ended, whose credential holds nothing any more.
const fn ended(caller: &Caller) -> bool {
    match caller {
        Caller::Turn(Turn {
            actor: _,
            kind: _,
            card: _,
            number: _,
            live,
        }) => !*live,
        Caller::Person {
            actor: _,
            role: _,
            surface: _,
        }
        | Caller::Laptop { actor: _, role: _ }
        | Caller::Extension { actor: _ }
        | Caller::Automation { actor: _ }
        | Caller::Connector {
            connector: _,
            actor: _,
            role: _,
        }
        | Caller::Platform { actor: _ } => false,
    }
}

/// Returns what a turn's kind, which declares `declared`, allows of `permission`, one of them, on `resource`: everything on its own card, which the first step left it alone of; on its card's board a create and the search, and `card.tag` where the kind declares a create too, which the tags of its create ask there; nothing else.
fn by_kind(
    declared: &BTreeSet<Permission>,
    permission: Permission,
    resource: &Resource,
) -> Option<Allowed> {
    let of_a_create =
        permission == Permission::CardTag && declared.contains(&Permission::CardCreate);
    let allows = match &resource.target {
        Target::Card(_) => true,
        Target::Board(_) => ON_ITS_BOARD.contains(&permission) || of_a_create,
        Target::Organisation | Target::FirstPool => false,
    };
    allows.then_some(Allowed::Kind)
}

/// Returns whether `asker` may see `resource` at all, or where it is a card is given the `permission` that it asks by a relation, the second half of the first step: nothing where it may, else what is missing.
fn sees(asker: &CallerGrants, permission: Permission, resource: &Resource) -> Result<(), Missing> {
    let actor = *asker.caller.actor();
    let sees = match &asker.caller {
        Caller::Turn(Turn {
            actor: _,
            kind: _,
            card,
            number: _,
            live: _,
        }) => {
            let its_board = |id: &BoardId| asker.board.as_ref() == Some(id);
            return match &resource.target {
                Target::Card(on) if on.id == *card => Ok(()),
                Target::Card(on) if its_board(&on.board.id) => Err(Missing::OwnCard),
                Target::Board(board) if its_board(&board.id) => Ok(()),
                Target::Card(_) | Target::Board(_) | Target::Organisation | Target::FirstPool => {
                    Err(Missing::Resource)
                }
            };
        }
        Caller::Platform { actor: _ } => true,
        Caller::Person {
            actor: _,
            role: _,
            surface: _,
        }
        | Caller::Laptop { actor: _, role: _ }
        | Caller::Extension { actor: _ }
        | Caller::Automation { actor: _ }
        | Caller::Connector {
            connector: _,
            actor: _,
            role: _,
        } => match &resource.target {
            Target::Organisation | Target::FirstPool => true,
            Target::Board(_) => asker
                .grants
                .iter()
                .any(|grant| !granted(grant, actor, resource).is_empty()),
            Target::Card(_) => {
                given(actor, &asker.grants, Permission::CardRead, resource).is_some()
                    || by_relation(actor, &asker.grants, permission, resource).is_some()
            }
        },
    };
    if sees { Ok(()) } else { Err(Missing::Resource) }
}

/// Returns whether the ceiling of `asker`'s credential holds `permission` on `resource`.
fn ceiling(asker: &CallerGrants, permission: Permission, resource: &Resource) -> bool {
    match &asker.caller {
        Caller::Person {
            actor: _,
            role: _,
            surface: _,
        }
        | Caller::Connector {
            connector: _,
            actor: _,
            role: _,
        } => true,
        Caller::Laptop { actor: _, role: _ } => {
            let first_pool = match &resource.target {
                Target::FirstPool => permission == Permission::PoolManage,
                Target::Organisation | Target::Board(_) | Target::Card(_) => false,
            };
            !(permission.personal() || permission.configuration()) || first_pool
        }
        Caller::Turn(_) | Caller::Extension { actor: _ } => asker.declared.contains(&permission),
        Caller::Automation { actor: _ } => automation_holds(permission),
        Caller::Platform { actor: _ } => false,
    }
}

/// Returns whether an act of `caller` is a person's own, at a page, a connector or their own token.
const fn own(caller: &Caller) -> bool {
    match caller {
        Caller::Person {
            actor: _,
            role: _,
            surface: _,
        }
        | Caller::Connector {
            connector: _,
            actor: _,
            role: _,
        } => true,
        Caller::Turn(_)
        | Caller::Laptop { actor: _, role: _ }
        | Caller::Extension { actor: _ }
        | Caller::Automation { actor: _ }
        | Caller::Platform { actor: _ } => false,
    }
}

/// Returns what gives `person`, who holds `grants`, `permission` on `resource`: the first grant that gives it, else the first relation that counts and gives it; none where neither does.
fn given(
    person: ActorId,
    grants: &[Grant],
    permission: Permission,
    resource: &Resource,
) -> Option<Allowed> {
    let by_grant = grants
        .iter()
        .find(|grant| granted(grant, person, resource).contains(&permission));
    match by_grant {
        Some(grant) => Some(Allowed::Grant(grant.clone())),
        None => by_relation(person, grants, permission, resource),
    }
}

/// Returns the first relation of `person`, who holds `grants`, that counts and gives `permission` on `resource`; none where none does.
fn by_relation(
    person: ActorId,
    grants: &[Grant],
    permission: Permission,
    resource: &Resource,
) -> Option<Allowed> {
    let counts = resource.of_board().is_some_and(|board| {
        grants.iter().any(|grant| {
            let there = granted(grant, person, &board);
            there.contains(&Permission::BoardRead)
                || (grant.role == DefaultRole::Guest && !there.is_empty())
        })
    });
    resource
        .relations_of(person)
        .find(|relation| counts && relation.gives().contains(&permission))
        .map(Allowed::Relation)
}

/// Returns the permissions that `grant` gives `person` on `resource`. A grant at a board gives nothing on another board, nor on the organisation's own, and one of an organisation's role at a board gives nothing. `admin` gives every permission; the role `member`, the policy's reading where the resource has no board, and a viewer's permissions on a board that is open to the organisation; a guest's role, on a card, only where its person reported the card, and where it is given at the organisation, on a closed board or its cards nothing, so that whoever the policy's people file does not list is given nothing there.
fn granted(grant: &Grant, person: ActorId, resource: &Resource) -> BTreeSet<Permission> {
    let applies = match &grant.at {
        At::Organisation => true,
        At::Board(id) => {
            !grant.role.organisations() && resource.board().is_some_and(|board| board.id == *id)
        }
    };
    let open = resource.board().is_none_or(|board| board.open);
    let gives = applies
        && match grant.role {
            DefaultRole::Member => open,
            DefaultRole::Guest => {
                let reported = match &resource.target {
                    Target::Card(_) => resource
                        .relations_of(person)
                        .any(|relation| relation == Relation::Reporter),
                    Target::Organisation | Target::FirstPool | Target::Board(_) => true,
                };
                reported && (open || grant.at != At::Organisation)
            }
            DefaultRole::Admin
            | DefaultRole::Maintainer
            | DefaultRole::Engineer
            | DefaultRole::Reporter
            | DefaultRole::Viewer => true,
        };
    if !gives {
        BTreeSet::new()
    } else if grant.role == DefaultRole::Member && resource.board().is_none() {
        BTreeSet::from([Permission::PolicyRead])
    } else {
        grant.role.permissions()
    }
}

/// Returns the roles whose holders can give a grant that would allow `permission` on `resource`: `admin`, and before it a board's maintainer where the resource is on a board and some role of a board holds the permission.
fn givers(permission: Permission, resource: &Resource) -> Vec<DefaultRole> {
    let a_boards = DefaultRole::ALL
        .iter()
        .any(|role| !role.organisations() && role.permissions().contains(&permission));
    if resource.board().is_some() && a_boards {
        vec![DefaultRole::Maintainer, DefaultRole::Admin]
    } else {
        vec![DefaultRole::Admin]
    }
}
