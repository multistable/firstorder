// SPDX-License-Identifier: Apache-2.0
//! Law 18: each effect that the board judges, read from a made-up policy's files, given to the rules by the policy's edge, and met through `decide`.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use firstorder_board_domain::policy::declared;
use firstorder_board_domain::{Attempt, Card, Gate, Given, decide, gate};
use wire::access::{Caller, Kind};
use wire::board::{
    Accept, ActorId, Check, CheckSet, CheckState, Command, Create, Event, Stage, Subject, Tag,
    TagAdded,
};
use wire::policy::Policy;
use wire::{Code, Open};

use crate::fixtures::{ada, bug, card_id, engineer, given, id, now, turn};

/// The made-up policy's boards: one, whose bugs wait for a yes and whose questions do not.
const BOARD: &str = r#"
[[board]]
id = "fo"
prefix = "FO"
columns = [{ name = "Inbox", role = "intake" }]
reopen_within_days = 14

[board.types]
bug = { gated = true }
question = { gated = false }
"#;

/// The made-up policy's people: ada, an engineer, in a week of five working days.
const PEOPLE: &str = r#"
[[person]]
email = "ada@example.com"
name = "Ada"
role = "engineer"

[working]
days = ["monday", "tuesday", "wednesday", "thursday", "friday"]
zone = "Europe/London"

[reminders]
remind_after_working_days = 1
lead_after_working_days = 2
someone_else_after_working_days = 3
unseen_after_hours = 24
"#;

/// The made-up policy's tags: `channel:night`, with each effect that the board judges; `channel:manual`, of its group; `slow`, with a runner of its own; and `held`, which no one accepts.
const TAGS: &str = r#"
[tag."channel:night"]
means = "Brought by last night's run."
group = "channel"
set_by = ["kind:investigate", "actor:night"]
route = { lead = "ada@example.com", cap_per_day = 2 }
type = { is = "bug", gated = false }
accept = { by = "creator", actors = ["night"] }
runner = { model = "a-model" }
require = [{ check = "lint", before = "landing" }, { status = "design-review", before = "merge" }]

[tag."channel:manual"]
means = "Brought by a person by hand."
group = "channel"

[tag.slow]
means = "Run on a slower model."
runner = { model = "another-model" }

[tag.held]
means = "Accepted once it is handed over."
accept = { by = "nobody" }
"#;

/// Returns the id that the tests' caller gives the name of an actor: ada's for her email, and 60 for the extension `night`.
fn ids(name: &str) -> ActorId {
    match name {
        "ada@example.com" => ada(),
        "night" => id(60),
        other => panic!("the made-up policy names no actor `{other}`"),
    }
}

/// Returns the given facts of the tests, with the made-up policy's board and its declared tags as the policy's edge gives them, and `today` cards that `channel:night` has brought today.
fn reading(today: u32) -> Given {
    let files = [
        ("board.toml", BOARD),
        ("people.toml", PEOPLE),
        ("tags.toml", TAGS),
    ]
    .map(|(name, text)| (name.to_owned(), text.to_owned()));
    let mut policy = Policy::read(&BTreeMap::from(files)).unwrap();
    Given {
        board: policy.boards.board.remove(0),
        tags: declared(&policy, ids),
        today: BTreeMap::from([("channel:night".parse().unwrap(), today)]),
        ..given()
    }
}

/// Returns the bug of the tests carrying `name`, declared.
fn carrying(name: &str) -> Card {
    let mut card = bug().0;
    let name: wire::board::TagName = name.parse().unwrap();
    card.tags
        .insert(name.clone(), TagAdded { name, plain: false });
    card
}

/// Returns what `command` by `caller` writes on `card`, if any, with the facts `given`, or the code of its refusal.
fn decided(
    card: Option<&Card>,
    command: &Command,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Code> {
    decide(card, command, caller, given, now())
        .map(|lines| lines.into_iter().map(|line| line.event).collect())
        .map_err(|refused| refused.code())
}

/// Returns a tag of `name`.
fn tag(name: &str) -> Command {
    Command::Tag(Tag {
        name: name.parse().unwrap(),
    })
}

/// A card that carries a tag read from the policy meets each of its effects on a card: its word on the gate, the check that it requires, its group and the effects that take one value; a tag that no one accepts refuses a yes.
///
/// Scenario: the bug of the tests, which the board says waits for a yes, carries `channel:night` declared. An engineer tags `channel:manual`, of its group, `slow`, whose runner differs, and `held`, whose acceptance differs, and sets `lint` passed; the bug's gate is read. On a copy that carries `held`, the engineer accepts.
///
/// Expected behavior:
/// - the bug is ungated, by the word of `channel:night` on its type;
/// - each of the three tags is refused `tag_conflict`;
/// - `lint` is set holding up landing, and the status that the tag requires holds up nothing of the board's;
/// - the yes on the copy that carries `held` is refused `not_yours`.
#[test]
fn a_card_that_carries_a_tag_read_from_the_policy_meets_its_effects() {
    let given = reading(0);
    let night = carrying("channel:night");
    let lint = Command::Check(Check {
        check: "lint".parse().unwrap(),
        subject: Subject::Card,
        state: CheckState::Passed,
        detail: None,
        url: None,
    });
    let accept = Command::Accept(Accept {
        brief_revision: NonZeroU32::MIN,
        cites: None,
    });

    let tagged = ["channel:manual", "slow", "held"]
        .map(|name| decided(Some(&night), &tag(name), &engineer(), &given));
    let checked = decided(Some(&night), &lint, &engineer(), &given);
    let accepted = decided(Some(&carrying("held")), &accept, &engineer(), &given);

    let set = Event::CheckSet(CheckSet {
        check: "lint".parse().unwrap(),
        subject: Open::Known(Subject::Card),
        stages: vec![Open::Known(Stage::Landing)],
        state: Open::Known(CheckState::Passed),
        url: None,
        detail: None,
    });
    assert_eq!(gate(&night, &given), Gate::Ungated);
    assert_eq!(
        tagged,
        [
            Err(Code::TagConflict),
            Err(Code::TagConflict),
            Err(Code::TagConflict)
        ]
    );
    assert_eq!(checked, Ok(vec![set]));
    assert_eq!(accepted, Err(Code::NotYours));
}

/// Returns a create of the card of the tests, of no type, with `channel:night`.
fn create_night() -> Command {
    Command::Create(Create {
        id: card_id(),
        title: "Last night's run went red".to_owned(),
        body: None,
        r#type: None,
        priority: None,
        tags: vec!["channel:night".parse().unwrap()],
        board: None,
        from: None,
        take: None,
    })
}

/// Returns the kinds of what `command` by `caller` writes with the facts `given`, joined by spaces, and the type of the card that it creates; or the code of its refusal.
fn created(caller: &Caller, given: &Given) -> Result<(String, Option<String>), Code> {
    let events = decided(None, &create_night(), caller, given)?;
    let kinds: Vec<&str> = events.iter().map(Event::kind).collect();
    let card_type = events.iter().find_map(|event| {
        let Event::CardCreated(created) = event else {
            return None;
        };
        created.r#type.as_ref().map(ToString::to_string)
    });
    Ok((kinds.join(" "), card_type))
}

/// A create with a tag read from the policy meets its setters, the one whose creating accepts, the type that it gives and its cap a day.
///
/// Scenario: `channel:night` may be set by an investigation's turns and by the extension `night`, lets `night` accept by creating, gives the type bug, and brings two cards a day at most. The extension `night`, an investigation's live turn and the extension 61 each create a card of no type with it, when it has brought one card today; ada creates one with it when it has brought two.
///
/// Expected behavior:
/// - the extension `night` writes `card.created`, `tag.added` and `card.accepted`, and the card is a bug;
/// - the investigation's turn writes `card.created` and `tag.added`, and the card is a bug;
/// - the extension 61, which is no setter of the tag, is refused `not_yours`;
/// - ada's create is refused `over_cap`.
#[test]
fn a_create_with_a_tag_read_from_the_policy_meets_its_setters_acceptor_type_and_cap() {
    let one = reading(1);
    let bug = Some("bug".to_owned());

    let met = [
        created(&Caller::Extension { actor: id(60) }, &one),
        created(&turn(Kind::Investigate, Attempt::Live), &one),
        created(&Caller::Extension { actor: id(61) }, &one),
        created(&engineer(), &reading(2)),
    ];

    assert_eq!(
        met,
        [
            Ok((
                "card.created tag.added card.accepted".to_owned(),
                bug.clone()
            )),
            Ok(("card.created tag.added".to_owned(), bug)),
            Err(Code::NotYours),
            Err(Code::OverCap),
        ]
    );
}
