// SPDX-License-Identifier: Apache-2.0
//! The policy in force: the last that the store kept, read for each request into what judges it, with each person of the policy by the actor that access keeps for their address, and whoever holds `admin` at the organisation in an owner's role.

use std::collections::BTreeMap;

use access_application::{Email, admins, roles};
use board_domain::policy::address;
use board_domain::{
    Acceptance, Declared, Engineer, MayRead, Presence, Required, Route, Setter, TagType,
};
use board_ports::{Busy, Failure, Store};
use wire::access::{Kind, Role as PersonRole};
use wire::board::{ActorId, PolicyNumber, TagId};
use wire::policy::{self, People, Policy, Requirement, Tag, default_board};

use crate::failed::{Doing, met};
use crate::judging::Judging;
use crate::policy::kept_last;

/// Returns what judges a request that does `doing` now, as [`read_judging`] reads it, or the refusal that the store's failure answers it: `busy` where the same request, sent again, may pass, and `bug` otherwise.
///
/// # Errors
///
/// `busy` where a store did not answer in time or its connection went; `bug` where the store keeps no policy, which the making of an organisation keeps, or one that does not read, and where the row of an actor or of a grant does not read.
pub async fn judging<S: Store, A: access_application::Store>(
    store: &S,
    access: &A,
    doing: Doing,
) -> Result<Judging, Box<wire::Refusal>> {
    read_judging(store, access)
        .await
        .map_err(|failure| met(failure, doing))
}

/// Returns what judges a request now: the last policy that the store kept, read whole, with each person by the actor that `access` keeps for their address, and whoever holds `admin` at the organisation in an owner's role, whatever the policy says of them. It keeps nothing between two requests, so that a policy that another program kept since, or a grant given or revoked since, judges the next one. The grants are read here, outside any unit, and never again for these roles: one revoked between this and the unit of its command still counts for what the board's tables judge, and not for access's check, which reads the grants again in that unit.
///
/// Of the grants, `admin` at the organisation alone is read: what another default role gives, or `admin` at one board, has no place in a role that is one on every board. The round robin's engineers are the policy's, an admin among them where it lists them as one; and where no engineer of the policy has an actor, the first owner, who is an admin, stands there alone.
///
/// A person whom the policy lists and who has no actor yet holds no role, is none of the round robin's engineers, leads no route, sets no tag, accepts no card and owns none, until they have one: only an actor shows a token. Every engineer is present, since no one is away until the program is told so.
///
/// # Errors
///
/// The store's failure, or access's as [`access_failed`] reads it, where the row of an actor or of a grant does not read among them; [`Failure::Corrupt`] where the store keeps no policy, which the making of an organisation keeps, or one that does not read.
pub async fn read_judging<S: Store, A: access_application::Store>(
    store: &S,
    access: &A,
) -> Result<Judging, Failure> {
    let (number, policy) = kept_last(store).await?;
    let emails: Vec<Email> = policy
        .people
        .person
        .iter()
        .map(|person| Email::read(&person.email))
        .collect();
    let actors = access.actors(&emails).await.map_err(access_failed)?;
    let admins = admins(access).await.map_err(access_failed)?;
    Ok(judging_of(number, &policy, &actors, &admins))
}

/// Returns what `policy`, kept under `number`, gives to judge by, as [`read_judging`] says, where `actors` are the actors that access keeps for its people's addresses, and `admins` whoever holds `admin` at the organisation, in the order of access's law 7.
fn judging_of(
    number: PolicyNumber,
    policy: &Policy,
    actors: &BTreeMap<Email, ActorId>,
    admins: &[ActorId],
) -> Judging {
    let first_owner = first_owner(&policy.people, actors, admins);
    Judging {
        policy: number,
        people: policy.people.clone(),
        has_repository: !policy.repositories.repository.is_empty(),
        names: names(&policy.people, actors),
        boards: policy.boards.in_force(default_board()),
        tags: declared(policy, actors),
        engineers: engineers(&policy.people, actors, first_owner),
        may_read: MayRead {
            build: policy.kinds.may_read(Kind::Build),
            investigate: policy.kinds.may_read(Kind::Investigate),
        },
        listed: roles(&policy.people, actors),
        roles: roles_with(&policy.people, actors, admins),
        first_owner,
    }
}

/// Returns `unit`, and whether the policy that `judging` is of is still in force in it: the last that the unit reads kept. A caller that acts in the unit acts by `judging` only where it is, so that every line that it writes carries the number of the policy that judged it, and a policy kept after `judging` was read judges the next.
///
/// # Errors
///
/// The store's failure.
pub async fn still_in_force<S: Store>(
    store: &S,
    unit: S::Unit,
    judging: &Judging,
) -> Result<(S::Unit, bool), Failure> {
    let (unit, kept) = store.policy(unit).await?;
    Ok((unit, kept.is_some_and(|kept| kept.number == judging.policy)))
}

/// Returns access's failure as one of the board's store's, whose unit it was met in: busy and lost are the one database's, whichever store met them, and any other goes on by access's own code, with its sentence, so that whoever runs the program is told whose rows to look at. The one reading of it for every caller, the host's among them; a `From` would be neither crate's to write, since both failures are their ports' own.
#[must_use]
pub fn access_failed(failure: access_application::Failure) -> Failure {
    let code = failure.code();
    match failure {
        access_application::Failure::Busy => Failure::Busy(Busy::NotGiven),
        access_application::Failure::Lost => Failure::Lost,
        access_application::Failure::Misused(sentence) => Failure::AnotherStore {
            code,
            sentence: sentence.to_owned(),
        },
        access_application::Failure::Corrupt(sentence)
        | access_application::Failure::AnotherStore { code: _, sentence } => {
            Failure::AnotherStore { code, sentence }
        }
    }
}

/// Returns the name of each person of `people` who has an actor, by that actor.
fn names(people: &People, actors: &BTreeMap<Email, ActorId>) -> BTreeMap<ActorId, String> {
    people
        .person
        .iter()
        .filter_map(|person| {
            Some((
                *actors.get(&Email::read(&person.email))?,
                person.name.clone(),
            ))
        })
        .collect()
}

/// Returns the round robin's engineers, each present: the people of `people` whose role is engineer, as [`of_role`] lists them; and where none of them has an actor, `first`, the [first owner](first_owner), alone. They are an admin of the organisation, so a card that waits on its engineer has somebody to wait for while the organisation has an admin.
fn engineers(
    people: &People,
    actors: &BTreeMap<Email, ActorId>,
    first: Option<ActorId>,
) -> Vec<Engineer> {
    let mut engineers = of_role(people, actors, PersonRole::Engineer);
    if engineers.is_empty() {
        engineers.extend(first);
    }
    engineers
        .into_iter()
        .map(|actor| Engineer {
            actor,
            presence: Presence::Present,
        })
        .collect()
}

/// Returns the role of each person of `people` who has an actor, as [`roles`] gives it, with an owner's for each of `admins`, whether or not `people` lists them.
fn roles_with(
    people: &People,
    actors: &BTreeMap<Email, ActorId>,
    admins: &[ActorId],
) -> BTreeMap<ActorId, PersonRole> {
    let mut held = roles(people, actors);
    held.extend(admins.iter().map(|&admin| (admin, PersonRole::Owner)));
    held
}

/// Returns the first person of `people` whose role is owner, access's role, as [`of_role`] lists them, and where no owner has an actor, the first of `admins`, so that whoever owns a channel may own a card. None where there is neither.
fn first_owner(
    people: &People,
    actors: &BTreeMap<Email, ActorId>,
    admins: &[ActorId],
) -> Option<ActorId> {
    let owners = of_role(people, actors, PersonRole::Owner);
    owners.first().or(admins.first()).copied()
}

/// Returns the people of `people` whose role is `role` and who have an actor, in its order.
fn of_role(people: &People, actors: &BTreeMap<Email, ActorId>, role: PersonRole) -> Vec<ActorId> {
    people
        .person
        .iter()
        .filter(|person| person.role == role)
        .filter_map(|person| actors.get(&Email::read(&person.email)).copied())
        .collect()
}

/// Returns the declared tags of `policy`, each with the effects that the board judges and its hold as written, its people by their actors.
fn declared(policy: &Policy, actors: &BTreeMap<Email, ActorId>) -> BTreeMap<TagId, Declared> {
    policy
        .tags
        .tag
        .iter()
        .map(|(id, tag)| (id.clone(), one(tag, actors)))
        .collect()
}

/// Returns the effects of `tag` that the board judges, and its hold as written, its people by their actors: a person without one is left out, and a route whose lead has none is no route. An actor is found here by a person's address alone, so a setter or an accepting actor whose name is no address, as an extension's is, is left out too, and names nobody. An address that no person of the policy has is a problem of the policy, by law 18.
fn one(tag: &Tag, actors: &BTreeMap<Email, ActorId>) -> Declared {
    let actor = |name: &policy::ActorName| -> Option<ActorId> {
        let email = address(name)?;
        actors.get(&Email::read(&email)).copied()
    };
    Declared {
        group: tag.group.clone(),
        setters: tag
            .set_by
            .iter()
            .filter_map(|setter| match setter {
                policy::Setter::Kind(kind) => Some(Setter::Kind(*kind)),
                policy::Setter::Actor(name) => actor(name).map(Setter::Actor),
            })
            .collect(),
        route: tag.route.as_ref().and_then(|route| {
            Some(Route {
                lead: *actors.get(&Email::read(&route.lead))?,
                cap_per_day: route.cap_per_day,
            })
        }),
        card_type: tag.card_type.as_ref().map(|card_type| TagType {
            is: card_type.is.clone(),
            gated: card_type.gated,
        }),
        acceptance: tag.accept.as_ref().map(|accept| match accept {
            policy::Acceptance::Engineer => Acceptance::Engineer,
            policy::Acceptance::Creator { actors: named } => {
                Acceptance::Creator(named.iter().filter_map(actor).collect())
            }
            policy::Acceptance::Nobody => Acceptance::Nobody,
        }),
        hold: tag.hold,
        runner: tag.runner.clone(),
        requires: tag
            .require
            .iter()
            .filter_map(|requirement| match requirement {
                Requirement::Check { check, before } => Some(Required {
                    check: check.clone(),
                    before: *before,
                }),
                Requirement::Status {
                    status: _,
                    repository: _,
                    before: _,
                } => None,
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests;
