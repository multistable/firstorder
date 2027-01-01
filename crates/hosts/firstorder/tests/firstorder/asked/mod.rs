// SPDX-License-Identifier: Apache-2.0
//! What access's check answers each command, beside what the board's own tables answer it. The table is a file of the board's tests, read here by its path: board's own test holds what each command asks and the board's answer, and this one the check's, since a context's domain reaches no other's and the program reaches both. The board's application asks the check of each command, and its own tests hold how it words each refusal.

use std::collections::BTreeSet;
use std::path::Path;

use access_domain::check::{
    At, Board, CallerGrants, Card, Cited, Denied, Grant, Missing, Resource, Target, check,
};
use access_domain::{DefaultRole, Relation, declares};
use serde_json::{Value, json};
use wire::access::{Caller, Connector, Kind, Permission, Role, Surface, Turn};
use wire::board::{ActorId, BoardId, CardId, Via};

/// The table, from this crate's folder.
const TABLE: &str = "../../contexts/board/domain/tests/domain/table/asked.txt";

/// The published language of the log, whose doors are how each sort of caller comes in.
const EVENTS: &str = include_str!("../../../../../../contracts/events.json");

/// The callers of the table, each with the actor that they are, or act as: a laptop its person, and the engineer at a page the engineer. They are each sort of caller, as `each_sort_of_caller_has_a_row` holds.
const CALLERS: [(&str, u128); 13] = [
    ("engineer", 1),
    ("owner", 2),
    ("reporter", 3),
    ("guest", 4),
    ("engineers_laptop", 1),
    ("reporters_laptop", 3),
    ("build", 5),
    ("investigation", 5),
    ("extension", 6),
    ("platform", 7),
    ("connector", 8),
    ("engineer_at_a_page", 1),
    ("automation", 9),
];

/// Each caller that the table names only in the cases where they are asked or answered otherwise than another, beside that other.
const LIKE: [(&str, &str); 2] = [
    ("engineer_at_a_page", "engineer"),
    ("automation", "platform"),
];

/// The acts for which a turn is judged as the person whose words it cites.
const CITED: [Permission; 3] = [
    Permission::CardAccept,
    Permission::CardWaive,
    Permission::CardWithdraw,
];

/// Returns the actor of the caller `name`.
fn actor(name: &str) -> ActorId {
    let known = CALLERS.iter().find(|(caller, _)| *caller == name);
    let (_, n) = known.unwrap_or_else(|| panic!("the table names a caller {name:?}, who is none"));
    ActorId::numbered(*n)
}

/// Returns the caller `name`. The check reads no role of a person's, so each is a guest's here.
fn caller(name: &str) -> Caller {
    let (actor, role) = (actor(name), Role::Guest);
    let turn = |kind| {
        Caller::Turn(Turn {
            actor,
            kind,
            card: CardId::numbered(100),
            number: wire::flow::TurnNumber::FIRST,
            live: true,
        })
    };
    let person = |surface| Caller::Person {
        actor,
        role,
        surface,
    };
    match name {
        "engineer" | "owner" | "reporter" | "guest" => person(Surface::CommandLine),
        "engineer_at_a_page" => person(Surface::Page),
        "engineers_laptop" | "reporters_laptop" => Caller::Laptop { actor, role },
        "build" => turn(Kind::Build),
        "investigation" => turn(Kind::Investigate),
        "extension" => Caller::Extension { actor },
        "automation" => Caller::Automation { actor },
        "platform" => Caller::Platform { actor },
        "connector" => Caller::Connector {
            connector: Connector::Linear,
            actor,
            role,
        },
        _ => panic!("the caller {name:?} is of no sort"),
    }
}

/// Returns whether `caller` is a session's turn.
fn is_turn(caller: &Caller) -> bool {
    match caller {
        Caller::Turn(_) => true,
        Caller::Person {
            actor: _,
            role: _,
            surface: _,
        }
        | Caller::Connector {
            connector: _,
            actor: _,
            role: _,
        }
        | Caller::Laptop { actor: _, role: _ }
        | Caller::Extension { actor: _ }
        | Caller::Automation { actor: _ }
        | Caller::Platform { actor: _ } => false,
    }
}

/// Returns the one grant of the caller `name`, a laptop's being its person's: the role of their name at the card's board, but `admin` at the organisation for the owner and the automation, an engineer's role for the connector's person and a reporter's for the extension; and none for a turn and the platform.
fn grants(name: &str) -> Vec<Grant> {
    let at_board = |role| {
        vec![Grant {
            role,
            at: At::Board(board()),
        }]
    };
    match name {
        "engineer" | "engineer_at_a_page" | "engineers_laptop" | "connector" => {
            at_board(DefaultRole::Engineer)
        }
        "reporter" | "reporters_laptop" | "extension" => at_board(DefaultRole::Reporter),
        "guest" => at_board(DefaultRole::Guest),
        "owner" | "automation" => vec![Grant {
            role: DefaultRole::Admin,
            at: At::Organisation,
        }],
        _ => Vec::new(),
    }
}

/// Returns what the caller `name` declares: a turn, what its kind does; the extension, a create and a comment, which are what the board's table of commands gives one; and nobody else anything.
fn declared(name: &str) -> BTreeSet<Permission> {
    match name {
        "build" => declares(Kind::Build),
        "investigation" => declares(Kind::Investigate),
        "extension" => BTreeSet::from([Permission::CardCreate, Permission::CardComment]),
        _ => BTreeSet::new(),
    }
}

/// Returns the board where the callers hold what they hold, and a turn's card is.
fn board() -> BoardId {
    "main".parse().unwrap()
}

/// Returns the other board, where nobody holds anything but by the organisation.
fn another() -> BoardId {
    "side".parse().unwrap()
}

/// A case of the table, as it opens: its name, what access is told of its card, and whose words its command cites.
struct Case<'a> {
    /// Its name.
    name: &'a str,
    /// What the permission is asked on.
    resource: Resource,
    /// Whom the command cites, by their name, or `nobody`.
    cited: &'a str,
}

impl<'a> Case<'a> {
    /// Reads the line that opens a case, `[<name>] on=… owner=… addressed=… cited=…`.
    fn read(line: &'a str) -> Self {
        let (name, facts) = line.split_once("] ").unwrap();
        let fact = |named: &str| {
            facts
                .split(' ')
                .find_map(|fact| fact.strip_prefix(named))
                .unwrap_or_else(|| panic!("the case {name:?} says no {named:?}"))
        };
        let on = Board {
            id: board(),
            open: true,
        };
        let mut relations = vec![(actor("reporter"), Relation::Reporter)];
        match fact("owner=") {
            "nobody" => {}
            owner => relations.push((actor(owner), Relation::Owner)),
        }
        match fact("addressed=") {
            "nobody" => {}
            "everyone" => {
                relations.extend(CALLERS.map(|(_, n)| (ActorId::numbered(n), Relation::Addressee)));
            }
            names => relations.extend(
                names
                    .split(',')
                    .map(|name| (actor(name), Relation::Addressee)),
            ),
        }
        let target = match fact("on=") {
            "board" => Target::Board(on),
            "another_board" => Target::Board(Board {
                id: another(),
                ..on
            }),
            _ => Target::Card(Card {
                board: on,
                id: CardId::numbered(100),
                relations,
            }),
        };
        Self {
            name: name.trim_start_matches('['),
            resource: Resource {
                organisation: "acme".parse().unwrap(),
                target,
            },
            cited: fact("cited="),
        }
    }

    /// Returns what the check answers the caller `name` who asks every one of `permissions` on the case's resource: `ok`, or the code of the first refusal.
    fn answers(&self, name: &str, permissions: &str) -> &'static str {
        for text in permissions.split('+') {
            let permission: Permission = serde_json::from_value(json!(text)).unwrap_or_else(|_| {
                panic!("the case {:?} asks {text:?}, no permission", self.name)
            });
            let caller = caller(name);
            let turn = is_turn(&caller);
            let words = turn && self.cited != "nobody" && CITED.contains(&permission);
            let asker = CallerGrants {
                board: turn.then(board),
                caller,
                organisation: self.resource.organisation.clone(),
                grants: grants(name),
                declared: declared(name),
                cited: words.then(|| Cited {
                    actor: actor(self.cited),
                    grants: grants(self.cited),
                }),
            };
            if let Err(denied) = check(&asker, permission, &self.resource) {
                return self.code(&asker, &denied);
            }
        }
        "ok"
    }

    /// Returns the code that a refusal of the check has: that of a card or a board that is not there where it is hidden from the caller; `person_only` where the act is a person's own, which the personal step says, and a laptop's ceiling that withholds a personal permission; and else `not_permitted`, a turn's whose kind does not declare the act among them.
    fn code(&self, asker: &CallerGrants, denied: &Denied) -> &'static str {
        let laptop = match asker.caller {
            Caller::Laptop { actor: _, role: _ } => true,
            Caller::Turn(_)
            | Caller::Person {
                actor: _,
                role: _,
                surface: _,
            }
            | Caller::Connector {
                connector: _,
                actor: _,
                role: _,
            }
            | Caller::Extension { actor: _ }
            | Caller::Automation { actor: _ }
            | Caller::Platform { actor: _ } => false,
        };
        let withheld = denied.missing == Missing::Ceiling && denied.permission.personal() && laptop;
        if denied.missing == Missing::Resource {
            match &self.resource.target {
                Target::Board(_) => "bad_ref",
                Target::Card(_) | Target::Organisation | Target::FirstPool => "no_card",
            }
        } else if denied.missing == Missing::OwnAct || withheld {
            "person_only"
        } else {
            "not_permitted"
        }
    }

    /// Returns what an answer to an ask of a sort that this program does not know gets of the check, from the caller `name`: `newer_card`, but where the card is hidden from them.
    fn of_no_known_sort(&self, name: &str) -> &'static str {
        match self.answers(name, "card.read") {
            hidden @ "no_card" => hidden,
            _ => "newer_card",
        }
    }
}

/// Returns how the answer of the board's own tables and the check's differ, as the table says it.
fn differ(own: &str, answer: &str) -> &'static str {
    match (own, answer) {
        ("ok", "ok") => "-",
        ("ok", _) => "the check refuses, the board allows",
        (_, "ok") => "the check allows, the board refuses",
        (own, answer) if own == answer => "-",
        _ => "another code",
    }
}

/// Each sort of caller has a row, so that one that the program gains is asked here too: each door that the published language has for an act is the door of a caller of [`CALLERS`].
///
/// Scenario: the door of each caller is read beside the doors that `contracts/events.json` lists.
///
/// Expected behavior:
/// - the doors are the same, but for `slack`, of a connector, which `linear`, of the other, stands for.
#[test]
fn each_sort_of_caller_has_a_row() {
    let doors: BTreeSet<String> = CALLERS
        .iter()
        .map(|(name, _)| caller(name).via())
        .chain([Via::Slack])
        .map(|via| json!(via).as_str().unwrap().to_owned())
        .collect();

    let events: Value = serde_json::from_str(EVENTS).unwrap();
    let listed = &events["$defs"]["Via"]["x-known-values"];
    let listed: BTreeSet<String> = listed.as_object().unwrap().keys().cloned().collect();
    assert_eq!(doors, listed);
}

/// The check answers every command, from each caller of [`CALLERS`], as the board's table of what each command asks says, so that where it and the board's own tables part is written down.
///
/// Scenario: the table is read by its path. Each of its lines names callers, what they are asked, and the answer of the board's own tables, under a case that says who the card's owner is, to whom its ask is put and whose words are cited; each caller asks the check for each permission of it, with the grants that the table's head states. Two callers that a case does not name are asked as [`LIKE`] says.
///
/// Expected behavior:
/// - each line has five columns, and its fourth is the check's answer, `ok` or the code that its refusal has: `-` where no permission is asked, since a connector's door makes no check; `newer_card` where what is asked cannot be said; and `taken` for a turn on a card that a person holds, whose guard comes before the check;
/// - its fifth says how the board's answer and the check's differ.
#[test]
fn the_check_answers_every_command_as_the_golden_file_says() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(TABLE);
    let table = std::fs::read_to_string(&path).unwrap_or_else(|why| {
        panic!("board's table of what each command asks is not at {TABLE}, by which this test reads it: {why}")
    });
    let (mut opening, mut lines) = ("", Vec::new());
    for line in table
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        if line.starts_with('[') {
            opening = line;
            continue;
        }
        let columns: Vec<&str> = line.split(" | ").collect();
        let [callers, asked, own, answer, how] = columns[..] else {
            panic!("a line of the case {opening:?} has no answer of the check: {line}");
        };
        let callers = callers.split(' ');
        lines.extend(callers.map(|name| (opening, name, [asked, own, answer, how])));
    }
    for (name, like) in LIKE {
        let own = |case| lines.iter().any(|line| (line.0, line.1) == (case, name));
        let others = lines.iter().filter(|line| line.1 == like && !own(line.0));
        let others: Vec<_> = others.map(|line| (line.0, name, line.2)).collect();
        lines.extend(others);
    }
    assert_eq!(lines.len(), 140 * CALLERS.len());
    for (opening, name, [asked, own, answer, how]) in lines {
        let case = Case::read(opening);
        let expected = match asked {
            "a connector alone" => ("-", "a door of its own"),
            "unknown" => {
                let answer = case.of_no_known_sort(name);
                (answer, differ(own, answer))
            }
            _ if own == "taken" => ("taken", "-"),
            permissions => {
                let answer = case.answers(name, permissions);
                (answer, differ(own, answer))
            }
        };
        assert_eq!((answer, how), expected, "{}: {name}", case.name);
    }
}
