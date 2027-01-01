// SPDX-License-Identifier: Apache-2.0
//! The guards that more than one command is held to: a turn acts on its own card alone, while its attempt runs and the program holds the card; and an agent on a laptop lets a card go on only where its own person alone stopped it, by a pause, a take or a close.

use firstorder_board_domain::{Attempt, Card, decide, evolve};
use serde_json::{Value, json};
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{
    ActorId, Close, Closing, Command, Comment, Create, HandBack, Holder, Move, Piece, Reopen,
    Resume, Role, Split, TagAdded, Take, Via, Why,
};
use wire::log::{Entry, Event};
use wire::{Code, Open};

use crate::fixtures::{
    a_bug, ada, apply, bug, code_of, engineer, entry, given, grace, id, in_role, now, person,
    platform_decided, turn,
};

/// A turn acts on its own card alone, and on it is refused `not_live` once its attempt has ended, then `taken` while a person holds the card.
///
/// Scenario: a build's turn whose card is 100 sends a move into working and a comment, from a live attempt and from an ended one, to card 101, which a person holds; then the same to its own card 100 while a person holds it.
///
/// Expected behavior:
/// - on card 101, each command is refused `not_yours`, whether the attempt runs or has ended;
/// - on its own card, each command of the ended attempt is refused `not_live`, and each of the live one `taken`.
#[test]
fn a_turn_acts_on_its_own_card_alone_and_in_law_1s_order() {
    let held = |card: Card| Card {
        holder: Open::Known(Holder::Person { actor: ada() }),
        ..in_role(&card, Role::WaitingToStart)
    };
    let own = held(bug().0);
    let other = held(Card {
        id: id(101),
        ..bug().0
    });
    let commands = [
        Command::Move(Move {
            to: Role::Working,
            cites: None,
        }),
        Command::Comment(Comment {
            comment: id(30),
            body: "Picked it up.".to_owned(),
            to: None,
            private: None,
            reply_to: None,
        }),
    ];
    let cases = [
        (&other, Attempt::Live, Code::NotYours),
        (&other, Attempt::Ended, Code::NotYours),
        (&own, Attempt::Ended, Code::NotLive),
        (&own, Attempt::Live, Code::Taken),
    ];

    for (card, attempt, expected) in cases {
        for command in &commands {
            let caller = turn(Kind::Build, attempt);

            let refused = decide(Some(card), command, &caller, &given(), now());

            assert_eq!(
                refused.unwrap_err().code(),
                expected,
                "{:?}, {attempt:?}: {command:?}",
                card.id
            );
        }
    }
}

/// A command to a card that the log does not hold is refused `no_card` before a turn's guards, and a turn's create, which makes a card, is held to its live attempt alone.
///
/// Scenario: a build's turn, live and then ended, comments on card 101, which the log does not hold; an investigation's turn, live and then ended, creates card 102, which is not its own.
///
/// Expected behavior:
/// - both comments are refused `no_card`;
/// - the live turn's create writes `card.created` of card 102, and the ended turn's is refused `not_live`.
#[test]
fn a_command_to_no_card_and_a_turns_create_meet_their_own_guards() {
    let comment = Command::Comment(Comment {
        comment: id(30),
        body: "Picked it up.".to_owned(),
        to: None,
        private: None,
        reply_to: None,
    });
    let create = Command::Create(Create {
        id: id(102),
        title: "The import drops the first line".to_owned(),
        ..a_bug()
    });
    let met = |command: &Command, kind, attempt| {
        decide(None, command, &turn(kind, attempt), &given(), now())
    };

    let live_comment = met(&comment, Kind::Build, Attempt::Live);
    let ended_comment = met(&comment, Kind::Build, Attempt::Ended);
    let created = met(&create, Kind::Investigate, Attempt::Live);
    let late = met(&create, Kind::Investigate, Attempt::Ended);

    assert_eq!(live_comment.unwrap_err().code(), Code::NoCard);
    assert_eq!(ended_comment.unwrap_err().code(), Code::NoCard);
    let written = created.unwrap();
    assert_eq!(
        (written.len(), written[0].card, written[0].event.kind()),
        (1, id(102), "card.created")
    );
    assert_eq!(late.unwrap_err().code(), Code::NotLive);
}

/// What ada's laptop meets when it resumes a card that two paused, a row for who paused it first and in it a word for who paused it as well, each in the order of [`pausers`]: `ok` where the resume is written, else whose pause its refusal names.
const BY_ADAS_LAPTOP: [&str; 7] = [
    "ok ok else else program ok else",
    "ok ok else else program ok else",
    "else else else else else else else",
    "else else else else else else else",
    "program program program program program program program",
    "ok ok else else program ok else",
    "else else else else else else else",
];

/// What grace's laptop meets when it resumes each of those cards, as [`BY_ADAS_LAPTOP`] writes it.
const BY_GRACES_LAPTOP: [&str; 7] = [
    "else else else else else else else",
    "else else else else else else else",
    "else else ok ok program else else",
    "else else ok ok program else else",
    "program program program program program program program",
    "else else else else else else else",
    "else else else else else else else",
];

/// Returns an agent's session on the laptop of the engineer `actor`.
fn laptop(actor: ActorId) -> Caller {
    Caller::Laptop {
        actor,
        role: PersonRole::Engineer,
    }
}

/// Returns the engineer grace at the page.
fn grace_herself() -> Caller {
    person(grace(), PersonRole::Engineer)
}

/// Returns who pauses a card, each with the door that they came through: ada, her laptop, grace, her laptop, the program by itself, ada through a door that this program does not know, and somebody else through that door.
fn pausers() -> [(ActorId, Open<Via>); 7] {
    let unknown = || serde_json::from_value(json!("window")).unwrap();
    [
        (ada(), Open::Known(Via::Page)),
        (ada(), Open::Known(Via::Laptop)),
        (grace(), Open::Known(Via::Page)),
        (grace(), Open::Known(Via::Laptop)),
        (id(70), Open::Known(Via::Engine)),
        (ada(), unknown()),
        (id(80), unknown()),
    ]
}

/// Returns the bug once each of `pausers` paused it, in their order.
fn paused_by<'a>(pausers: impl IntoIterator<Item = &'a (ActorId, Open<Via>)>) -> Card {
    let pause = Event::TagAdded(TagAdded {
        tag: "paused".parse().unwrap(),
        plain: false,
        reason: None,
    });
    pausers.into_iter().fold(bug().0, |card, (actor, via)| {
        let line = Entry {
            actor: *actor,
            via: via.clone(),
            ..entry(9, &engineer(), now(), &pause)
        };
        evolve(Some(card), &line).unwrap()
    })
}

/// Returns the kinds of the lines that `command` by `caller` writes on `card`; or the code of its refusal, its sentence and its `details`.
fn met(
    card: &Card,
    command: &Command,
    caller: &Caller,
) -> Result<Vec<&'static str>, (Code, String, Value)> {
    decide(Some(card), command, caller, &given(), now())
        .map(|lines| lines.iter().map(|line| line.event.kind()).collect())
        .map_err(|refused| {
            let details = json!(refused)["details"].clone();
            (code_of(&refused), refused.to_string(), details)
        })
}

/// Returns what an agent is told of a stop that is not its own person's alone: that `what` is `whose`, with `details`.
fn left(what: &str, whose: &str, details: Value) -> (Code, String, Value) {
    let sentence =
        format!("The {what} is {whose}, and an agent ends only one that its own person made.");
    (Code::PersonOnly, sentence, details)
}

/// An agent on an engineer's laptop resumes a card that two paused only where each pause is its own person's, by an act of theirs or by an agent of theirs, in whatever order they came; a person resumes it whoever paused it, and that one resume ends every pause of it. A pause through a door that this program does not know is its actor's.
///
/// Scenario: each of the seven of [`pausers`] pauses the bug, and then each of the seven as well. Ada's laptop resumes each of the 49 cards, and so do grace's laptop, ada and grace.
///
/// Expected behavior:
/// - each laptop meets what its table says: `ok` where both pauses are its own person's, else a refusal whose sentence names the first pause that is not, as somebody else's or as the program's;
/// - ada and grace each resume every card by one `tag.removed`, after which no pause of it stands.
#[test]
fn an_agent_resumes_a_card_that_two_paused_only_where_each_pause_is_its_own_persons() {
    let resume = Command::Resume(Resume { reason: None });
    let cards = pausers().map(|first| pausers().map(|second| paused_by([&first, &second])));
    let word = |card: &Card, caller: &Caller| match met(card, &resume, caller) {
        Ok(_) => "ok".to_owned(),
        Err((_, sentence, _)) if sentence.contains("The pause is somebody else's,") => {
            "else".to_owned()
        }
        Err((_, sentence, _)) if sentence.contains("The pause is the program's,") => {
            "program".to_owned()
        }
        Err((_, sentence, _)) => sentence,
    };
    let table = |caller: &Caller| {
        let row = |row: &[Card; 7]| row.each_ref().map(|card| word(card, caller)).join(" ");
        cards.each_ref().map(row)
    };

    assert_eq!(table(&laptop(ada())), BY_ADAS_LAPTOP);
    assert_eq!(table(&laptop(grace())), BY_GRACES_LAPTOP);
    for caller in [engineer(), grace_herself()] {
        for card in cards.iter().flatten() {
            let (resumed, lines) = apply(Some(card.clone()), &resume, &caller, now(), &mut 20);

            let kinds: Vec<&str> = lines.iter().map(|line| line.event.kind()).collect();
            assert_eq!(kinds, ["tag.removed"], "{caller:?}: {:?}", card.pauses);
            assert_eq!(resumed.unwrap().pauses, [], "{caller:?}: {:?}", card.pauses);
        }
    }
}

/// Returns the piece 101 that `caller` splits `card` into.
fn piece_of(card: &Card, caller: &Caller) -> Card {
    let split = Command::Split(Split {
        pieces: vec![Piece {
            card: id(101),
            title: "Read the export".to_owned(),
        }],
    });
    let written = decide(Some(card), &split, caller, &given(), now()).unwrap();
    let of_the_piece = written.iter().filter(|line| line.card == id(101));
    of_the_piece
        .fold(None, |piece, line| {
            evolve(piece, &entry(20, caller, now(), &line.event))
        })
        .unwrap()
}

/// An agent on an engineer's laptop hands back a card that its own person holds, whether they took it or an agent of theirs did, and no other; a person hands back every card that a person holds.
///
/// Scenario: ada takes the bug, and so do her laptop, grace and grace's laptop, each a bug that the program holds; grace creates a bug that she takes at once; and ada's laptop splits one that grace took, which is working, into a piece. Ada's laptop hands each back, the piece among them, and so does ada by an act of her own.
///
/// Expected behavior:
/// - the laptop's hand-back of what ada or her laptop took writes `card.handed_back`;
/// - its hand-back of the other four is refused `person_only`, by a sentence that says that the take is somebody else's, with since when and by whom, grace;
/// - ada's own hand-back of each of the six writes `card.handed_back`.
#[test]
fn an_agent_hands_back_what_its_own_person_holds_and_a_person_every_card() {
    let hand_back = Command::HandBack(HandBack {});
    let create = Command::Create(Create {
        take: Some(true),
        ..a_bug()
    });
    let made = |card, command: &Command, caller: &Caller| {
        apply(card, command, caller, now(), &mut 10).0.unwrap()
    };
    let takers = [engineer(), laptop(ada()), grace_herself(), laptop(grace())];
    let taken = takers.map(|taker| made(Some(bug().0), &Command::Take(Take {}), &taker));
    let born_taken = made(None, &create, &grace_herself());
    let piece = piece_of(&in_role(&taken[2], Role::Working), &laptop(ada()));
    let cards: Vec<&Card> = taken.iter().chain([&born_taken, &piece]).collect();
    let by = |caller: &Caller| -> Vec<_> {
        let each = cards.iter().map(|card| met(card, &hand_back, caller));
        each.collect()
    };

    let handed_back = || Ok(vec!["card.handed_back"]);
    let graces = || {
        let details = json!({ "since": now(), "by": grace() });
        Err(left("take", "somebody else's", details))
    };
    assert_eq!(
        by(&laptop(ada())),
        [
            handed_back(),
            handed_back(),
            graces(),
            graces(),
            graces(),
            graces()
        ]
    );
    assert_eq!(by(&engineer()), [(); 6].map(|()| handed_back()));
}

/// An agent on an engineer's laptop opens again a card that its own person closed, by an act of theirs or by an agent of theirs, and no other, whether it reopens the card or moves it out of the role that closed it; a person opens every closed card again.
///
/// Scenario: ada closes the bug, which is landing, as answered, and so do her laptop, grace, who says why, and grace's laptop; the program moves it into done, since all its changes merged; and a build's turn moves a question, which is ungated, from working into done. Ada's laptop reopens each and moves each into working, and so does ada by an act of her own.
///
/// Expected behavior:
/// - what ada or her laptop closed, the laptop's reopening writes `card.reopened` of, and its move `card.moved`;
/// - both are refused `person_only` of the other four, by a sentence that says that the close is somebody else's, of grace's two and of the turn's, which is its actor's, and the program's, of the one that merged, with since when, by whom, and why, where grace said it;
/// - ada's own reopening and move of each of the six are written.
#[test]
fn an_agent_opens_again_what_its_own_person_closed_and_a_person_every_card() {
    let reopen = Command::Reopen(Reopen {
        reason: "It came back.".to_owned(),
    });
    let back = Command::Move(Move {
        to: Role::Working,
        cites: None,
    });
    let landing = in_role(&bug().0, Role::Landing);
    let closed = |caller: Caller, words: Option<&str>| {
        let close = Command::Close(Close {
            how: Closing::Answer,
            words: words.map(str::to_owned),
        });
        let card = Some(landing.clone());
        apply(card, &close, &caller, now(), &mut 10).0.unwrap()
    };
    let (_, merged) = platform_decided(&landing, Role::Done, Why::AllMerged).unwrap();
    let question = Card {
        card_type: Some("question".parse().unwrap()),
        ..in_role(&bug().0, Role::Working)
    };
    let done = Command::Move(Move {
        to: Role::Done,
        cites: None,
    });
    let build = turn(Kind::Build, Attempt::Live);
    let answered = apply(Some(question), &done, &build, now(), &mut 10).0;
    let cards = [
        closed(engineer(), None),
        closed(laptop(ada()), None),
        closed(grace_herself(), Some("It is no bug.")),
        closed(laptop(grace()), None),
        merged,
        answered.unwrap(),
    ];
    let by = |command: &Command, caller: &Caller| {
        cards.each_ref().map(|card| met(card, command, caller))
    };

    let told = |whose, details| Err(left("close", whose, details));
    let since = now();
    let laptops = |written: &'static str| {
        [
            Ok(vec![written]),
            Ok(vec![written]),
            told(
                "somebody else's",
                json!({ "since": since, "by": grace(), "reason": "It is no bug." }),
            ),
            told("somebody else's", json!({ "since": since, "by": grace() })),
            told(
                "the program's",
                json!({ "since": since, "by": id::<ActorId>(70) }),
            ),
            told(
                "somebody else's",
                json!({ "since": since, "by": build.actor() }),
            ),
        ]
    };
    assert_eq!(by(&reopen, &laptop(ada())), laptops("card.reopened"));
    assert_eq!(by(&back, &laptop(ada())), laptops("card.moved"));
    for (command, written) in [(&reopen, "card.reopened"), (&back, "card.moved")] {
        let hers = by(command, &engineer());
        assert_eq!(hers, [(); 6].map(|()| Ok(vec![written])), "{command:?}");
    }
}

/// An agent on an engineer's laptop makes nobody else's take or close its own person's, by which it would then let the card go on: neither by the same command again, nor by a move of a closed card from one closed role into the other, which would close it anew.
///
/// Scenario: grace takes the bug, and closes another as answered, which puts it in done; ada's laptop takes the first, closes the second, and moves the second into dropped.
///
/// Expected behavior:
/// - the take is refused `not_yours`, and the close `duplicate`;
/// - the move is refused `person_only`, by a sentence that says that the close is somebody else's, with since when and by whom, grace.
#[test]
fn an_agent_makes_nobody_elses_stop_its_own_persons() {
    let take = Command::Take(Take {});
    let close = Command::Close(Close {
        how: Closing::Answer,
        words: None,
    });
    let drop = Command::Move(Move {
        to: Role::Dropped,
        cites: None,
    });
    let graces = |stop: &Command| {
        let stopped = apply(Some(bug().0), stop, &grace_herself(), now(), &mut 10).0;
        stopped.unwrap()
    };
    let (taken, closed) = (graces(&take), graces(&close));

    let again = [(&taken, &take), (&closed, &close)]
        .map(|(card, stop)| met(card, stop, &laptop(ada())).map_err(|(code, _, _)| code));
    let moved = met(&closed, &drop, &laptop(ada()));

    assert_eq!(again, [Err(Code::NotYours), Err(Code::Duplicate)]);
    let details = json!({ "since": now(), "by": grace() });
    assert_eq!(moved, Err(left("close", "somebody else's", details)));
}
