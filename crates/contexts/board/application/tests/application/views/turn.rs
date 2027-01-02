// SPDX-License-Identifier: Apache-2.0
//! What a turn is told of its own card, a build's and an investigation's alike: its open words, with whoever the card names; its private words where they are for everyone, and of those for somebody else that they are there; and the number of the last line that it was read by.

use std::num::NonZeroU32;
use std::sync::Mutex;

use board_ports::Line;
use board_ports::suite::created_on;
use firstorder_board_application::{
    Engineer, Judging, Presence, Store, begin, finish, lock, turn_card,
};
use serde_json::{Value, json};
use wire::Sample;
use wire::access::{Caller, Kind, Role, Surface, Turn};
use wire::board::{
    ActorId, Addressee, Answer, Ask, AskAnswered, AskId, AskPut, AskWithdrawn, Assign, CardView,
    CheckSet, Close, Closing, Command, Comment, CommentAdded, ConsultAsked, NoteAdded, OnCard,
    Part, Pause, Take, TurnCard, Via, WithdrawAsk,
};
use wire::log::Event;

use crate::given::{
    self, Granted, ORGANISATION, board, card, comment_id, commit, first_owner, judging, kept,
    person, untaken,
};
use crate::twisted::{Twist, Twisted};

/// A guest, who creates the card 1 of each test but the last, and so is its reporter.
const GUEST: ActorId = ActorId::numbered(0xe002);

/// Who writes on the card, an engineer whom the policy no longer lists as the turn reads it.
const WRITER: ActorId = ActorId::numbered(0xe003);

/// The engineer to whom the card is assigned.
const ENGINEER: ActorId = ActorId::numbered(0xe004);

/// An engineer who pauses the card, and is nobody to it else.
const PAUSER: ActorId = ActorId::numbered(0xe005);

/// An engineer who pauses it as well, and is nobody to it else.
const SECOND_PAUSER: ActorId = ActorId::numbered(0xe006);

/// Who asks something on the card, and is nobody to it else.
const ASKER: ActorId = ActorId::numbered(0xe007);

/// Who sets a check of the card, and is nobody to it else.
const SETTER: ActorId = ActorId::numbered(0xe008);

/// Who asks a consult on the card, and is nobody to it else.
const CONSULTER: ActorId = ActorId::numbered(0xe009);

/// An engineer who closes it, and is nobody to it else.
const CLOSER: ActorId = ActorId::numbered(0xe00a);

/// Returns `actor` on the page, with the role `role`.
const fn on_page(actor: ActorId, role: Role) -> Caller {
    Caller::Person {
        actor,
        role,
        surface: Surface::Page,
    }
}

/// Has the guest create the card 1, an engineer assign it to [`ENGINEER`], [`WRITER`] send it each of `words`, and the engineer take it.
async fn written(store: &impl Store, words: Vec<Command>) {
    let mut judging = judging(&["main"]);
    judging.listed.insert(WRITER, Role::Engineer);
    judging.engineers = vec![Engineer {
        actor: ENGINEER,
        presence: Presence::Present,
    }];
    let assign = Command::Assign(Assign { engineer: ENGINEER });
    let mut commands = vec![
        (on_page(GUEST, Role::Guest), untaken(1)),
        (given::caller(), assign),
    ];
    let writer = on_page(WRITER, Role::Engineer);
    commands.extend(words.into_iter().map(|word| (writer.clone(), word)));
    commands.push((given::caller(), Command::Take(Take {})));
    for (at, (caller, command)) in commands.iter().enumerate() {
        let key = given::key(&format!("written-{at}"));
        commit(store, &judging, card(1), command, caller, &key, None)
            .await
            .unwrap();
    }
}

/// Returns the policy as the turn reads its card, which names each person but [`WRITER`].
fn reading() -> Judging {
    let mut judging = judging(&["main"]);
    judging.names = [
        (first_owner(), "Olga"),
        (person(), "Pau"),
        (GUEST, "Rita"),
        (ENGINEER, "Enzo"),
        (PAUSER, "Pia"),
        (SECOND_PAUSER, "Piet"),
        (CLOSER, "Cleo"),
    ]
    .map(|(actor, name)| (actor, name.to_owned()))
    .into();
    judging
}

/// Returns what a live turn of the kind `kind` is told of the card 1 under [`reading`].
async fn told(store: &impl Store, kind: Kind) -> TurnCard {
    let turn = Turn {
        actor: ActorId::numbered(0xd001),
        kind,
        card: card(1),
        number: wire::flow::TurnNumber::FIRST,
        live: true,
    };
    let organisation = ORGANISATION.parse().unwrap();
    turn_card(store, &Granted::default(), &reading(), &organisation, turn)
        .await
        .unwrap()
}

/// A turn is told of its card all that an engineer is, where no word on it is private, and whoever the card names, once each, with their name and each of their parts; and it is told them once, beside its card, where a person is told them within it.
///
/// Scenario: a guest creates the card 1, whose owner is the first owner; it is assigned to an engineer; a writer comments on it for everyone, asks its engineer something and withdraws that ask; another engineer takes it; two more pause it, one after the other; one more closes it; and of three others one asks something, one sets a check and one asks a consult. Then, under a policy that no longer names the writer, a build reads it, an investigation, and that other engineer, as a person does.
///
/// Expected behavior:
/// - each turn is told the card as the engineer views it, whole, but for its people, whom the turn's card does not hold, and for what the engineer may do on it;
/// - the people beside the turn's card are those within the engineer's view;
/// - the people are the owner, the holder, the guest as its reporter and its creator, the writer, its engineer, the two who paused it, who asked, who set the check and who asked the consult, and the one who closed it, in the order of their ids: each with their name, but the writer and the three who asked or set something, who have none; and the writer and the last six with no part.
#[tokio::test]
async fn a_turn_is_told_its_card_whole_and_whoever_it_names_by_name_and_part() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let ask = AskId::numbered(1);
    let put = Ask {
        ask,
        to: Addressee::Engineer,
        private: None,
        ..Ask::samples().remove(0)
    };
    let reason = "The schema says so.".to_owned();
    let words = vec![
        given::comment(1, "Merge this."),
        Command::Ask(put),
        Command::WithdrawAsk(WithdrawAsk { ask, reason }),
    ];
    written(&store, words).await;
    let mut pausing = judging(&["main"]);
    pausing.tags = [given::paused_tag()].into();
    let pause = Command::Pause(Pause { reason: None });
    let close = Command::Close(Close {
        how: Closing::Answer,
        words: None,
    });
    for (actor, key, command) in [
        (PAUSER, "pause", &pause),
        (SECOND_PAUSER, "pause-as-well", &pause),
        (CLOSER, "close", &close),
    ] {
        pausing.listed.insert(actor, Role::Engineer);
        let (engineer, key) = (on_page(actor, Role::Engineer), given::key(key));
        commit(&store, &pausing, card(1), command, &engineer, &key, None)
            .await
            .unwrap();
    }
    let asked = Event::AskPut(AskPut::samples().remove(0));
    let set = Event::CheckSet(CheckSet::samples().remove(0));
    let consulted = Event::ConsultAsked(ConsultAsked::samples().remove(0));
    let others = [(ASKER, asked), (SETTER, set), (CONSULTER, consulted)];
    append(&store, others).await;

    let turns = [
        told(&store, Kind::Build).await,
        told(&store, Kind::Investigate).await,
    ];
    let (access, reading) = (Granted::default(), reading());
    let named = card(1).to_string();
    let viewed = given::viewed(&store, (&access, &reading), &named, &given::caller()).await;
    empty.remove().await.unwrap();

    let viewed = viewed.unwrap();
    let on_card = |actor, name: Option<&str>, parts: &[Part]| OnCard {
        actor,
        name: name.map(str::to_owned),
        parts: parts.iter().map(|part| (*part).into()).collect(),
    };
    let people = [
        on_card(first_owner(), Some("Olga"), &[Part::Owner]),
        on_card(person(), Some("Pau"), &[Part::Holder]),
        on_card(GUEST, Some("Rita"), &[Part::Reporter, Part::Creator]),
        on_card(WRITER, None, &[]),
        on_card(ENGINEER, Some("Enzo"), &[Part::Engineer]),
        on_card(PAUSER, Some("Pia"), &[]),
        on_card(SECOND_PAUSER, Some("Piet"), &[]),
        on_card(ASKER, None, &[]),
        on_card(SETTER, None, &[]),
        on_card(CONSULTER, None, &[]),
        on_card(CLOSER, Some("Cleo"), &[]),
    ];
    assert_eq!(viewed.people, people);
    let alone = CardView {
        may: None,
        people: Vec::new(),
        ..viewed
    };
    for told in turns {
        assert_eq!(told.card, alone);
        assert_eq!(told.people, people);
    }
}

/// Each private text of a test here, which ends in a tag character, which hides.
const SECRET: &str = "Swordfish.\u{e0041}";

/// Returns the comment `n` and the asks `2n - 1` and `2n`, each private and for `to`: the first ask is answered, in words, and the second withdrawn. Each text is [`SECRET`].
fn private_to(n: u8, to: Addressee) -> Vec<Command> {
    let secret = || SECRET.to_owned();
    let asks = [2 * n - 1, 2 * n].map(|ask| AskId::numbered(ask.into()));
    let put = asks.map(|ask| {
        Command::Ask(Ask {
            ask,
            to,
            private: Some(true),
            question: secret(),
            ..Ask::samples().remove(0)
        })
    });
    let comment = Command::Comment(Comment {
        comment: comment_id(n),
        body: secret(),
        to: Some(to),
        private: Some(true),
        reply_to: None,
    });
    let answer = Command::Answer(Answer {
        ask: asks[0],
        option: None,
        words: Some(secret()),
    });
    let withdraw = Command::WithdrawAsk(WithdrawAsk {
        ask: asks[1],
        reason: secret(),
    });
    let mut words = vec![comment];
    words.extend(put);
    words.extend([answer, withdraw]);
    words
}

/// Writes on the card 1, as [`WRITER`] from a page, the comment 4 and the asks 7 and 8, each private and for everyone, as a program before this one kept them, which no command writes now: the first ask is answered, in words, and the second withdrawn. Each text is [`SECRET`].
async fn private_for_everyone(store: &impl Store) {
    let secret = || SECRET.to_owned();
    let put = |ask| {
        Event::AskPut(AskPut {
            ask,
            to: Addressee::Everyone.into(),
            private: true,
            question: secret(),
            ..AskPut::samples().remove(0)
        })
    };
    let [answered, withdrawn] = [7, 8].map(AskId::numbered);
    let comment = CommentAdded {
        comment: comment_id(4),
        reply_to: None,
        to: Addressee::Everyone.into(),
        private: true,
        held_for: None,
        passes: None,
        body: secret(),
    };
    let answer = AskAnswered {
        ask: answered,
        option: None,
        words: Some(secret()),
    };
    let withdrawal = AskWithdrawn {
        ask: withdrawn,
        reason: secret(),
    };
    let events = [
        Event::CommentAdded(comment),
        put(answered),
        put(withdrawn),
        Event::AskAnswered(answer),
        Event::AskWithdrawn(withdrawal),
    ];
    append(store, events.map(|event| (WRITER, event))).await;
}

/// Writes on the card 1, from a page, the line of each of `events`, by whom it stands with.
async fn append<const N: usize>(store: &impl Store, events: [(ActorId, Event); N]) {
    let policy = judging(&["main"]).policy;
    let lines = events.map(|(actor, event)| Line {
        card: Some(card(1)),
        event,
        actor,
        via: Via::Page,
        policy,
        cause: None,
    });
    let unit = begin(store).await.unwrap();
    let (unit, _) = lock(store, unit, card(1)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let (unit, _) = store.append(unit, &lines).await.unwrap();
    finish(store, unit).await.unwrap();
}

/// Private words that are for somebody else are told to no turn: it is told that they are there, as any reader is whom they are not for, and not even that they hide something. Private words that are for everyone, which a program before this one kept, are told to it, as they are to every reader.
///
/// Scenario: an engineer writes on the card 1, privately for its reporter, for its engineer and for the reporters of its duplicates in turn, a comment, an ask that they answer in words and an ask that they withdraw for a reason, each text of which ends in a tag character; the card holds lines of the same words from them for everyone; then a build and an investigation each read it.
///
/// Expected behavior:
/// - each is told of each comment and of each ask for the first three the fields that this test writes out, beside their times, and no other;
/// - of the comment and of the two asks for everyone, each is told the five texts as they were written, and that each hides something;
/// - nothing else that either is told holds a word of what was written, or says that it hides something;
/// - the writer is named among the people, with no name and no part.
#[tokio::test]
async fn private_words_for_somebody_else_are_told_to_no_turn_and_those_for_everyone_are() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let parts = [
        ("reporter", Addressee::Reporter),
        ("engineer", Addressee::Engineer),
        ("duplicate_reporters", Addressee::DuplicateReporters),
    ];
    let words = (1..)
        .zip(parts)
        .flat_map(|(n, (_, to))| private_to(n, to))
        .collect();
    written(&store, words).await;
    private_for_everyone(&store).await;

    let turns = [
        told(&store, Kind::Build).await,
        told(&store, Kind::Investigate).await,
    ];
    empty.remove().await.unwrap();

    let comments: Vec<Value> = (1..)
        .zip(parts)
        .map(|(n, (to, _))| {
            json!({"comment": comment_id(n), "author": WRITER, "via": "page", "to": to, "private": true, "revision": 1, "standing": "stands"})
        })
        .collect();
    let asks: Vec<Value> = parts
        .iter()
        .flat_map(|(to, _)| [(to, "answered"), (to, "withdrawn")])
        .zip(1..)
        .map(|((to, settled), n)| {
            json!({"ask": AskId::numbered(n), "to": to, "private": true, "asker": WRITER, "settled": settled, "settled_by": WRITER})
        })
        .collect();
    for told in turns {
        let told = serde_json::to_value(told).unwrap();
        let mut said = timeless(&told["card"]["comments"], "at");
        let mut asked = timeless(&told["card"]["asks"], "settled_at");
        let (comment, open) = (said.split_off(comments.len()), asked.split_off(asks.len()));
        assert_eq!((said, asked), (comments.clone(), asks.clone()));
        let texts = [
            &comment[0]["body"],
            &open[0]["put"]["question"],
            &open[0]["words"],
            &open[1]["put"]["question"],
            &open[1]["reason"],
        ];
        assert_eq!(texts, [&json!(SECRET); 5]);
        let marks = [
            &comment[0]["body_hides"],
            &open[0]["put_hides"],
            &open[0]["settled_hides"],
            &open[1]["put_hides"],
            &open[1]["settled_hides"],
        ];
        assert_eq!(marks, [&json!(true); 5]);
        let whole = told.to_string();
        let held = ["Swordfish", "hides"].map(|word| whole.matches(word).count());
        assert_eq!(held, [texts.len(), marks.len()], "{whole}");
        assert_eq!(told["people"][3], json!({"actor": WRITER, "parts": []}));
    }
}

/// Returns each of the list `said` without its field `at`, which each has.
fn timeless(said: &Value, at: &str) -> Vec<Value> {
    let said = said.as_array().unwrap();
    said.iter()
        .map(|one| {
            let mut one = one.clone();
            assert!(one.as_object_mut().unwrap().remove(at).is_some(), "{one}");
            one
        })
        .collect()
}

/// The number of a card's last line is that of the last line that the card was read by, however long the card, and whatever is written beside it and after it.
///
/// Scenario: the card 1 holds 600 lines, and the card 2, whose lines come after them, 3; a unit writes a 601st line on the card 1, and holds before it finishes. A turn reads the card 1 through a store that lets that unit finish once the card was read; and then once more.
///
/// Expected behavior:
/// - the first answer tells the card at its revision 600, through the line 600;
/// - the second tells it at 601, through the line 604, which is the log's last.
#[tokio::test]
async fn the_last_line_is_the_one_that_the_card_was_read_by() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let note = |n: u16| {
        Event::NoteAdded(NoteAdded {
            text: format!("The step {n}"),
            private: false,
        })
    };
    let on = board("main");
    let steps: Vec<Event> = (0..599).map(note).collect();
    created_on(&store, &on, card(1), 1, &steps).await;
    created_on(&store, &on, card(2), 2, &steps[..2]).await;
    let unit = store.begin().await.unwrap();
    let (unit, _) = store.lock(unit, card(1)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let late = Line {
        card: Some(card(1)),
        event: note(600),
        actor: WRITER,
        via: Via::Page,
        policy: judging(&["main"]).policy,
        cause: None,
    };
    let (holding, _) = store.append(unit, &[late]).await.unwrap();
    let raced = Twisted::new(
        empty.store(),
        Twist::FinishedAfterTheRead(Mutex::new(Some(holding))),
    );

    let first = told(&raced, Kind::Build).await;
    let second = told(&store, Kind::Build).await;
    empty.remove().await.unwrap();

    let read = |told: &TurnCard| (told.card.revision, i64::from(told.through));
    assert_eq!(read(&first), (NonZeroU32::new(600).unwrap(), 600));
    assert_eq!(read(&second), (NonZeroU32::new(601).unwrap(), 604));
}
