// SPDX-License-Identifier: Apache-2.0
//! What each command asks of each sort of caller, beside what the board answers it by its own tables: every row of the command table, every move, and the arguments that change what a command asks, against one golden file. The program's tests read the same file, and hold its last two columns to access's check, since no context's domain reaches another's.

use std::collections::{BTreeMap, BTreeSet};

use firstorder_board_domain::{Asked, asked, decide};
use serde_json::json;
use wire::Open;
use wire::access::{Caller, Permission};
use wire::board::{ActorId, Addressee, Command, CommentId, Create, Role, SIGNOFF, TagAdded};
use wire::endpoints::{Asks, declared as endpoints};

use super::{TABLE, callers, card_for, command_for, marked};
use crate::fixtures::{a_bug, engineer, id, now, reporter};

mod cases;

use cases::{Case, carrying, guarded, in_effect, moving, untag};

/// The callers' names in the golden file, in the order of [`callers`].
const NAMES: [&str; 11] = [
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
];

/// Returns the names of those whom `is` picks among the people and the agents that send the commands, a laptop being its person: `everyone` where it picks all, and `nobody` where it picks none.
fn named(is: impl Fn(ActorId) -> bool) -> String {
    let senders: Vec<(&str, Caller)> = NAMES
        .into_iter()
        .zip(callers())
        .filter(|(name, _)| !name.ends_with("_laptop"))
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

/// Returns the line that opens `case` in the golden file: its name, and what access is to be told of its card.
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
    let cites: Option<CommentId> =
        serde_json::from_value(json!(case.command)["args"]["cites"].clone()).unwrap();
    let author = cites.map(|comment| card.comments.get(&comment).unwrap().author);
    format!(
        "[{}] on=card owner={} addressed={} cited={}",
        case.name,
        named(|actor| actor == card.owner),
        named(|actor| to.as_ref().is_some_and(|to| card.addresses(to, actor))),
        named(|actor| author == Some(actor)),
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
/// Scenario: each case of the golden file is sent by each of the eleven callers: the rows of the command table; a create that takes its card, one on another board and creates with a tag; every move between two roles, one of a card that another owns, and those that cite a person's words; an acceptance and a waiver by whom they cite; a guarded tag by its setters; the edit and the withdrawal of a guest's own comment; an answer to each sort of ask; an ask's withdrawal by who asked it; and the checks `signoff` and `ci`.
///
/// Expected behavior:
/// - what each asks and the board's answer are the second and the third column of `asked.txt`, for its case, whose facts are its card's, and for its caller;
/// - the file holds no other line: 134 cases, each with every caller once.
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
        golden.extend(
            columns[0]
                .split(' ')
                .map(|caller| format!("{opening_line} {caller} | {} | {}", columns[1], columns[2])),
        );
    }
    let mut judged = BTreeSet::new();
    for case in cases::every() {
        let opening = opening(&case);
        let card = case.card.as_ref();
        for (name, caller) in NAMES.into_iter().zip(callers()) {
            let asks = asked(&case.command, card, &caller, &case.given.tags);
            let today = match decide(card, &case.command, &caller, &case.given, now()) {
                Ok(_) => "ok".to_owned(),
                Err(refusal) => refusal.code().to_string(),
            };
            judged.insert(format!("{opening} {name} | {} | {today}", written(&asks)));
        }
    }

    assert_eq!(golden.len(), 134 * NAMES.len());
    let golden: BTreeSet<String> = golden.into_iter().collect();
    let unwritten: Vec<_> = judged.difference(&golden).collect();
    let unjudged: Vec<_> = golden.difference(&judged).collect();
    assert_eq!((unwritten, unjudged), (Vec::new(), Vec::new()));
}

/// A command that means no other act asks the permission of its endpoint first, and one whose endpoint asks a connector asks no permission.
///
/// Scenario: each row of the command table is sent by an engineer, a move from working into needing a person in the place of its own, which declines, and is read beside the row of its endpoint.
///
/// Expected behavior:
/// - the first permission that it asks is its endpoint's, for each of the 26 commands whose endpoint names one;
/// - `confirm-shown` asks a connector alone, as its endpoint does.
#[test]
fn a_command_that_means_no_other_act_asks_its_endpoints_permission_first() {
    let plain_move = moving(Role::Working, Role::NeedsPerson, None);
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
            Asks::Permission(permission) => {
                permissions += 1;
                let expected = Asked::Permissions {
                    first: permission,
                    also: BTreeSet::new(),
                };
                assert_eq!(asks, expected, "{name}");
            }
            Asks::Connector => assert_eq!((*name, asks), ("confirm_shown", Asked::Connector)),
            Asks::Pool | Asks::Signature => {
                panic!("`{name}`: a command's endpoint takes no person's token")
            }
            Asks::Attempt => panic!("`{name}`: a command's endpoint takes an attempt's token"),
        }
    }
    assert_eq!(permissions, 26);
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
