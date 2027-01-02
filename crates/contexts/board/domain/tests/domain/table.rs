// SPDX-License-Identifier: Apache-2.0
//! The command table of the page: who may send each command, for every sort of caller; in `answers`, which asks a laptop answers; in `asked`, what each command asks of them; and in `automations`, that the table gives an automation nothing.

#[cfg(test)]
mod answers;
#[cfg(test)]
pub(crate) mod asked;
#[cfg(test)]
mod automations;

use std::num::NonZeroU32;

use firstorder_board_domain::{Attempt, Card, Given, decide};
use serde_json::json;
use wire::access::{Caller, Connector, Kind, Role as PersonRole};
use wire::board::{
    Accept, Addressee, Answer, Ask, AskKind, AskOption, AskWithdrawn, Assign, Attach, Check,
    CheckState, Close, Closing, Command, Comment, ConfirmShown, Consult, Decline, Edit,
    EditComment, HandBack, Handover, Link, LinkKind, Need, Note, Pass, Pause, Piece, Proof, Reopen,
    Resume, SetOwner, Split, Subject, Tag, Take, Target, Unlink, Untag, Via, Waive, WithdrawAsk,
    WithdrawComment,
};
use wire::log::Event;
use wire::{Code, Sample};

use crate::fixtures::{
    a_file, ada, apply, bug, consulted, create_bug, engineer, given, grace, holding, id, in_role,
    now, pausable, paused, person, reporter, turn,
};

/// What each command meets from each sort of caller of [`callers`], in their order: `ok` where it is written, else its refusal's code.
const TABLE: &[(&str, &str)] = &[
    ("create", "ok ok ok ok ok ok not_yours ok ok ok ok"),
    (
        "edit",
        "ok ok not_yours not_yours ok not_yours not_yours not_yours not_yours not_yours ok",
    ),
    (
        "move",
        "ok ok ok not_yours person_only person_only person_column person_column not_yours not_yours ok",
    ),
    (
        "accept",
        "ok ok not_yours not_yours person_only person_only person_only person_only not_yours not_yours ok",
    ),
    (
        "decline",
        "ok ok not_yours not_yours person_only person_only person_only person_only not_yours not_yours ok",
    ),
    (
        "close",
        "ok ok not_yours not_yours ok not_yours not_yours not_yours not_yours not_yours ok",
    ),
    (
        "reopen",
        "ok ok not_yours not_yours person_only not_yours not_yours not_yours not_yours not_yours ok",
    ),
    (
        "split",
        "ok ok not_yours not_yours ok not_yours ok not_yours not_yours not_yours ok",
    ),
    (
        "take",
        "ok ok not_yours not_yours ok not_yours not_yours not_yours not_yours not_yours ok",
    ),
    (
        "hand_back",
        "ok ok not_yours not_yours person_only not_yours taken taken not_yours not_yours ok",
    ),
    (
        "assign",
        "ok ok not_yours not_yours ok not_yours not_yours not_yours not_yours not_yours ok",
    ),
    (
        "set_owner",
        "ok ok not_yours not_yours ok not_yours not_yours not_yours not_yours not_yours ok",
    ),
    ("comment", "ok ok ok ok ok ok ok ok ok ok ok"),
    (
        "edit_comment",
        "ok not_yours not_yours not_yours ok not_yours not_yours not_yours not_yours not_yours not_yours",
    ),
    (
        "withdraw_comment",
        "ok not_yours not_yours not_yours ok not_yours not_yours not_yours not_yours not_yours not_yours",
    ),
    (
        "pass",
        "ok ok not_yours not_yours person_only person_only person_only person_only not_yours not_yours ok",
    ),
    (
        "note",
        "not_yours not_yours not_yours not_yours ok not_yours ok ok not_yours not_yours not_yours",
    ),
    (
        "tag",
        "ok ok not_yours not_yours ok not_yours ok ok not_yours not_yours ok",
    ),
    (
        "untag",
        "ok ok not_yours not_yours ok not_yours ok ok not_yours not_yours ok",
    ),
    (
        "pause",
        "ok ok not_yours not_yours ok not_yours not_yours not_yours not_yours not_yours ok",
    ),
    (
        "resume",
        "ok ok not_yours not_yours ok not_yours not_yours not_yours not_yours not_yours ok",
    ),
    (
        "link",
        "ok ok not_yours not_yours ok not_yours ok ok not_yours not_yours ok",
    ),
    (
        "unlink",
        "ok ok not_yours not_yours ok not_yours ok ok not_yours not_yours ok",
    ),
    ("attach", "ok ok ok ok ok ok ok ok not_yours not_yours ok"),
    (
        "ask",
        "ok ok not_yours not_yours ok not_yours ok ok not_yours not_yours ok",
    ),
    (
        "answer",
        "ok ok ok ok ok ok not_yours not_yours not_yours not_yours ok",
    ),
    (
        "withdraw_ask",
        "ok ok not_yours not_yours ok not_yours not_yours not_yours not_yours not_yours ok",
    ),
    (
        "confirm_shown",
        "not_yours not_yours not_yours not_yours not_yours not_yours not_yours not_yours not_yours ok ok",
    ),
    (
        "check",
        "ok ok not_yours not_yours ok not_yours ok not_yours not_yours ok ok",
    ),
    (
        "waive",
        "ok ok not_yours not_yours person_only person_only person_only person_only not_yours not_yours ok",
    ),
    (
        "proof",
        "not_yours not_yours not_yours not_yours ok not_yours ok not_yours not_yours not_yours not_yours",
    ),
    (
        "consult",
        "not_yours not_yours not_yours not_yours not_yours not_yours ok not_yours not_yours not_yours not_yours",
    ),
    (
        "handover",
        "not_yours not_yours not_yours not_yours not_yours not_yours not_yours ok not_yours not_yours not_yours",
    ),
];

/// Returns each sort of caller that a row of [`TABLE`] answers: an engineer, an owner, a reporter, a guest, an engineer's laptop, a reporter's laptop, a build's turn, an investigation's turn, an extension, the platform, and a connector for another engineer.
fn callers() -> [Caller; 11] {
    let laptop = |actor, role| Caller::Laptop { actor, role };
    [
        engineer(),
        person(id(5), PersonRole::Owner),
        person(reporter(), PersonRole::Reporter),
        person(id(4), PersonRole::Guest),
        laptop(ada(), PersonRole::Engineer),
        laptop(reporter(), PersonRole::Reporter),
        turn(Kind::Build, Attempt::Live),
        turn(Kind::Investigate, Attempt::Live),
        Caller::Extension { actor: id(60) },
        Caller::Platform { actor: id(70) },
        Caller::Connector {
            connector: Connector::Linear,
            actor: grace(),
            role: PersonRole::Engineer,
        },
    ]
}

/// Returns the commands of a card's own facts, by their row's name.
fn card_command(name: &str) -> Option<Command> {
    let first = NonZeroU32::MIN;
    Some(match name {
        "create" => create_bug(),
        "edit" => Command::Edit(Edit {
            title: Some("The export drops its last line".to_owned()),
            body: None,
            r#type: None,
            priority: None,
        }),
        "move" => Command::Move(wire::board::Move {
            to: wire::board::Role::Dropped,
        }),
        "accept" => Command::Accept(Accept {
            brief_revision: first,
        }),
        "decline" => Command::Decline(Decline {
            brief_revision: first,
            reason: "The reporter withdrew it.".to_owned(),
        }),
        "close" => Command::Close(Close {
            how: Closing::Duplicate,
            words: None,
        }),
        "reopen" => Command::Reopen(Reopen {
            reason: "It came back.".to_owned(),
        }),
        "split" => Command::Split(Split {
            pieces: vec![Piece {
                card: id(101),
                title: "Read the export".to_owned(),
            }],
        }),
        "take" => Command::Take(Take {}),
        "hand_back" => Command::HandBack(HandBack {}),
        "assign" => Command::Assign(Assign { engineer: grace() }),
        "set_owner" => Command::SetOwner(SetOwner { owner: grace() }),
        _ => return None,
    })
}

/// Returns the commands of words on a card, by their row's name.
fn word_command(name: &str) -> Option<Command> {
    Some(match name {
        "comment" => Command::Comment(Comment {
            comment: id(34),
            body: "Seen it too.".to_owned(),
            to: None,
            private: None,
            reply_to: None,
        }),
        "edit_comment" => Command::EditComment(EditComment {
            comment: id(30),
            body: "Go ahead with it, today.".to_owned(),
        }),
        "withdraw_comment" => Command::WithdrawComment(WithdrawComment { comment: id(30) }),
        "pass" => Command::Pass(Pass::sample()),
        "note" => Command::Note(Note {
            text: "Ran the export on the sample file.".to_owned(),
        }),
        "ask" => ask(51),
        "answer" => Command::Answer(Answer {
            ask: id(50),
            option: Some("yes".parse().unwrap()),
            words: None,
        }),
        "withdraw_ask" => Command::WithdrawAsk(WithdrawAsk {
            ask: id(50),
            reason: "Answered in a comment.".to_owned(),
        }),
        "confirm_shown" => Command::ConfirmShown(ConfirmShown {
            ask: id(50),
            r#where: Via::Slack,
        }),
        "consult" => Command::Consult(Consult::sample()),
        "handover" => Command::Handover(Handover::sample()),
        _ => return None,
    })
}

/// Returns the commands that mark a card, by their row's name.
fn mark_command(name: &str) -> Option<Command> {
    let tag = |id: &str| id.parse().unwrap();
    Some(match name {
        "tag" => Command::Tag(Tag { tag: tag("later") }),
        "untag" => Command::Untag(Untag { tag: tag("triage") }),
        "pause" => Command::Pause(Pause { reason: None }),
        "resume" => Command::Resume(Resume { reason: None }),
        "link" => link(41),
        "unlink" => Command::Unlink(Unlink {
            link: id(40),
            reason: "Not a duplicate after all.".to_owned(),
        }),
        "attach" => Command::Attach(Attach { file: id(500) }),
        "check" => Command::Check(Check {
            check: "audit".parse().unwrap(),
            subject: Subject::Card,
            state: CheckState::Passed,
            detail: None,
            url: None,
        }),
        "waive" => Command::Waive(Waive {
            check: "lint".parse().unwrap(),
            subject: Subject::Card,
            reason: "It runs in the nightly job.".to_owned(),
        }),
        "proof" => Command::Proof(Proof::sample()),
        _ => return None,
    })
}

/// Returns the command of the row `name`.
pub(crate) fn command_for(name: &str) -> Command {
    card_command(name)
        .or_else(|| word_command(name))
        .or_else(|| mark_command(name))
        .unwrap()
}

/// Returns an ask of id `n` to everyone on the card, offering yes and no.
pub(crate) fn ask(n: u128) -> Command {
    ask_to(n, Addressee::Everyone)
}

/// Returns an ask of id `n` for `to`, offering yes and no.
fn ask_to(n: u128, to: Addressee) -> Command {
    let option = |key: &str, text: &str| AskOption {
        key: key.parse().unwrap(),
        text: text.to_owned(),
    };
    Command::Ask(Ask {
        ask: id(n),
        kind: AskKind::Question,
        to,
        private: None,
        question: "Does the export keep the header?".to_owned(),
        options: vec![option("yes", "Keep it"), option("no", "Drop it")],
        recommend: None,
        default: None,
        reversible: None,
        blocking: None,
        need: Need::ProductDecision,
    })
}

/// Returns a link of id `n` to card 400.
pub(crate) fn link(n: u128) -> Command {
    Command::Link(Link {
        link: id(n),
        kind: LinkKind::duplicate(),
        target: Target::Card(id(400)),
    })
}

/// Returns the bug in intake as the commands of the table find it: with ada's comment 30 and the reporter's 32, the plain tag `triage`, the link 40, ada's ask 50 to everyone, and `lint` pending as a build's turn set it.
pub(crate) fn marked() -> Card {
    let mut seq = 1;
    let said = |n, body: &str| {
        Command::Comment(Comment {
            comment: id(n),
            body: body.to_owned(),
            to: None,
            private: None,
            reply_to: None,
        })
    };
    let lint = Command::Check(Check {
        check: "lint".parse().unwrap(),
        subject: Subject::Card,
        state: CheckState::Pending,
        detail: None,
        url: None,
    });
    let build = turn(Kind::Build, Attempt::Live);
    let the_reporter = person(reporter(), PersonRole::Reporter);
    let steps = [
        (said(30, "Go ahead with it."), engineer()),
        (said(32, "Not needed any more."), the_reporter),
        (
            Command::Tag(Tag {
                tag: "triage".parse().unwrap(),
            }),
            engineer(),
        ),
        (link(40), engineer()),
        (ask(50), engineer()),
        (lint, build),
    ];
    let mut card = Some(bug().0);
    for (command, caller) in steps {
        card = apply(card, &command, &caller, now(), &mut seq).0;
    }
    card.unwrap()
}

/// Returns the card that the row `name` is sent to: none for a create, the marked bug closed by grace for a reopen, taken by her for a hand back, in working for a split, since a card that waits for a yes is not split, paused for a resume, with a held comment for a pass, with a build's consult for a hand-over, else the marked bug.
fn card_for(name: &str) -> Option<Card> {
    let card = marked();
    let stopped_by_grace = |card, stop| {
        let (stop, grace) = (
            card_command(stop).unwrap(),
            person(grace(), PersonRole::Engineer),
        );
        apply(Some(card), &stop, &grace, now(), &mut 20).0
    };
    match name {
        "create" => None,
        "reopen" => stopped_by_grace(card, "close"),
        "hand_back" => stopped_by_grace(card, "take"),
        "split" => Some(in_role(&card, wire::board::Role::Working)),
        "resume" => Some(paused(card)),
        "pass" => Some(holding(&card)),
        "handover" => Some(consulted(card, 70)),
        _ => Some(card),
    }
}

/// Returns the facts that the row `name` is decided with: the stored file for an attach, the tag `paused` for a pause, else the given facts.
pub(crate) fn given_for(name: &str) -> Given {
    match name {
        "attach" => Given {
            file: Some(a_file()),
            ..given()
        },
        "pause" => pausable(),
        _ => given(),
    }
}

/// Returns what `command` meets on `card` from each sort of caller of [`callers`], by the facts `given`, as a row of [`TABLE`] writes it.
fn met_by_each(card: Option<&Card>, command: &Command, given: &Given) -> String {
    let met = |caller| match decide(card, command, caller, given, now()) {
        Ok(_) => "ok".to_owned(),
        Err(refusal) => json!(refusal.code()).as_str().unwrap().to_owned(),
    };
    callers().each_ref().map(met).join(" ")
}

/// Each command is sent by the callers that its row of the command table names, and by no other.
///
/// Scenario: the bug in intake carries ada's comment and the reporter's, a plain tag, a link, ada's ask to everyone and a check that a build's turn set. Each sort of caller sends each of the 33 commands to it, to no card for a create, to the bug that grace closed for a reopen, to the bug that grace holds for a hand back, to the bug in working for a split, to the bug paused for a resume, to the bug on which an investigation's comment is held for a pass and to the bug on which a build's consult stands for a hand-over.
///
/// Expected behavior:
/// - each command meets, from each sort of caller, what its row of `TABLE` says: `ok` from the callers that its row of the page's command table names, and a refusal from every other;
/// - so ada's laptop is refused `person_only` when it reopens the bug that grace closed, and when it hands back the one that grace holds, since each asks whose the stop was.
#[test]
fn the_command_table_gives_each_command_to_its_callers() {
    assert_eq!(TABLE.len(), 33);
    for (name, expected) in TABLE {
        let command = command_for(name);
        let card = card_for(name);
        let given = given_for(name);

        let met = met_by_each(card.as_ref(), &command, &given);

        assert_eq!(met, *expected, "{name}");
    }
}

/// An ask for the reporters of the card's duplicates is answered by an engineer alone, as the `answer` row of the command table says; no one else counts as one whom it is for.
///
/// Scenario: an engineer puts ask 52 on the bug of [`marked`], for the reporters of its duplicates; each sort of caller answers it.
///
/// Expected behavior:
/// - an engineer, their laptop, an owner and a connector for an engineer answer it, since it is a question;
/// - the card's reporter, their laptop and a guest are refused `not_yours`, and each turn, an extension and the platform too.
#[test]
fn an_ask_for_the_reporters_of_duplicates_is_an_engineers_to_answer() {
    let put = ask_to(52, Addressee::DuplicateReporters);
    let mut seq = 30;
    let card = apply(Some(marked()), &put, &engineer(), now(), &mut seq)
        .0
        .unwrap();
    let answer = Command::Answer(Answer {
        ask: id(52),
        option: Some("yes".parse().unwrap()),
        words: None,
    });

    let met = met_by_each(Some(&card), &answer, &given());

    assert_eq!(
        met,
        "ok ok not_yours not_yours ok not_yours not_yours not_yours not_yours not_yours ok"
    );
}

/// An engineer's laptop withdraws an ask that another engineer put, as the `withdraw-ask` row of the command table says, while a reporter's laptop does not.
///
/// Scenario: ada put ask 50 on the bug of [`marked`]; grace's laptop withdraws it, and so does the reporter's laptop.
///
/// Expected behavior:
/// - grace's laptop writes `ask.withdrawn`;
/// - the reporter's laptop is refused `not_yours`.
#[test]
fn an_engineers_laptop_withdraws_another_engineers_ask() {
    let card = marked();
    let withdraw = word_command("withdraw_ask").unwrap();
    let graces = Caller::Laptop {
        actor: grace(),
        role: PersonRole::Engineer,
    };
    let reporters = Caller::Laptop {
        actor: reporter(),
        role: PersonRole::Reporter,
    };

    let withdrawn = decide(Some(&card), &withdraw, &graces, &given(), now());
    let refused = decide(Some(&card), &withdraw, &reporters, &given(), now());

    assert_eq!(
        withdrawn.unwrap()[0].event,
        Event::AskWithdrawn(AskWithdrawn {
            ask: id(50),
            reason: "Answered in a comment.".to_owned(),
        })
    );
    assert_eq!(refused.unwrap_err().code(), Code::NotYours);
}
