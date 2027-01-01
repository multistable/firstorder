// SPDX-License-Identifier: Apache-2.0
//! The cases of the golden file of what each command asks: each a command, the card that it is sent to, and what it is decided with.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use firstorder_board_domain::{Brief, Card, Closed, Decision, Declared, Given, ROLES, Setter};
use serde_json::json;
use wire::Open;
use wire::access::Kind;
use wire::board::{
    ActorId, Addressee, AskKind, Command, CommentId, Create, Role, SIGNOFF, Tag, TagAdded, TagId,
    Untag,
};

use super::super::{TABLE, card_for, command_for, given_for, marked};
use crate::fixtures::{
    a_bug, ada, at, declared, engineer, given, grace, id, in_role, now, pausable, paused, reporter,
    stop,
};

/// Returns every case of the golden file.
pub(super) fn every() -> Vec<Case> {
    [
        rows(),
        creates(),
        moves(),
        guarded_tags(),
        reserved_tag(),
        guests_words(),
        asks(),
        checks(),
    ]
    .concat()
}

/// One case of the golden file: a command, the card that it is sent to, and what it is decided with.
#[derive(Clone)]
pub(super) struct Case {
    /// Its name.
    pub(super) name: String,
    /// The card, or none for a create.
    pub(super) card: Option<Card>,
    /// The command.
    pub(super) command: Command,
    /// What the decision is given.
    pub(super) given: Given,
}

/// Returns the case `name` of `command` to `card`, given the declared tags `tags`.
fn case(name: &str, card: Option<Card>, command: Command, tags: BTreeMap<TagId, Declared>) -> Case {
    Case {
        name: name.to_owned(),
        card,
        command,
        given: Given { tags, ..given() },
    }
}

/// Returns the command `name` with the arguments `args`.
fn command(name: &str, args: &serde_json::Value) -> Command {
    serde_json::from_value(json!({ "command": name, "args": args })).unwrap()
}

/// Returns the policy's one declared tag, `urgent`, which `setters` may set.
pub(super) fn guarded(setters: Vec<Setter>) -> BTreeMap<TagId, Declared> {
    let declared = Declared {
        setters,
        ..declared()
    };
    BTreeMap::from([("urgent".parse().unwrap(), declared)])
}

/// Returns the marked bug as it carries `added`.
pub(super) fn carrying(added: TagAdded) -> Card {
    let mut card = marked();
    card.tags.insert(added.tag.clone(), added);
    card
}

/// Returns the tag `urgent` as a card carries it that was given it while the policy declared it.
pub(super) fn in_effect() -> TagAdded {
    TagAdded {
        tag: "urgent".parse().unwrap(),
        plain: false,
        reason: None,
    }
}

/// Returns the untag of `urgent`.
pub(super) fn untag() -> Command {
    Command::Untag(Untag {
        tag: "urgent".parse().unwrap(),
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

/// Returns the creates that ask more than `card.create`, and one on another board than the one where the callers hold what they hold and a turn's card is.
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
    let elsewhere = Command::Create(Create {
        board: Some("side".parse().unwrap()),
        ..a_bug()
    });
    vec![
        case(
            "create, on another board than its card's",
            None,
            elsewhere,
            BTreeMap::new(),
        ),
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

/// Returns the marked bug as it stands in `role`, briefed an hour ago, and closed now where `role` closes it, so that no condition of the agent's table stops a move: with a yes where the card came there past the gate, and with nothing decided in intake, in waiting for a yes and in dropped.
fn standing(role: Role) -> Card {
    let closed = (role == Role::Done || role == Role::Dropped).then_some(Closed {
        stop: stop(&engineer(), now(), None),
        how: None,
    });
    let decision = match role {
        Role::Intake | Role::WaitingForYes | Role::Dropped => Decision::Awaited,
        Role::WaitingToStart
        | Role::Working
        | Role::NeedsPerson
        | Role::AwaitingSignoff
        | Role::Landing
        | Role::Done => Decision::Accepted {
            brief_revision: Some(NonZeroU32::MIN),
        },
    };
    Card {
        decision,
        brief: Some(Brief {
            comment: id(30),
            revision: NonZeroU32::MIN,
            at: at("2026-12-19T11:00:00Z"),
        }),
        closed,
        ..in_role(&marked(), role)
    }
}

/// Returns the move of a card from `from` into `to`.
pub(super) fn moving(from: Role, to: Role) -> Case {
    let written = |role: Role| json!(role).as_str().unwrap().to_owned();
    case(
        &format!("move, {} into {}", written(from), written(to)),
        Some(standing(from)),
        command("move", &json!({ "to": to })),
        BTreeMap::new(),
    )
}

/// Returns every move from one role into another, and one of a card that another than its reporter owns.
fn moves() -> Vec<Case> {
    let mut cases: Vec<Case> = ROLES
        .into_iter()
        .flat_map(|from| {
            ROLES
                .into_iter()
                .filter(move |to| *to != from)
                .map(move |to| moving(from, to))
        })
        .collect();
    let dropped = moving(Role::Working, Role::Dropped);
    cases.push(Case {
        name: format!("{}, of a card that another owns", dropped.name),
        card: dropped.card.map(|card| Card {
            owner: grace(),
            ..card
        }),
        ..dropped
    });
    cases
}

/// Returns the tag and the untag of a guarded tag, by whom the policy names as its setter: nobody, builds, the reporter, or the extension.
fn guarded_tags() -> Vec<Case> {
    let tag = Command::Tag(Tag {
        tag: "urgent".parse().unwrap(),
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

/// Returns the create, the tag and the untag that name `paused`, which the policy declares, and says that the extension sets.
fn reserved_tag() -> Vec<Case> {
    let tag = || "paused".parse().unwrap();
    let mut tags = pausable().tags;
    for paused in tags.values_mut() {
        paused.setters = vec![Setter::Actor(id(60))];
    }
    let create = Command::Create(Create {
        tags: vec![tag()],
        ..a_bug()
    });
    let marks = [
        ("create, with the tag `paused`", None, create),
        (
            "tag, `paused`",
            Some(marked()),
            Command::Tag(Tag { tag: tag() }),
        ),
        (
            "untag, `paused`",
            Some(paused(marked())),
            Command::Untag(Untag { tag: tag() }),
        ),
    ];
    marks
        .into_iter()
        .map(|(name, card, command)| case(name, card, command, tags.clone()))
        .collect()
}

/// Returns the edit and the withdrawal of a comment that the guest wrote, on the marked bug, which they neither reported nor own.
fn guests_words() -> Vec<Case> {
    let mut card = marked();
    let mut said = card.comments.get(&id(32)).unwrap().clone();
    said.author = id(4);
    let theirs: CommentId = id(33);
    card.comments.insert(theirs, said);
    [
        (
            "edit",
            json!({ "comment": theirs, "body": "Still needed." }),
        ),
        ("withdraw", json!({ "comment": theirs })),
    ]
    .into_iter()
    .map(|(act, args)| {
        case(
            &format!("{act}_comment, the guest's own"),
            Some(card.clone()),
            command(&format!("{act}-comment"), &args),
            BTreeMap::new(),
        )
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
