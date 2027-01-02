// SPDX-License-Identifier: Apache-2.0
//! What each command asks of each sort of caller, beside what the board answers it by its own tables: every row of the command table, every move, and the arguments that change what a command asks, against one golden file. The program's tests read the same file, and hold its last two columns to access's check, since no context's domain reaches another's.

use std::collections::{BTreeMap, BTreeSet};

use firstorder_board_domain::{Asked, asked, decide, of_a_card};
use serde_json::json;
use wire::Open;
use wire::access::{Caller, Permission, Role as PersonRole, Surface};
use wire::board::{ActorId, Addressee, Command, Create, Role, SIGNOFF, TagAdded};
use wire::endpoints::{Asks, declared as endpoints};

use super::{TABLE, callers, card_for, command_for, marked};
use crate::fixtures::{a_bug, ada, engineer, id, now, reporter};

mod cases;

use cases::{Case, carrying, guarded, in_effect, moving, untag};

/// The callers' names in the golden file, in the order of [`senders`].
pub(crate) const NAMES: [&str; 13] = [
    "engineer",
    "owner",
    "reporter",
    "guest",
    "engineers_laptop",
    "reporters_laptop",
    "build",
    "investigation",
    "extension",
    "platform",
    "connector",
    "engineer_at_a_page",
    "automation",
];

/// Each caller that the golden file names only in the cases where they are asked or answered otherwise than another, beside that other.
const LIKE: [(&str, &str); 2] = [
    ("engineer_at_a_page", "engineer"),
    ("automation", "platform"),
];

/// Returns the callers of the golden file: those of [`callers`], with each person of them at their command line; the engineer again, at a page; and an automation.
pub(crate) fn senders() -> Vec<Caller> {
    let people = [
        (ada(), PersonRole::Engineer),
        (id(5), PersonRole::Owner),
        (reporter(), PersonRole::Reporter),
        (id(4), PersonRole::Guest),
    ];
    let typing = people.map(|(actor, role)| Caller::Person {
        actor,
        role,
        surface: Surface::CommandLine,
    });
    let agents = callers().into_iter().skip(typing.len());
    typing
        .into_iter()
        .chain(agents)
        .chain([engineer(), Caller::Automation { actor: id(80) }])
        .collect()
}

/// Returns the names of those whom `is` picks among the people and the agents that send the commands, a laptop being its person, and whoever is at a page the same at their command line: `everyone` where it picks all, and `nobody` where it picks none.
fn named(is: impl Fn(ActorId) -> bool) -> String {
    let senders: Vec<(&str, Caller)> = NAMES
        .into_iter()
        .zip(senders())
        .filter(|(name, _)| !name.ends_with("_laptop") && !name.ends_with("_page"))
        .collect();
    let picked: Vec<&str> = senders
        .iter()
        .filter(|(_, caller)| is(*caller.actor()))
        .map(|(name, _)| *name)
        .collect();
    if picked.is_empty() {
        "nobody".to_owned()
    } else if picked.len() == senders.len() {
        "everyone".to_owned()
    } else {
        picked.join(",")
    }
}

/// Returns the line that opens `case` in the golden file: its name, and what access is to be told of its card. No command cites a person's words, so each line says `cited=nobody`.
fn opening(case: &Case) -> String {
    let Some(card) = &case.card else {
        let on = if json!(case.command)["args"]["board"].is_null() {
            "board"
        } else {
            "another_board"
        };
        return format!(
            "[{}] on={on} owner=nobody addressed=nobody cited=nobody",
            case.name
        );
    };
    assert_eq!(card.reporter, reporter(), "{}", case.name);
    let to = if case.command == command_for("answer") {
        card.asks.get(&id(50)).map(|ask| ask.put.to.clone())
    } else if json!(case.command)["args"]["check"] == SIGNOFF {
        Some(Open::Known(Addressee::Engineer))
    } else {
        None
    };
    format!(
        "[{}] on=card owner={} addressed={} cited=nobody",
        case.name,
        named(|actor| actor == card.owner),
        named(|actor| to.as_ref().is_some_and(|to| card.addresses(to, actor))),
    )
}

/// Returns `asked` as the golden file writes it.
fn written(asked: &Asked) -> String {
    match asked {
        Asked::Permissions { first, also } => std::iter::once(first)
            .chain(also)
            .map(Permission::to_string)
            .collect::<Vec<_>>()
            .join("+"),
        Asked::Connector => "a connector alone".to_owned(),
        Asked::Unknown => "unknown".to_owned(),
    }
}

/// Every command asks of every sort of caller what the golden file says, and is answered by the board's own tables as it says.
///
/// Scenario: each case of the golden file is sent by each of the thirteen callers: the rows of the command table; a create that takes its card, one on another board and creates with a tag; every move between two roles, and one of a card that another owns; a guarded tag by its setters; the tag `paused`, added, removed and created with; the edit and the withdrawal of a guest's own comment; an answer to each sort of ask; an ask's withdrawal by who asked it; and the checks `signoff` and `ci`.
///
/// Expected behavior:
/// - what each asks and the board's answer are the second and the third column of `asked.txt`, for its case, whose facts are its card's, and for its caller;
/// - the file holds no other line: 133 cases, each with every caller once, two of them as [`LIKE`] says.
#[test]
fn every_command_asks_and_is_answered_as_the_golden_file_says() {
    let mut golden = Vec::new();
    let mut opening_line = "";
    for line in include_str!("asked.txt")
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        if line.starts_with('[') {
            opening_line = line;
            continue;
        }
        let columns: Vec<&str> = line.split(" | ").collect();
        let answer = format!("{} | {}", columns[1], columns[2]);
        let callers = columns[0].split(' ');
        golden.extend(callers.map(|caller| (opening_line, caller, answer.clone())));
    }
    for (name, like) in LIKE {
        let own = |case| golden.iter().any(|line| (line.0, line.1) == (case, name));
        let others = golden.iter().filter(|line| line.1 == like && !own(line.0));
        let others: Vec<_> = others.map(|line| (line.0, name, line.2.clone())).collect();
        golden.extend(others);
    }
    let mut judged = BTreeSet::new();
    for case in cases::every() {
        let opening = opening(&case);
        let card = case.card.as_ref();
        for (name, caller) in NAMES.into_iter().zip(senders()) {
            let asks = asked(&case.command, card, &caller, &case.given.tags);
            let today = match decide(card, &case.command, &caller, &case.given, now()) {
                Ok(_) => "ok".to_owned(),
                Err(refusal) => refusal.code().to_string(),
            };
            judged.insert(format!("{opening} {name} | {} | {today}", written(&asks)));
        }
    }

    assert_eq!(golden.len(), 133 * NAMES.len());
    let golden = golden.into_iter();
    let golden: BTreeSet<String> = golden
        .map(|(case, caller, answer)| format!("{case} {caller} | {answer}"))
        .collect();
    let unwritten: Vec<_> = judged.difference(&golden).collect();
    let unjudged: Vec<_> = golden.difference(&judged).collect();
    assert_eq!((unwritten, unjudged), (Vec::new(), Vec::new()));
}

/// The permissions that are asked of somebody who acts on a card, or reads it, are those that its commands ask of some caller, and its two reads'.
///
/// Scenario: each case of the golden file whose card is there is sent by each of the thirteen callers.
///
/// Expected behavior:
/// - the permissions of a card are each one that any of them is asked, with `card.read` and `private.read`, which no command asks, and no other: `card.create`, which is asked of a board, is not among them.
#[test]
fn the_permissions_of_a_card_are_those_that_its_commands_and_its_reads_ask() {
    let mut expected = BTreeSet::from([Permission::CardRead, Permission::PrivateRead]);
    for case in cases::every() {
        let Some(card) = &case.card else { continue };
        for caller in senders() {
            let asks = asked(&case.command, Some(card), &caller, &case.given.tags);
            if let Asked::Permissions { first, also } = asks {
                expected.extend(also);
                expected.insert(first);
            }
        }
    }

    assert_eq!(of_a_card(), expected);
}

/// A command that means no other act asks the permission of its endpoint first, and one whose endpoint asks a connector asks no permission.
///
/// Scenario: each row of the command table is sent by an engineer, a move from working into needing a person in the place of its own, which declines, and is read beside the row of its endpoint.
///
/// Expected behavior:
/// - the first permission that it asks is its endpoint's, for each of the 32 commands whose endpoint names one;
/// - `confirm-shown` asks a connector alone, as its endpoint does.
#[test]
fn a_command_that_means_no_other_act_asks_its_endpoints_permission_first() {
    let plain_move = moving(Role::Working, Role::NeedsPerson);
    let mut permissions = 0;
    for (name, _) in TABLE {
        let (command, card) = if *name == "move" {
            (plain_move.command.clone(), plain_move.card.clone())
        } else {
            (command_for(name), card_for(name))
        };
        let act = name.replace('_', "-");
        let endpoint = endpoints()
            .find(|endpoint| endpoint.collection == "cards" && endpoint.act == act)
            .unwrap();

        let asks = asked(&command, card.as_ref(), &engineer(), &BTreeMap::new());

        match endpoint.asks {
            Asks::Permissions { first, also } => {
                permissions += 1;
                let also = also.iter().copied().collect();
                let expected = Asked::Permissions { first, also };
                assert_eq!(asks, expected, "{name}");
            }
            Asks::Connector => assert_eq!((*name, asks), ("confirm_shown", Asked::Connector)),
            Asks::Pool | Asks::Signature => {
                panic!("`{name}`: a command's endpoint takes no person's token")
            }
            Asks::Attempt => panic!("`{name}`: a command's endpoint takes an attempt's token"),
            Asks::OwnOr(_) | Asks::Themselves => {
                panic!("`{name}`: a command's endpoint always asks something of its caller")
            }
        }
    }
    assert_eq!(permissions, 32);
}

/// Removing a tag asks by the tag as the card carries it, and by its declaration where the card carries none.
///
/// Scenario: an engineer untags `urgent`: a card that carries it plain while the policy declares it; one that carries it as declared while the policy declares it no more; one that carries it as declared, and still is; and one that does not carry it, while the policy declares it.
///
/// Expected behavior:
/// - the first two ask `card.tag`, since the tag has no effect to remove;
/// - the last two ask `card.tag_guarded`.
#[test]
fn an_untag_asks_by_the_tag_as_the_card_carries_it() {
    let declaring = guarded(Vec::new());
    let undeclared = BTreeMap::new();
    let plain = TagAdded {
        plain: true,
        ..in_effect()
    };

    for (card, tags, permission) in [
        (carrying(plain), &declaring, Permission::CardTag),
        (carrying(in_effect()), &undeclared, Permission::CardTag),
        (
            carrying(in_effect()),
            &declaring,
            Permission::CardTagGuarded,
        ),
        (marked(), &declaring, Permission::CardTagGuarded),
    ] {
        let expected = Asked::Permissions {
            first: permission,
            also: BTreeSet::new(),
        };
        assert_eq!(
            asked(&untag(), Some(&card), &engineer(), tags),
            expected,
            "{:?}",
            card.tags
        );
    }
}

/// A create asks for the card that it takes and for each of its tags together, each permission once.
///
/// Scenario: an engineer creates a card, taking it, with two plain tags and the guarded tag `urgent`.
///
/// Expected behavior:
/// - it asks `card.create` first, and `card.take`, `card.tag` and `card.tag_guarded` beside it, once each.
#[test]
fn a_create_asks_for_what_it_takes_and_for_each_tag_together() {
    let create = Command::Create(Create {
        take: Some(true),
        tags: ["later", "urgent", "triage"]
            .map(|tag| tag.parse().unwrap())
            .to_vec(),
        ..a_bug()
    });

    assert_eq!(
        asked(&create, None, &engineer(), &guarded(Vec::new())),
        Asked::Permissions {
            first: Permission::CardCreate,
            also: BTreeSet::from([
                Permission::CardTake,
                Permission::CardTag,
                Permission::CardTagGuarded,
            ]),
        }
    );
}
