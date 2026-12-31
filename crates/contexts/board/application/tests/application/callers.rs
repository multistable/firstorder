// SPDX-License-Identifier: Apache-2.0
//! Who a token's bearer is, and the person whom a browser is signed in as, under the policy in force.

use firstorder_board_application::{SignedIn, caller};
use wire::access::{Caller, Role, Surface};
use wire::board::ActorId;

use crate::given::{judging, person};

/// A laptop's token is the person whose machine it is, with the role that the policy in force gives them, and a guest's where it lists them not.
///
/// Scenario: under a policy whose one person is an engineer, a laptop's token of that person and one of an actor that the policy does not list are read.
///
/// Expected behavior:
/// - the first is the person's laptop, an engineer's;
/// - the second is that actor's laptop, a guest's.
#[test]
fn a_laptops_token_is_its_person_with_the_policys_role() {
    let judging = judging(&["main"]);
    let stranger = ActorId::numbered(0xe0ff);

    let callers = [person(), stranger].map(|actor| caller(SignedIn::Laptop(actor), &judging));

    assert_eq!(
        callers,
        [
            Caller::Laptop {
                actor: person(),
                role: Role::Engineer
            },
            Caller::Laptop {
                actor: stranger,
                role: Role::Guest
            },
        ]
    );
}

/// A person whose browser is signed in is themselves, at a page, and never an agent that acts for them, with the role that the policy in force gives them, and a guest's where it lists them not.
///
/// Scenario: under a policy whose one person is an engineer, the sign-in of that person and one of an actor that the policy does not list are read.
///
/// Expected behavior:
/// - the first is the person at a page, an engineer;
/// - the second is that actor at a page, a guest.
#[test]
fn a_browsers_sign_in_is_its_person_at_a_page_with_the_policys_role() {
    let judging = judging(&["main"]);
    let stranger = ActorId::numbered(0xe0ff);

    let callers = [person(), stranger].map(|actor| caller(SignedIn::Page(actor), &judging));

    let expected = [(person(), Role::Engineer), (stranger, Role::Guest)];
    assert_eq!(
        callers,
        expected.map(|(actor, role)| Caller::Person {
            actor,
            role,
            surface: Surface::Page
        })
    );
}

/// An automation's token is the automation itself, whatever the policy in force says of its actor: it is no person's, and has no role.
///
/// Scenario: under a policy whose one person is an engineer, an automation's token of an actor that the policy does not list is read, and one of that person's actor, which the store never keeps.
///
/// Expected behavior:
/// - each is an automation, by the token's own actor.
#[test]
fn an_automations_token_is_itself_whatever_the_policy_lists() {
    let judging = judging(&["main"]);
    let itself = ActorId::numbered(0xe0ff);

    let callers = [itself, person()].map(|actor| caller(SignedIn::Automation(actor), &judging));

    assert_eq!(
        callers,
        [itself, person()].map(|actor| Caller::Automation { actor })
    );
}
