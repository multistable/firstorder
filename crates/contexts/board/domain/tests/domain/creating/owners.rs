// SPDX-License-Identifier: Apache-2.0
//! The channel that a new card comes through, and who owns the card: by its create, by its channel's rule, by the own card of the turn that files it, and by the card that it is split from.

use std::collections::BTreeMap;

use firstorder_board_domain::{
    Attempt, Card, Channel, Given, MayRead, OwnedBy, TurnsCard, decide, may_own,
};
use serde_json::{Value, json};
use wire::Code;
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{ActorId, Command, Create, Role, Split};

use super::pieces;
use crate::fixtures::{
    a_bug, bug, code_of, create_bug, engineer, given, id, in_role, now, person, reporter, steward,
    turn,
};

/// The owner of the channel `web-form`, who sends nothing in any test.
fn keeper() -> ActorId {
    id(41)
}

/// Returns a guest at the page, who may own no card.
fn guest() -> Caller {
    person(id(8), PersonRole::Guest)
}

/// Returns the reporter at the page.
fn reported() -> Caller {
    person(reporter(), PersonRole::Reporter)
}

/// Returns the given facts of the tests, with a second channel beside `direct`: `web-form`, the keeper's, whose rule is `owned_by`.
fn with_a_form(owned_by: OwnedBy) -> Given {
    let mut given = given();
    given.channels.push(Channel {
        id: "web-form".parse().unwrap(),
        owner: Some(keeper()),
        owned_by,
    });
    given
}

/// Returns a create of the card of the tests, a bug, through the channel `named`.
fn create_through(named: &str) -> Command {
    Command::Create(Create {
        channel: Some(named.parse().unwrap()),
        ..a_bug()
    })
}

/// Returns the channel, the owner and the reporter of each `card.created` that `command` by `caller` writes on `card`, each as the line is written, null where it names none.
fn named(card: Option<&Card>, command: &Command, caller: &Caller, given: &Given) -> Vec<Value> {
    decide(card, command, caller, given, now())
        .unwrap()
        .iter()
        .filter(|line| line.event.kind() == "card.created")
        .map(|line| {
            let written = serde_json::to_value(&line.event).unwrap();
            let payload = &written["payload"];
            json!([payload["channel"], payload["owner"], payload["reporter"]])
        })
        .collect()
}

/// A create that names no channel comes through `direct`, and one that names a channel of the board comes through it: the card's first line names the channel either way.
///
/// Scenario: a board has `direct` and `web-form`, and the reporter creates the bug with no channel named, with `direct`, and with `web-form`.
///
/// Expected behavior:
/// - the first and the second name `direct` on the card's line;
/// - the third names `web-form`.
#[test]
fn a_create_that_names_no_channel_comes_through_direct() {
    let given = with_a_form(OwnedBy::Reporter);

    let channels = [
        create_bug(),
        create_through("direct"),
        create_through("web-form"),
    ]
    .map(|create| named(None, &create, &reported(), &given)[0][0].clone());

    assert_eq!(channels, ["direct", "direct", "web-form"]);
}

/// A create through a channel that its board does not have is refused, and makes no card.
///
/// Scenario: a board has `direct` and `web-form`, and an engineer creates the bug through `chat`.
///
/// Expected behavior:
/// - it is refused `bad_ref`, by a sentence that names the board, the channel asked for and the channels that the board has, and says what to do.
#[test]
fn a_create_through_a_channel_that_the_board_has_not_is_refused() {
    let given = with_a_form(OwnedBy::Reporter);

    let refusal = decide(None, &create_through("chat"), &engineer(), &given, now()).unwrap_err();

    assert_eq!(code_of(&refusal), Code::BadRef);
    assert_eq!(
        refusal.to_string(),
        "The board `fo` has no channel `chat`: name one that it has, of `direct`, `web-form`, or name none, and the card comes through `direct`."
    );
}

/// A card is its reporter's where its channel's rule gives it to them and they may own a card on the board: the reporter that it takes from the card that it grows out of too, never the caller who creates it.
///
/// Scenario: the reporter creates the bug through `direct`, whose owner is the steward; and an engineer creates it out of a card that the reporter asked for.
///
/// Expected behavior:
/// - the reporter owns each.
#[test]
fn a_card_is_owned_by_its_reporter_where_they_may_own() {
    let out_of_a_card = Given {
        from_reporter: Some(reporter()),
        ..given()
    };

    let by_the_reporter = named(None, &create_bug(), &reported(), &given());
    let by_an_engineer = named(None, &create_bug(), &engineer(), &out_of_a_card);

    let the_reporters = [json!(["direct", reporter(), reporter()])];
    assert_eq!(by_the_reporter, the_reporters);
    assert_eq!(by_an_engineer, the_reporters);
}

/// Whoever has a role but a guest's may own a card, so that each owns the card that they ask for through `direct`; a guest's card, and that of a person who has no role, is the channel's owner's.
///
/// Scenario: an owner, an engineer, a reporter and a guest have their roles, and who may own a card is judged of the four; each of them, and a person who has no role, creates the bug through `direct`, the steward's.
///
/// Expected behavior:
/// - the owner, the engineer and the reporter each own their card;
/// - the steward owns the guest's, and that of the person who has no role.
#[test]
fn every_role_but_a_guests_lets_a_person_own_a_card() {
    let people: [(ActorId, PersonRole); 4] = [
        (id(81), PersonRole::Owner),
        (id(82), PersonRole::Engineer),
        (id(83), PersonRole::Reporter),
        (id(84), PersonRole::Guest),
    ];
    let given = Given {
        may_own: may_own(&BTreeMap::from(people)),
        ..given()
    };
    let unlisted = (id(85), PersonRole::Guest);

    let owners: Vec<Value> = people
        .into_iter()
        .chain([unlisted])
        .map(|(actor, role)| named(None, &create_bug(), &person(actor, role), &given)[0][1].clone())
        .collect();

    let expected = [people[0].0, people[1].0, people[2].0, steward(), steward()];
    assert_eq!(owners, expected.map(|owner| json!(owner)));
}

/// A card whose reporter may not own a card on the board is its channel's owner's.
///
/// Scenario: a guest, who is not among those who may own a card, creates the bug through `direct`, the steward's, and through `web-form`, the keeper's; an extension and the platform each create it through `direct`.
///
/// Expected behavior:
/// - the steward owns each card that came through `direct`, and the keeper the one through `web-form`;
/// - each card's reporter stays its creator.
#[test]
fn a_card_whose_reporter_may_not_own_is_its_channels_owners() {
    let given = with_a_form(OwnedBy::Reporter);
    let extension = Caller::Extension { actor: id(60) };
    let platform = Caller::Platform { actor: id(70) };

    let stewards = [guest(), extension, platform].map(|caller| {
        (
            named(None, &create_bug(), &caller, &given),
            vec![json!(["direct", steward(), caller.actor()])],
        )
    });
    let keepers = named(None, &create_through("web-form"), &guest(), &given);

    for (made, expected) in stewards {
        assert_eq!(made, expected);
    }
    assert_eq!(keepers, [json!(["web-form", keeper(), guest().actor()])]);
}

/// A channel whose rule gives its cards to its owner owns one whose reporter may own a card too.
///
/// Scenario: the reporter, who may own a card, creates the bug through `web-form`, whose rule gives each card to the channel's owner, the keeper.
///
/// Expected behavior:
/// - the keeper owns the card, and its reporter is the one who asked.
#[test]
fn a_channel_that_owns_its_cards_owns_one_whose_reporter_may() {
    let given = with_a_form(OwnedBy::Channel);

    let made = named(None, &create_through("web-form"), &reported(), &given);

    assert_eq!(made, [json!(["web-form", keeper(), reporter()])]);
}

/// A card that no one can own is not made: the fault is the program's, since each channel is to have an owner, and a create whose reporter may own the card goes on.
///
/// Scenario: `direct` has no owner. A guest creates the bug, and then the reporter does.
///
/// Expected behavior:
/// - the guest's create is refused `bug`, by a sentence that says why no one owns the card and what gives the channel an owner;
/// - the reporter's writes the card, which they own.
#[test]
fn a_card_with_no_one_to_own_it_is_a_bug() {
    let mut given = given();
    given.channels[0].owner = None;

    let refusal = decide(None, &create_bug(), &guest(), &given, now()).unwrap_err();
    let made = named(None, &create_bug(), &reported(), &given);

    assert_eq!(code_of(&refusal), Code::Bug);
    assert_eq!(
        refusal.to_string(),
        "No one can own the card: its reporter does not, and the channel `direct` of the board `fo` has no owner. It has one once a person whom the policy lists with the role `owner` has an actor, or a member holds `admin` at the organisation: create the card again then."
    );
    assert_eq!(made, [json!(["direct", reporter(), reporter()])]);
}

/// A card that a turn files takes its reporter and its owner from the turn's own card, whatever its channel's rule says and whatever card it grows out of, and its channel from its create: so it is made where its channel has no owner.
///
/// Scenario: `direct` has no owner, and `web-form`'s rule gives each card to the keeper. An investigation's turn, on a card that the reporter asked for and that a guest owns, who may own no card on the board, creates the bug through each, out of a card that the steward asked for.
///
/// Expected behavior:
/// - each names its own channel, the guest and the reporter.
#[test]
fn a_card_that_a_turn_files_takes_the_people_of_the_turns_own() {
    let mut given = with_a_form(OwnedBy::Channel);
    given.channels[0].owner = None;
    given.from_reporter = Some(steward());
    given.turns_card = Some(TurnsCard {
        reporter: reporter(),
        owner: *guest().actor(),
        began_under: MayRead::OF_NO_TURN,
    });
    let investigation = turn(Kind::Investigate, Attempt::Live);

    let filed = ["direct", "web-form"]
        .map(|channel| named(None, &create_through(channel), &investigation, &given));

    let of_its_own = |channel: &str| vec![json!([channel, guest().actor(), reporter()])];
    assert_eq!(filed, ["direct", "web-form"].map(of_its_own));
}

/// A piece of a split takes the channel and the owner of the card that it is split from, whom no rule judges again.
///
/// Scenario: the bug, working, came through `web-form`, which the board no longer has, and is owned by the keeper, who may not own a card any more, where its reporter may. An engineer splits it into pieces 101 and 102.
///
/// Expected behavior:
/// - each piece names `web-form` and the keeper.
#[test]
fn a_piece_takes_its_cards_owner_and_channel() {
    let card = Card {
        channel: "web-form".parse().unwrap(),
        owner: keeper(),
        ..in_role(&bug().0, Role::Working)
    };
    let split = Command::Split(Split { pieces: pieces() });

    let made = named(Some(&card), &split, &engineer(), &given());

    let piece = json!(["web-form", keeper(), reporter()]);
    assert_eq!(made, [piece.clone(), piece]);
}
