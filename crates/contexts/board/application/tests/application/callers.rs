// SPDX-License-Identifier: Apache-2.0
//! Who a token's bearer is under the policy in force.

use std::str::FromStr;

use firstorder_board_application::access::{Bearer, TokenType};
use firstorder_board_application::caller;
use wire::access::{Caller, Role};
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
    let stranger = ActorId::from_str("00000000-0000-0000-0000-00000000e0ff").unwrap();
    let laptop = |actor| Bearer {
        actor,
        r#type: TokenType::Laptop,
    };

    let callers = [
        caller(laptop(person()), &judging),
        caller(laptop(stranger), &judging),
    ];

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
