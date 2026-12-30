// SPDX-License-Identifier: Apache-2.0
//! The check of a permission held by properties over any caller but a turn, any grants, any permission and any resource, against the laws of `docs/spec/access.md`.

use firstorder_access_domain::DefaultRole;
use firstorder_access_domain::Relation;
use firstorder_access_domain::check::{
    Allowed, At, CallerGrants, Grant, Missing, Resource, Step, Target, check,
};
use proptest::prelude::*;
use wire::access::{Caller, Connector, Permission, Role};

use crate::checks::{actor, asking, card, closed, in_acme, laptop, organisation, person};
use firstorder_access_domain::check::Board;

/// Returns any caller but a turn, of a person, a laptop, a connector, an extension or an automation, numbered 2.
fn any_caller() -> impl Strategy<Value = Caller> {
    prop_oneof![
        Just(person(2)),
        Just(laptop(2)),
        Just(Caller::Connector {
            connector: Connector::Slack,
            actor: actor(2),
            role: Role::Guest
        }),
        Just(Caller::Extension { actor: actor(2) }),
        Just(Caller::Automation { actor: actor(2) }),
    ]
}

/// Returns any grant, of any default role, at the organisation or at `main` or `ops`.
fn any_grant() -> impl Strategy<Value = Grant> {
    let at = prop_oneof![
        Just(At::Organisation),
        Just(At::Board("main".parse().unwrap())),
        Just(At::Board("ops".parse().unwrap())),
    ];
    (prop::sample::select(DefaultRole::ALL), at).prop_map(|(role, at)| Grant { role, at })
}

/// Returns any resource of `acme`: the organisation, its first pool, `main`, or a card of `main` to which the caller holds any relations.
fn any_resource() -> impl Strategy<Value = Resource> {
    let relations = prop::collection::vec(prop::sample::select(Relation::ALL), 0..3);
    (any::<bool>(), relations, 0..4_u8).prop_map(|(open, relations, which)| match which {
        0 => in_acme(Target::Organisation),
        1 => in_acme(Target::FirstPool),
        2 => in_acme(Target::Board(Board {
            open,
            ..closed("main")
        })),
        _ => card(
            Board {
                open,
                ..closed("main")
            },
            relations
                .into_iter()
                .map(|relation| (actor(2), relation))
                .collect(),
        ),
    })
}

proptest! {
    /// The check permits nothing that neither a grant nor a relation gives.
    ///
    /// Scenario: any caller but a turn, declaring every permission, holding any grants, asks any permission on any resource of its organisation.
    ///
    /// Expected behavior:
    /// - a permit is allowed by one of the caller's grants, of a role that holds the permission, at the organisation or at the resource's board; or by a relation that the caller holds to the card and that gives the permission.
    #[test]
    fn the_check_permits_nothing_that_no_grant_or_relation_gives(
        caller in any_caller(),
        grants in prop::collection::vec(any_grant(), 0..4),
        permission in prop::sample::select(Permission::ALL),
        resource in any_resource(),
    ) {
        let asker = CallerGrants {
            declared: Permission::ALL.iter().copied().collect(),
            ..asking(caller, grants.clone())
        };
        if let Ok(permit) = check(&asker, permission, &resource) {
            let board = resource.board().map(|board| At::Board(board.id.clone()));
            let held = match permit.allowed() {
                Allowed::Grant(grant) => grants.contains(grant)
                    && grant.role.permissions().contains(&permission)
                    && (grant.at == At::Organisation || Some(&grant.at) == board.as_ref()),
                Allowed::Relation(relation) => relation.gives().contains(&permission)
                    && match &resource.target {
                        Target::Card(card) => card.relations.contains(&(actor(2), *relation)),
                        Target::Organisation | Target::FirstPool | Target::Board(_) => false,
                    },
                Allowed::Kind => false,
            };
            prop_assert!(held, "{permit:?}");
        }
    }

    /// A caller of another organisation is refused everything at the first step, whatever it holds.
    ///
    /// Scenario: any caller but a turn, of `other`, holding any grants, asks any permission on any resource of `acme`.
    ///
    /// Expected behavior:
    /// - the refusal is Organisation's, as an unknown resource, and asks no one.
    #[test]
    fn another_organisation_is_refused_first(
        caller in any_caller(),
        grants in prop::collection::vec(any_grant(), 0..4),
        permission in prop::sample::select(Permission::ALL),
        resource in any_resource(),
    ) {
        let stranger = CallerGrants { organisation: organisation("other"), ..asking(caller, grants) };
        let denied = check(&stranger, permission, &resource).unwrap_err();
        prop_assert_eq!((denied.step, denied.missing, denied.ask), (Step::Organisation, Missing::Resource, Vec::new()));
    }
}
