// SPDX-License-Identifier: Apache-2.0
//! What each command asks of each sort of caller, beside what the board answers it today: every row of the command table, every move, and the arguments that change what a command asks, against one golden file. The program's tests read the same file, and hold its last two columns to access's check, since no context's domain reaches another's.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use firstorder_board_domain::{
    Asked, Author, Brief, Card, Closed, Declared, Given, ROLES, Setter, asked, decide,
};
use serde_json::json;
use wire::Open;
use wire::access::{Caller, Kind, Permission, Role as PersonRole};
use wire::board::{
    ActorId, Addressee, AskKind, Command, CommentId, Create, Role, SIGNOFF, Tag, TagAdded, TagName,
    Untag,
};
use wire::endpoints::{Asks, declared as endpoints};

use super::{TABLE, callers, card_for, command_for, given_for, marked};
use crate::fixtures::{
    a_bug, ada, at, declared, engineer, given, grace, id, in_role, now, reporter,
};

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

/// One case of the golden file: a command, the card that it is sent to, and what it is decided with.
#[derive(Clone)]
struct Case {
    /// Its name.
    name: String,
    /// The card, or none for a create.
    card: Option<Card>,
    /// The command.
    command: Command,
    /// What the decision is given.
    given: Given,
}

/// Returns the case `name` of `command` to `card`, given the declared tags `tags`.
fn case(
    name: &str,
    card: Option<Card>,
    command: Command,
    tags: BTreeMap<TagName, Declared>,
) -> Case {
    Case {
        name: name.to_owned(),
        card,
        command,
        given: Given { tags, ..given() },
    }
}

/// Returns `case`, whose command cites words of the engineer's, comment 30, or of the reporter's, comment 32.
fn citing(case: Case, role: PersonRole) -> Case {
    let given = Given {
        cited: Some(Author::Person(role)),
        ..case.given
    };
    Case { given, ..case }
}

/// Returns the command `name` with the arguments `args`.
fn command(name: &str, args: &serde_json::Value) -> Command {
    serde_json::from_value(json!({ "command": name, "args": args })).unwrap()
}

/// Returns the comment numbered `n`, as a command cites it.
fn comment(n: u128) -> CommentId {
    id(n)
}

/// Returns the policy's one declared tag, `urgent`, which `setters` may set.
fn guarded(setters: Vec<Setter>) -> BTreeMap<TagName, Declared> {
    let declared = Declared {
        setters,
        ..declared()
    };
    BTreeMap::from([("urgent".parse().unwrap(), declared)])
}

/// Returns the marked bug as it carries `added`.
fn carrying(added: TagAdded) -> Card {
    let mut card = marked();
    card.tags.insert(added.name.clone(), added);
    card
}

/// Returns the tag `urgent` as a card carries it that was given it while the policy declared it.
fn in_effect() -> TagAdded {
    TagAdded {
        name: "urgent".parse().unwrap(),
        plain: false,
    }
}

/// Returns the untag of `urgent`.
fn untag() -> Command {
    Command::Untag(Untag {
        name: "urgent".parse().unwrap(),
    })
}

/// Returns the rows of the command table but the move's, whose cases are [`moves`].
fn rows() -> Vec<Case> {
    TABLE
        .iter()
        .filter(|(name, _)| *name != "move")
        .map(|(name, _)| Case {
            name: (*name).to_owned(),
            card: card_for(name),
            command: command_for(name),
            given: given_for(name),
        })
        .collect()
}

/// Returns the creates that ask more than `card.create`.
fn creates() -> Vec<Case> {
    let tagged = |name: &str| {
        Command::Create(Create {
            tags: vec![name.parse().unwrap()],
            ..a_bug()
        })
    };
    let taking = Command::Create(Create {
        take: Some(true),
        ..a_bug()
    });
    let reporters = guarded(vec![Setter::Actor(reporter())]);
    vec![
        case("create, taking it", None, taking, BTreeMap::new()),
        case(
            "create, with a plain tag",
            None,
            tagged("later"),
            BTreeMap::new(),
        ),
        case(
            "create, with a guarded tag",
            None,
            tagged("urgent"),
            guarded(Vec::new()),
        ),
        case(
            "create, with a guarded tag that the reporter sets",
            None,
            tagged("urgent"),
            reporters,
        ),
    ]
}

/// Returns the marked bug as it stands in `role`, briefed an hour ago, and closed now where `role` closes it, so that no condition of the agent's table stops a move.
fn standing(role: Role) -> Card {
    let closed = (role == Role::Done || role == Role::Dropped).then_some(Closed {
        at: now(),
        how: None,
    });
    Card {
        brief: Some(Brief {
            comment: comment(30),
            revision: NonZeroU32::MIN,
            at: at("2026-12-19T11:00:00Z"),
        }),
        closed,
        ..in_role(&marked(), role)
    }
}

/// Returns the move of a card from `from` into `to`, which cites the engineer's words, comment 30, the reporter's, comment 32, or none.
fn moving(from: Role, to: Role, author: Option<PersonRole>) -> Case {
    let written = |role: Role| json!(role).as_str().unwrap().to_owned();
    let (words, whose) = match author {
        None => (None, ""),
        Some(PersonRole::Engineer | PersonRole::Owner) => {
            (Some(comment(30)), ", citing the engineer")
        }
        Some(PersonRole::Reporter | PersonRole::Guest) => {
            (Some(comment(32)), ", citing the reporter")
        }
    };
    let sent = case(
        &format!("move, {} into {}{whose}", written(from), written(to)),
        Some(standing(from)),
        command("move", &json!({ "to": to, "cites": words })),
        BTreeMap::new(),
    );
    author.map_or(sent.clone(), |role| citing(sent, role))
}

/// Returns every move from one role into another, one of a card that another than its reporter owns, and those of a turn that cites a person's words.
fn moves() -> Vec<Case> {
    let mut cases: Vec<Case> = ROLES
        .into_iter()
        .flat_map(|from| {
            ROLES
                .into_iter()
                .filter(move |to| *to != from)
                .map(move |to| moving(from, to, None))
        })
        .collect();
    let dropped = moving(Role::Working, Role::Dropped, None);
    cases.push(Case {
        name: format!("{}, of a card that another owns", dropped.name),
        card: dropped.card.map(|card| Card {
            owner: grace(),
            ..card
        }),
        ..dropped
    });
    let (engineers, reporters) = (Some(PersonRole::Engineer), Some(PersonRole::Reporter));
    cases.extend([
        moving(Role::Intake, Role::WaitingToStart, engineers),
        moving(Role::WaitingForYes, Role::WaitingToStart, reporters),
        moving(Role::Intake, Role::Dropped, reporters),
        moving(Role::Intake, Role::Dropped, engineers),
        moving(Role::Working, Role::WaitingToStart, engineers),
        moving(Role::Working, Role::Dropped, reporters),
        moving(Role::Working, Role::Done, engineers),
    ]);
    cases
}

/// Returns an acceptance and a waiver that cite nobody, and an acceptance that cites the reporter.
fn citations() -> Vec<Case> {
    let nobody = |name: &str, args: &serde_json::Value| {
        case(
            &format!("{name}, citing nobody"),
            Some(marked()),
            command(name, args),
            BTreeMap::new(),
        )
    };
    let reporters = case(
        "accept, citing the reporter",
        Some(marked()),
        command(
            "accept",
            &json!({ "brief_revision": 1, "cites": comment(32) }),
        ),
        BTreeMap::new(),
    );
    vec![
        nobody("accept", &json!({ "brief_revision": 1 })),
        citing(reporters, PersonRole::Reporter),
        nobody(
            "waive",
            &json!({ "check": "lint", "subject": "card", "reason": "It runs at night." }),
        ),
    ]
}

/// Returns the tag and the untag of a guarded tag, by whom the policy names as its setter: nobody, builds, the reporter, or the extension.
fn guarded_tags() -> Vec<Case> {
    let tag = Command::Tag(Tag {
        name: "urgent".parse().unwrap(),
    });
    [
        ("", Vec::new()),
        (" that builds set", vec![Setter::Kind(Kind::Build)]),
        (" that the reporter sets", vec![Setter::Actor(reporter())]),
        (" that the extension sets", vec![Setter::Actor(id(60))]),
    ]
    .into_iter()
    .flat_map(|(whom, setters)| {
        let tags = guarded(setters);
        [
            case(
                &format!("tag, a guarded tag{whom}"),
                Some(marked()),
                tag.clone(),
                tags.clone(),
            ),
            case(
                &format!("untag, a guarded tag{whom}"),
                Some(carrying(in_effect())),
                untag(),
                tags,
            ),
        ]
    })
    .collect()
}

/// Returns the bug whose ask 50 is of `kind`, put to `to` by `asker`, and whose engineer is ada.
fn asking(kind: Open<AskKind>, to: Addressee, asker: ActorId) -> Card {
    let mut card = marked();
    card.engineer = Some(ada());
    let ask = card.asks.get_mut(&id(50)).unwrap();
    ask.asker = asker;
    ask.put.kind = kind;
    ask.put.to = Open::Known(to);
    card
}

/// Returns the answers to each sort of ask, and the withdrawals of an ask by who asked it.
fn asks() -> Vec<Case> {
    let answer = |what: &str, card| {
        case(
            &format!("answer, {what}"),
            Some(card),
            command_for("answer"),
            BTreeMap::new(),
        )
    };
    let withdraw = |whose: &str, asker| {
        case(
            &format!("withdraw_ask, one that the {whose} asked"),
            Some(asking(
                Open::Known(AskKind::Question),
                Addressee::Everyone,
                asker,
            )),
            command_for("withdraw_ask"),
            BTreeMap::new(),
        )
    };
    let put = |kind, to| asking(Open::Known(kind), to, ada());
    let trial = put(AskKind::Trial, Addressee::Reporter);
    let anothers = Card {
        owner: grace(),
        ..trial.clone()
    };
    let newer = asking(
        Open::Unknown(json!("rehearsal")),
        Addressee::Everyone,
        ada(),
    );
    vec![
        answer(
            "a question put to the engineer",
            put(AskKind::Question, Addressee::Engineer),
        ),
        answer(
            "an acceptance put to the reporter",
            put(AskKind::Acceptance, Addressee::Reporter),
        ),
        answer(
            "a sign-off put to the engineer",
            put(AskKind::Signoff, Addressee::Engineer),
        ),
        answer("a trial put to the reporter, who owns the card", trial),
        answer(
            "a trial put to the reporter, where another owns the card",
            anothers,
        ),
        answer("an ask of a sort that this program does not know", newer),
        withdraw("turn", id(50)),
        withdraw("reporter", reporter()),
    ]
}

/// Returns the two checks that the board knows by name and that differ in who sets them: a sign-off, on a card whose engineer is ada, and continuous integration.
fn checks() -> Vec<Case> {
    [SIGNOFF, "ci"]
        .into_iter()
        .map(|name| {
            let card = Card {
                engineer: Some(ada()),
                ..marked()
            };
            case(
                &format!("check, `{name}`"),
                Some(card),
                command(
                    "check",
                    &json!({ "check": name, "subject": "card", "state": "passed" }),
                ),
                BTreeMap::new(),
            )
        })
        .collect()
}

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
        return format!(
            "[{}] on=board owner=nobody addressed=nobody cited=nobody",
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

/// Every command asks of every sort of caller what the golden file says, and is answered by the board today as it says.
///
/// Scenario: each case of the golden file is sent by each of the eleven callers: the rows of the command table; a create that takes its card and creates with a tag; every move between two roles, one of a card that another owns, and those that cite a person's words; an acceptance and a waiver by whom they cite; a guarded tag by its setters; an answer to each sort of ask; an ask's withdrawal by who asked it; and the checks `signoff` and `ci`.
///
/// Expected behavior:
/// - what each asks and the board's answer are the second and the third column of `asked.txt`, for its case, whose facts are its card's, and for its caller;
/// - the file holds no other line: 131 cases, each with every caller once.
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
    let cases = [
        rows(),
        creates(),
        moves(),
        citations(),
        guarded_tags(),
        asks(),
        checks(),
    ];
    let mut judged = BTreeSet::new();
    for case in cases.into_iter().flatten() {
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

    assert_eq!(golden.len(), 131 * NAMES.len());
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
