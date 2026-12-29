// SPDX-License-Identifier: Apache-2.0
//! What a guest's role gives on a board that is closed to its organisation: nothing where it is given at the organisation, and a guest's own where it is given at that board.

use firstorder_access_domain::check::{At, Board, Grant, Missing, Step, Target, check};
use firstorder_access_domain::{DefaultRole, Relation};
use wire::access::Permission;

use crate::checks::{actor, asking, at_board, card, closed, grant, in_acme, open, person, refused};

/// A guest of the organisation, as whoever the policy's people file does not list is, creates on the boards open to it, and has nothing on a closed one, their own card among it, where a guest of that board does.
///
/// Scenario: a person granted `guest` at the organisation asks `card.create` on the board `main`, and `card.comment` on a card of it that they reported, and `card.answer` on one of another person's whose ask is put to them; where `main` is open, and where it is closed; then the same person granted `guest` at `main` too asks the same where it is closed.
///
/// Expected behavior:
/// - on the open board, each is permitted;
/// - on the closed one, each is refused at Organisation, as on a board or a card that is not there;
/// - with the board's own grant, each is permitted again.
#[test]
fn a_guest_of_the_organisation_is_given_nothing_on_a_closed_board() {
    let of_all = grant(DefaultRole::Guest, At::Organisation);
    let met = |grants: &[Grant], on: &Board| {
        let guest = asking(person(2), grants.to_vec());
        let asked = vec![
            (actor(2), Relation::Addressee),
            (actor(3), Relation::Reporter),
        ];
        let reported = vec![(actor(2), Relation::Reporter)];
        [
            (Permission::CardCreate, in_acme(Target::Board(on.clone()))),
            (Permission::CardComment, card(on.clone(), reported)),
            (Permission::CardAnswer, card(on.clone(), asked)),
        ]
        .map(|(permission, resource)| refused(&check(&guest, permission, &resource)))
    };

    let on_open = met(std::slice::from_ref(&of_all), &open("main"));
    let on_closed = met(std::slice::from_ref(&of_all), &closed("main"));
    let of_the_board = met(
        &[of_all, at_board(DefaultRole::Guest, "main")],
        &closed("main"),
    );

    let hidden = Some((Step::Organisation, Missing::Resource));
    assert_eq!(on_open, [None, None, None]);
    assert_eq!(on_closed, [hidden, hidden, hidden]);
    assert_eq!(of_the_board, [None, None, None]);
}
