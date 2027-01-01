// SPDX-License-Identifier: Apache-2.0
//! What an automation may do: the whole list of permissions, pinned by one golden file written by hand, and the roles that its grant lets it give.

use firstorder_access_domain::check::{Allowed, CallerGrants, Missing, Step, Target, check, give};
use firstorder_access_domain::{DefaultRole, automations_grant};
use wire::access::{Caller, Permission};

use super::{actor, asking, card, closed, in_acme, refused};

/// Returns an automation of `acme`, with the one grant that it holds by being one.
fn automation() -> CallerGrants {
    asking(
        Caller::Automation { actor: actor(6) },
        vec![automations_grant()],
    )
}

/// An automation may do each permission that changes the organisation's configuration, and the reads of the same nouns at the organisation, and nothing else: its ceiling refuses it the rest, whatever is asked about.
///
/// Scenario: an automation, with the one grant that it holds by being one, asks each permission of the published list, in its order, on the organisation, on its first pool, on a closed board and on a card there.
///
/// Expected behavior:
/// - on each of the four the answers are those of `automations.txt`, in its order, one line for each permission, 29 of them `yes`;
/// - each `no` is a refusal at the ceiling;
/// - each permission that is published as of the configuration is among the `yes`, and none that is personal is.
#[test]
fn an_automation_holds_the_configuration_and_its_reads_alone() {
    let golden: Vec<&str> = include_str!("automations.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect();
    let of_the_configuration = Permission::ALL
        .iter()
        .filter(|permission| permission.configuration())
        .map(|permission| format!("{permission} yes"));
    let personal = Permission::ALL
        .iter()
        .filter(|permission| permission.personal())
        .map(|permission| format!("{permission} no"));

    for on in [
        in_acme(Target::Organisation),
        in_acme(Target::FirstPool),
        in_acme(Target::Board(closed("main"))),
        card(closed("main"), Vec::new()),
    ] {
        let judged: Vec<String> = Permission::ALL
            .iter()
            .map(
                |permission| match refused(&check(&automation(), *permission, &on)) {
                    None => format!("{permission} yes"),
                    Some((Step::Ceiling, Missing::Ceiling)) => format!("{permission} no"),
                    Some(other) => format!("{permission} {other:?}"),
                },
            )
            .collect();
        assert_eq!(judged, golden, "{on:?}");
    }
    assert_eq!(golden.len(), Permission::ALL.len());
    let held = golden.iter().filter(|line| line.ends_with(" yes"));
    assert_eq!(held.count(), 29);
    for line in of_the_configuration.chain(personal) {
        assert!(golden.contains(&line.as_str()), "{line}");
    }
}

/// An automation gives any default role where that role may be given, since its grant holds every permission there, though its own credential takes none of the acts on a card that the role holds.
///
/// Scenario: an automation gives each default role, an organisation's at the organisation and a board's at the closed board `main`.
///
/// Expected behavior:
/// - each is given, as `grant.give`, by the one grant that the automation holds by being one.
#[test]
fn an_automation_gives_each_role_where_it_may_be_given() {
    for role in DefaultRole::ALL {
        let place = if role.organisations() {
            Target::Organisation
        } else {
            Target::Board(closed("main"))
        };

        let permit = give(&automation(), *role, &in_acme(place)).unwrap();

        assert_eq!(permit.permission(), Permission::GrantGive, "{role:?}");
        assert_eq!(
            permit.allowed(),
            &Allowed::Grant(automations_grant()),
            "{role:?}"
        );
    }
}
