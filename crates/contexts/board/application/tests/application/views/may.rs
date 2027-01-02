// SPDX-License-Identifier: Apache-2.0
//! What a card's view tells its reader that they may do there: each permission as the check judges the command of theirs that asks it, each ask as it is judged when they answer it, and nothing of either in the program's log.

use std::num::NonZeroU32;

use board_infrastructure::PostgresStore;
use board_ports::suite::created_on;
use firstorder_board_application::{Addressed, Declared, Judging, Sender, Sent, commit};
use serde_json::{Value, json};
use tracing::Level;
use wire::access::{At, Caller, Role, Surface};
use wire::board::{
    ActorId, Addressee, Answer, AskAnswered, AskId, AskKind, AskPut, CardView, Check, Command,
    Comment, CommentAdded, Move, SIGNOFF, Tag,
};
use wire::log::Event;
use wire::{Code, Open, Refusal, Sample as _, board};

use crate::captured::Captured;
use crate::commit::code;
use crate::given::{
    self, Granted, ORGANISATION, caller, card, closing, judging, kept, key, person,
};

/// Who reported the card 1, as the suite creates it.
const REPORTER: ActorId = ActorId::numbered(3);

/// The engineer (of the card 1), as the suite creates it.
const ENGINEER: ActorId = ActorId::numbered(4);

/// Who owns the card 1, as the suite creates it.
const OWNER: ActorId = ActorId::numbered(5);

/// A reporter of the policy, who is nobody to the card.
const ANOTHER: ActorId = ActorId::numbered(0xe013);

/// The revision of the card that a command expects, which the card is never at: one that the check lets through is refused `stale`, and writes nothing.
const NEVER: Option<NonZeroU32> = NonZeroU32::new(99);

/// What the tests view the card 1 by, and send it commands by.
struct Door {
    /// The board's store.
    store: PostgresStore,
    /// Access's stand-in.
    access: Granted,
    /// The policy.
    judging: Judging,
}

impl Door {
    /// Returns a door on `store`, which holds the card 1 on `main` with `events` after its creation, under a policy that lists [`ANOTHER`], the card's engineer and its owner as reporters, and declares the tag `urgent`, which it lets nobody set by name.
    async fn on(store: PostgresStore, events: &[Event]) -> Self {
        created_on(&store, &given::board("main"), card(1), 1, events).await;
        let mut judging = judging(&["main"]);
        let reporters = [ANOTHER, ENGINEER, OWNER].map(|actor| (actor, Role::Reporter));
        judging.listed.extend(reporters);
        let urgent = Declared {
            hold: None,
            ..given::paused_tag().1
        };
        judging.tags = [("urgent".parse().unwrap(), urgent)].into();
        Self {
            store,
            access: Granted::default(),
            judging,
        }
    }

    /// Returns the card 1 as `reader` views it.
    async fn views(&self, reader: &Caller) -> Result<CardView, Box<Refusal>> {
        let by = (&self.access, &self.judging);
        given::viewed(&self.store, by, &card(1).to_string(), reader).await
    }

    /// Sends `command` to the card 1 under the key `text`, by `caller`, expecting the revision `expect` where it is given, and returns what it is refused, or nothing where it commits.
    async fn sends(
        &self,
        caller: &Caller,
        command: &Command,
        text: &str,
        expect: Option<NonZeroU32>,
    ) -> Option<Code> {
        let sender = Sender {
            organisation: &ORGANISATION.parse().unwrap(),
            caller,
        };
        let sent = Sent {
            card: &Addressed::Id(card(1)),
            command,
            key: &key(text),
            expect,
        };
        code(&commit(&self.store, &self.access, &self.judging, &sender, &sent).await)
    }
}

/// Returns `actor` on the page, with the role `role`.
const fn on_page(actor: ActorId, role: Role) -> Caller {
    Caller::Person {
        actor,
        role,
        surface: Surface::Page,
    }
}

/// Returns the laptop's session of `actor`, whose role is `role`.
const fn laptop(actor: ActorId, role: Role) -> Caller {
    Caller::Laptop { actor, role }
}

/// Returns each sort of reader of the tests, by its name and with the role that it is told, after giving in `access` what each holds by a grant.
fn readers(access: &Granted) -> [(&'static str, Caller, &'static str); 9] {
    let by_grant = |n, role: &str, at, name| {
        let actor = ActorId::numbered(n);
        access.give(actor, role, at);
        on_page(actor, name)
    };
    let main = || At::Board(given::board("main"));
    let admin = by_grant(0xe016, "admin", At::Organisation, Role::Owner);
    let maintainer = by_grant(0xe017, "maintainer", main(), Role::Engineer);
    let viewer = by_grant(0xe018, "viewer", main(), Role::Guest);
    let member = by_grant(0xe019, "member", At::Organisation, Role::Guest);
    [
        ("an admin", admin, "admin"),
        ("a maintainer of the board", maintainer, "maintainer"),
        ("an engineer", caller(), "engineer"),
        ("a reporter", on_page(ANOTHER, Role::Reporter), "reporter"),
        ("a viewer of the board", viewer, "viewer"),
        ("a member", member, "member"),
        (
            "the card's reporter, a guest",
            on_page(REPORTER, Role::Guest),
            "guest",
        ),
        (
            "an engineer's laptop",
            laptop(person(), Role::Engineer),
            "engineer",
        ),
        (
            "the card's engineer, a reporter",
            on_page(ENGINEER, Role::Reporter),
            "reporter",
        ),
    ]
}

/// The trial that the card 1 puts to everyone, in the tests of what is held.
const TRIAL: AskId = AskId::numbered(60);

/// Returns what the card 1 holds after its creation in the tests of what is held: the trial [`TRIAL`], and a private comment that is for none of its readers, by one who is none of them.
fn words() -> [Event; 2] {
    let comment = CommentAdded {
        to: Addressee::DuplicateReporters.into(),
        ..CommentAdded::samples().remove(0)
    };
    [
        put(60, AskKind::Trial.into(), Addressee::Everyone),
        Event::CommentAdded(comment),
    ]
}

/// Returns the line that puts to `to` the ask numbered `n`, of the sort `kind`.
fn put(n: u128, kind: Open<AskKind>, to: Addressee) -> Event {
    Event::AskPut(AskPut {
        ask: AskId::numbered(n),
        kind,
        to: to.into(),
        ..AskPut::samples().remove(0)
    })
}

/// Returns each permission that a command to a card asks, in the order of the published list, with a command that asks it of a person who reported or owns the card 1; of anybody else the last one, a move that drops it, asks another.
fn commands() -> [(&'static str, Command); 25] {
    let sample = |name: &str| {
        let mut samples = Command::samples().into_iter();
        samples
            .find(|command| json!(command)["command"] == name)
            .unwrap()
    };
    let guarded = Command::Tag(Tag {
        tag: "urgent".parse().unwrap(),
    });
    let verdict = Command::Answer(Answer {
        ask: TRIAL,
        option: None,
        words: Some("It does.".to_owned()),
    });
    let signoff = Command::Check(Check {
        check: SIGNOFF.parse().unwrap(),
        ..Check::samples().remove(0)
    });
    let dropped = Command::Move(Move {
        to: board::Role::Dropped,
    });
    [
        ("card.comment", sample("comment")),
        ("card.edit", sample("edit")),
        ("card.move", sample("move")),
        ("card.take", sample("take")),
        ("card.assign", sample("assign")),
        ("card.tag", sample("tag")),
        ("card.close", sample("close")),
        ("card.reopen", sample("reopen")),
        ("card.answer", sample("answer")),
        ("card.split", sample("split")),
        ("card.note", sample("note")),
        ("card.link", sample("link")),
        ("card.attach", sample("attach")),
        ("card.ask", sample("ask")),
        ("card.check", sample("check")),
        ("card.proof", sample("proof")),
        ("card.accept", sample("accept")),
        ("card.decline", sample("decline")),
        ("card.waive", sample("waive")),
        ("card.pause", sample("pause")),
        ("card.tag_guarded", guarded),
        ("card.verdict", verdict),
        ("card.pass", sample("pass")),
        ("card.signoff", signoff),
        ("card.withdraw", dropped),
    ]
}

/// Begins to keep the log lines of this thread from `info` up, each one JSON object with its fields at the top.
fn listening() -> Captured {
    Captured::by(|kept| {
        tracing_subscriber::fmt()
            .json()
            .flatten_event(true)
            .with_max_level(Level::INFO)
            .with_writer(kept)
            .finish()
    })
}

/// Returns the permission that each refusal of the check names in `logged`, in order.
fn refusals(logged: &Captured) -> Vec<String> {
    logged
        .lines()
        .iter()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|line| line["event"] == "access.decision")
        .map(|line| line["permission"].as_str().unwrap().to_owned())
        .collect()
}

/// Returns the names of the readers of [`readers`] who are told that there is no card 1 by `door`, once each other is held to what they are told: their role; and, as what they hold, `card.read`, each permission whose command of [`commands`] the check lets through, which the card's revision alone then refuses, and `private.read` where they are shown the private comment; while the check refuses each other command, with one line in the log that names its permission, in turn.
async fn held_to_their_commands(door: &Door) -> Vec<&'static str> {
    let mut hidden = Vec::new();
    for (at, (name, reader, role)) in readers(&door.access).into_iter().enumerate() {
        let view = match door.views(&reader).await {
            Ok(view) => view,
            Err(refusal) => {
                assert_eq!(refusal.code(), Code::NoCard, "{name}");
                hidden.push(name);
                continue;
            }
        };
        // Nobody else who reads the card here reported it or owns it.
        let asked = |permission: &str| permission != "card.withdraw" || *reader.actor() == REPORTER;
        let logged = listening();
        let (mut passed, mut refused) = (vec!["card.read"], Vec::new());
        for (permission, command) in commands() {
            if !asked(permission) {
                continue;
            }
            let key = format!("{at}-{permission}");
            match door.sends(&reader, &command, &key, NEVER).await {
                Some(Code::Stale) => passed.push(permission),
                Some(Code::NotPermitted | Code::PersonOnly) => refused.push(permission),
                other => panic!("{name}, by `{permission}`: {other:?}"),
            }
        }
        if view.comments[0].body.is_some() {
            passed.push("private.read");
        }
        let told = json!(view.may);
        let held: Vec<&str> = told["holds"]
            .as_array()
            .unwrap()
            .iter()
            .map(|permission| permission.as_str().unwrap())
            .filter(|permission| asked(permission))
            .collect();
        assert_eq!(held, passed, "{name}");
        assert_eq!(refusals(&logged), refused, "{name}");
        assert_eq!(told["role"], role, "{name}");
    }
    hidden
}

/// What a card's view says that its reader holds is what the check lets them send, on a board that everyone of the organisation reads.
///
/// Scenario: a guest reported the card 1, on an open board, whose engineer the policy lists as a reporter; it holds a trial put to everyone, and a private comment that is for none of its readers. Nine readers view it: an admin, a maintainer and a viewer of the board and a member by a grant; an engineer, their laptop and a reporter by the policy; and the guest and the card's engineer. Then each sends a command for each permission that a command to a card asks, all expecting a revision that the card is never at.
///
/// Expected behavior:
/// - each of the nine reads the card, and is told their role;
/// - each is told `card.read`, each permission whose command the check lets through, and `private.read` where they are shown the private comment, in the published order, and no other;
/// - the check refuses each other command, and its line in the log names the permission that the view left out: `card.accept`, for one, for the laptop, and `card.signoff` for every engineer but the card's.
#[tokio::test]
async fn what_a_reader_is_told_they_hold_is_what_the_check_lets_them_send() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &words()).await;

    let hidden = held_to_their_commands(&door).await;
    empty.remove().await.unwrap();

    assert_eq!(hidden, [""; 0]);
}

/// What a card's view says that its reader holds is what the check lets them send, on a board that the policy closes.
///
/// Scenario: the card and the readers of the test on an open board, once the policy closes the card's board.
///
/// Expected behavior:
/// - the member, and the guest who reported the card, are told that there is no such card;
/// - each of the seven others is told what the check lets them send, as on an open board.
#[tokio::test]
async fn what_a_reader_is_told_they_hold_on_a_closed_board_is_what_the_check_lets_them_send() {
    let empty = kept(&["main"]).await;
    let mut door = Door::on(empty.store(), &words()).await;
    door.judging = closing(door.judging, "main");

    let hidden = held_to_their_commands(&door).await;
    empty.remove().await.unwrap();

    assert_eq!(hidden, ["a member", "the card's reporter, a guest"]);
}

/// A card's view tells a person what the check gives them, though the board's own table gives two of it to agents alone: a note and a proof, which no person writes.
///
/// Scenario: an engineer views the card 1, and sends it a note and a proof, and then their laptop does.
///
/// Expected behavior:
/// - the engineer is told `card.note` and `card.proof`, and is refused both commands `not_yours`, with no refusal of the check in the log;
/// - the laptop's two commit.
#[tokio::test]
async fn a_person_is_told_that_they_hold_what_the_boards_own_table_gives_an_agent_alone() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &[]).await;
    let theirs = ["card.note", "card.proof"];
    let commands = commands();
    let sent = commands
        .iter()
        .filter(|(permission, _)| theirs.contains(permission));

    let told = json!(door.views(&caller()).await.unwrap().may);
    let logged = listening();
    let mut met = Vec::new();
    for (permission, command) in sent {
        let by_hand = door.sends(&caller(), command, permission, None).await;
        let agent = laptop(person(), Role::Engineer);
        let by_agent = door
            .sends(&agent, command, &format!("agent-{permission}"), None)
            .await;
        met.push((*permission, by_hand, by_agent));
    }
    let refused = refusals(&logged);
    empty.remove().await.unwrap();

    let holds = told["holds"].as_array().unwrap();
    assert!(
        theirs
            .iter()
            .all(|permission| holds.contains(&json!(permission))),
        "{told}"
    );
    assert_eq!(
        met,
        theirs.map(|permission| (permission, Some(Code::NotYours), None))
    );
    assert_eq!(refused, [""; 0]);
}

/// A card's view tells its reader each open ask that they may answer, which both the board's own rule and the check let them, and no other.
///
/// Scenario: the card 1, which a guest reported, holds ten asks: a question to everyone (1), to its reporter (2) and to its engineer (3); an acceptance put to its reporter (4); a sign-off put to its engineer (5) and to everyone (6); a trial put to everyone (7); held words for its engineer (8); an ask of a sort that the program does not know, to everyone (9); and a question to everyone that is answered (10). Eight readers view it, and then each answers every ask with neither an option nor words, which an answer that is let through is refused for.
///
/// Expected behavior:
/// - each reader is told the asks whose answer is refused `empty_words`, and no other;
/// - an admin is told each but the last three; an engineer, each of those but the sign-off that is put to the card's engineer, and their laptop the questions alone;
/// - the card's reporter is told their own questions and the sign-off put to everyone; its owner that one, the question to everyone and the trial; its engineer that one, their own sign-off and their own questions; a viewer the question and the sign-off put to everyone; and the reporter's laptop the reporter's questions.
#[tokio::test]
async fn a_reader_is_told_each_ask_that_they_may_answer_and_no_other() {
    let empty = kept(&["main"]).await;
    let question = || AskKind::Question.into();
    let settled = AskAnswered {
        ask: AskId::numbered(10),
        ..AskAnswered::samples().remove(2)
    };
    let asks = [
        put(1, question(), Addressee::Everyone),
        put(2, question(), Addressee::Reporter),
        put(3, question(), Addressee::Engineer),
        put(4, AskKind::Acceptance.into(), Addressee::Reporter),
        put(5, AskKind::Signoff.into(), Addressee::Engineer),
        put(6, AskKind::Signoff.into(), Addressee::Everyone),
        put(7, AskKind::Trial.into(), Addressee::Everyone),
        put(8, AskKind::Held.into(), Addressee::Engineer),
        put(9, Open::Unknown(json!("rehearsal")), Addressee::Everyone),
        put(10, question(), Addressee::Everyone),
        Event::AskAnswered(settled),
    ];
    let door = Door::on(empty.store(), &asks).await;
    let [(_, admin, _), _, _, _, (_, viewer, _), ..] = readers(&door.access);
    let expected: [(&str, Caller, &[u128]); 8] = [
        ("an admin", admin, &[1, 2, 3, 4, 5, 6, 7]),
        ("an engineer", caller(), &[1, 2, 3, 4, 6, 7]),
        (
            "an engineer's laptop",
            laptop(person(), Role::Engineer),
            &[1, 2, 3],
        ),
        ("the reporter", on_page(REPORTER, Role::Guest), &[1, 2, 6]),
        ("the owner", on_page(OWNER, Role::Reporter), &[1, 6, 7]),
        (
            "the card's engineer",
            on_page(ENGINEER, Role::Reporter),
            &[1, 3, 5, 6],
        ),
        ("a viewer", viewer, &[1, 6]),
        (
            "the reporter's laptop",
            laptop(REPORTER, Role::Guest),
            &[1, 2],
        ),
    ];

    for (at, (name, reader, answers)) in expected.into_iter().enumerate() {
        let answers: Vec<AskId> = answers.iter().map(|n| AskId::numbered(*n)).collect();
        let told = door.views(&reader).await.unwrap().may.unwrap().answers;
        let mut let_through = Vec::new();
        for ask in (1..=10).map(AskId::numbered) {
            let empty_answer = Command::Answer(Answer {
                ask,
                option: None,
                words: None,
            });
            let met = door
                .sends(&reader, &empty_answer, &format!("{at}-{ask}"), None)
                .await;
            let_through.extend((met == Some(Code::EmptyWords)).then_some(ask));
        }
        assert_eq!(told, answers, "{name}");
        assert_eq!(let_through, answers, "{name}");
    }
    empty.remove().await.unwrap();
}

/// A reader is told what they may do, and what they may not is no refusal: the program's log holds no line of it, and the store is asked for their grants once for all of it. Whether they are shown the words that a card holds back is asked apart, of the check, and its refusal is logged, as it is wherever such words are read.
///
/// Scenario: a viewer of the board, who may only read there, views the card 1, which holds a trial and no private words; an engineer writes a private comment on it for the card's engineer; the viewer views it again, and then sends it an edit.
///
/// Expected behavior:
/// - each view tells the viewer that they hold `card.read` and nothing else;
/// - the first leaves no refusal of the check in the log, and reads the viewer's grants twice: to open the card, and for what they may do;
/// - the second is without the comment's words, leaves one refusal, of `private.read`, and reads the grants three times;
/// - the edit leaves one more, of `card.edit`.
#[tokio::test]
async fn what_a_reader_may_not_do_is_told_with_no_line_in_the_log() {
    let empty = kept(&["main"]).await;
    let [trial, _] = words();
    let door = Door::on(empty.store(), &[trial]).await;
    let [_, _, _, _, (_, viewer, _), ..] = readers(&door.access);
    let [_, (_, edit), ..] = commands();
    let private = Command::Comment(Comment {
        to: Some(Addressee::Engineer),
        private: Some(true),
        reply_to: None,
        ..Comment::samples().remove(0)
    });

    let logged = listening();
    let open = door.views(&viewer).await.unwrap();
    let by_open = (refusals(&logged), door.access.asked());
    let wrote = door.sends(&caller(), &private, "private", None).await;
    let before = door.access.asked();
    let held_back = door.views(&viewer).await.unwrap();
    let by_held_back = (refusals(&logged), door.access.asked() - before);
    let edited = door.sends(&viewer, &edit, "edit", None).await;
    let after = refusals(&logged);
    empty.remove().await.unwrap();

    let told = [&open, &held_back].map(|view| json!(view.may)["holds"].clone());
    assert_eq!(told, [json!(["card.read"]), json!(["card.read"])]);
    assert_eq!(by_open, (Vec::new(), 2));
    assert_eq!(wrote, None);
    assert_eq!(held_back.comments[0].body, None);
    assert_eq!(by_held_back, (vec!["private.read".to_owned()], 3));
    assert_eq!(edited, Some(Code::NotPermitted));
    assert_eq!(after, ["private.read", "card.edit"]);
}
