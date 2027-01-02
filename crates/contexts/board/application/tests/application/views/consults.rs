// SPDX-License-Identifier: Apache-2.0
//! Laws 82 and 83: what a card's view tells of its consults, and of the comments that answer them, to whoever reads the card, a turn among them; and what the feed tells of a hand-over.

use board_ports::Line;
use firstorder_board_application::{Judging, Sender, Store, begin, feed, finish, lock, turn_card};
use serde_json::{Value, json};
use wire::access::{Caller, Classification, Kind, Role, Surface, Turn};
use wire::board::{
    ActorId, Close, Closing, Command, CommentId, Consult, ConsultId, ConsultUnanswered, Handover,
    UnansweredWhy, Via,
};
use wire::log::Event;

use crate::given::{
    self, Granted, ORGANISATION, card, commit, judging, kept, key, platforms, untaken,
};

/// A reporter of the policy's, who created the card and is nobody else to it.
const REPORTER: ActorId = ActorId::numbered(0xe002);

/// The actor of the organisation's builds.
const BUILDS: ActorId = ActorId::numbered(0xd001);

/// The actor of its investigations.
const INVESTIGATIONS: ActorId = ActorId::numbered(0xd002);

/// The first question, which ends in a tag character, which no screen shows.
const HIDING: &str = "Is the year that the export begins at written anywhere?\u{e0041}";

/// The second, which hides nothing.
const PLAIN: &str = "Does any export hold a policy with no end date?";

/// Returns the policy of the tests, which lists [`REPORTER`] as a reporter.
fn policy() -> Judging {
    let mut judging = judging(&["main"]);
    judging.listed.insert(REPORTER, Role::Reporter);
    judging
}

/// Returns [`REPORTER`], on the page.
const fn reporter() -> Caller {
    Caller::Person {
        actor: REPORTER,
        role: Role::Reporter,
        surface: Surface::Page,
    }
}

/// Returns the live turn of `kind` on the card 1, each kind as the actor of its own.
fn turn(kind: Kind) -> Turn {
    Turn {
        actor: match kind {
            Kind::Build => BUILDS,
            Kind::Investigate => INVESTIGATIONS,
        },
        kind,
        card: card(1),
        number: wire::flow::TurnNumber::FIRST,
        live: true,
    }
}

/// Returns the consult numbered `n`, which asks `question`.
fn consult(n: u128, question: &str) -> Command {
    Command::Consult(Consult {
        consult: ConsultId::numbered(n),
        question: question.to_owned(),
    })
}

/// Sends `command` to the card 1 by `caller`, under a key of its own, `under`.
async fn sends(store: &impl Store, caller: &Caller, command: &Command, under: &str) {
    commit(
        store,
        &policy(),
        card(1),
        command,
        caller,
        &key(under),
        None,
    )
    .await
    .unwrap();
}

/// Has an investigation's turn answer the consult that stands on the card 1, by the comment numbered `n` with the words `text`, while an investigation may read the data `reading`.
async fn hands_over(store: &impl Store, n: u128, text: &str, reading: Classification) {
    let mut policy = policy();
    policy.may_read.investigate = reading;
    let answer = Command::Handover(Handover {
        comment: CommentId::numbered(n),
        text: text.to_owned(),
    });
    let investigation = Caller::Turn(turn(Kind::Investigate));
    let under = key(&format!("answer-{n}"));
    commit(
        store,
        &policy,
        card(1),
        &answer,
        &investigation,
        &under,
        None,
    )
    .await
    .unwrap();
}

/// Has the program say that the consult numbered `n` of the card 1 goes unanswered, since its investigation ended, through `engines`, the store run as the platform's database role.
async fn goes_unanswered(engines: &impl Store, n: u128) {
    let line = Line {
        card: Some(card(1)),
        event: Event::ConsultUnanswered(ConsultUnanswered {
            consult: ConsultId::numbered(n),
            why: UnansweredWhy::TurnEnded.into(),
        }),
        actor: ActorId::numbered(0xf001),
        via: Via::Engine,
        policy: policy().policy,
        cause: None,
    };
    let unit = begin(engines).await.unwrap();
    let (unit, _) = lock(engines, unit, card(1)).await.unwrap();
    let (unit, _) = engines.now(unit).await.unwrap();
    let (unit, _) = engines.append(unit, &[line]).await.unwrap();
    finish(engines, unit).await.unwrap();
}

/// Returns the part `part` of the card 1, its consults or its comments, as an engineer, its reporter, a build and an investigation are each told it.
async fn told(store: &impl Store, part: &str) -> [Value; 4] {
    let (access, policy) = (Granted::default(), policy());
    let organisation = ORGANISATION.parse().unwrap();
    let named = card(1).to_string();
    let viewed = async |caller: &Caller| {
        let view = given::viewed(store, (&access, &policy), &named, caller).await;
        json!(view.unwrap())[part].clone()
    };
    let turns = async |kind| {
        let read = turn_card(store, &access, &policy, &organisation, turn(kind)).await;
        json!(read.unwrap())["card"][part].clone()
    };
    [
        viewed(&given::caller()).await,
        viewed(&reporter()).await,
        turns(Kind::Build).await,
        turns(Kind::Investigate).await,
    ]
}

/// Returns the lines of the card 1 as the feed tells them to `caller`, each as it is written there.
async fn fed(store: &impl Store, caller: &Caller) -> Vec<Value> {
    let sender = Sender {
        organisation: &ORGANISATION.parse().unwrap(),
        caller,
    };
    let (access, policy) = (Granted::default(), policy());
    let page = feed(store, &access, &policy, &sender, None, Some(card(1))).await;
    let page = page.unwrap();
    page.iter()
        .map(|line| json!(line)["item"].clone())
        .collect()
}

/// Returns `consult` as [`told`] tells it, without its times, which are the store's: that it was settled no sooner than it was asked is asserted here.
fn timeless(consult: &Value) -> Value {
    let mut consult = consult.clone();
    let fields = consult.as_object_mut().unwrap();
    let asked = fields.remove("at").unwrap();
    if let Some(settled) = fields.remove("settled_at") {
        assert!(settled.as_str() >= asked.as_str(), "{settled} {asked}");
    }
    consult
}

/// A card's view tells each consult of the card, what it asks, who asked it and when, whether its question hides something, and, once it is settled, how, why and when, to whoever reads the card, a build and an investigation among them.
///
/// Scenario: a reporter creates the card 1, and a build asks it a question that ends in a tag character; the program says that it goes unanswered, since its investigation ended; the build asks a second, which hides nothing; and an engineer closes the card as answered. After each question and after the close, the card is read by the engineer, by the reporter, by a build and by an investigation.
///
/// Expected behavior:
/// - of a card with no consult, nothing is said of any;
/// - the first question is told as the build asked it, by the actor of the builds, and that it hides something; it stands at first, and then went unanswered, since the turn ended;
/// - the second is told beside it, in the order of their ids, and nothing is said of what it hides; it stands at first, and then the card was closed;
/// - the four are told the same each time.
#[tokio::test]
async fn a_card_tells_each_consult_and_how_it_was_settled_to_whoever_reads_it() {
    let empty = kept(&["main"]).await;
    let (store, engines) = (empty.store(), platforms(&empty));
    let build = Caller::Turn(turn(Kind::Build));
    let close = Command::Close(Close {
        how: Closing::Answer,
        words: None,
    });

    sends(&store, &reporter(), &untaken(1), "create").await;
    let none = told(&store, "consults").await;
    sends(&store, &build, &consult(70, HIDING), "first").await;
    let first = told(&store, "consults").await;
    goes_unanswered(&engines, 70).await;
    sends(&store, &build, &consult(71, PLAIN), "second").await;
    let second = told(&store, "consults").await;
    sends(&store, &given::caller(), &close, "close").await;
    let closed = told(&store, "consults").await;
    empty.remove().await.unwrap();

    let asked = |n: u128| json!({ "consult": ConsultId::numbered(n), "asker": BUILDS });
    let with = |mut told: Value, fields: Value| {
        let fields = fields.as_object().unwrap().clone();
        told.as_object_mut().unwrap().extend(fields);
        told
    };
    let hiding = with(
        asked(70),
        json!({ "question": HIDING, "question_hides": true }),
    );
    let plain = with(asked(71), json!({ "question": PLAIN }));
    let unanswered = with(
        hiding.clone(),
        json!({ "settled": "unanswered", "why": "turn_ended" }),
    );
    let with_card = with(plain.clone(), json!({ "settled": "card_closed" }));
    assert_eq!(none, [Value::Null, Value::Null, Value::Null, Value::Null]);
    for (told, expected) in [
        (first, vec![hiding]),
        (second, vec![unanswered.clone(), plain]),
        (closed, vec![unanswered, with_card]),
    ] {
        for read in told {
            let read = read.as_array().unwrap().iter().map(timeless);
            assert_eq!(read.collect::<Vec<_>>(), expected);
        }
    }
}

/// A card's view tells whoever reads the card that a hand-over answered a consult, when, and by which comment; and the words of that comment only to those who are shown them as of any comment, so that an answer that is held is there for everyone, and its words for few.
///
/// Scenario: a reporter creates the card 1. A build asks it the consult 70, and an investigation answers that by the comment 90, while the policy lets it read internal data alone; the build asks the consult 71, and the investigation answers that by the comment 91, while it may read private data. The card is then read by an engineer, by the reporter, by a build and by an investigation.
///
/// Expected behavior:
/// - each of the four is told that 70 was answered, by the comment 90, and 71, by the comment 91, and no why of either;
/// - each is told both comments; the words of 90 are there for all four, and those of 91 for the engineer and the investigation alone.
#[tokio::test]
async fn an_answered_consult_names_its_comment() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let build = Caller::Turn(turn(Kind::Build));
    let (open, held) = ("It holds two.", "It holds those of Example.");

    sends(&store, &reporter(), &untaken(1), "create").await;
    sends(&store, &build, &consult(70, PLAIN), "first").await;
    hands_over(&store, 90, open, Classification::Internal).await;
    sends(&store, &build, &consult(71, PLAIN), "second").await;
    hands_over(&store, 91, held, Classification::Restricted).await;
    let consults = told(&store, "consults").await;
    let comments = told(&store, "comments").await;
    empty.remove().await.unwrap();

    let answered = |consult: u128, comment: u128| {
        json!({
            "consult": ConsultId::numbered(consult), "asker": BUILDS, "question": PLAIN,
            "settled": "answered", "comment": CommentId::numbered(comment),
        })
    };
    for read in consults {
        let read = read.as_array().unwrap().iter().map(timeless);
        assert_eq!(
            read.collect::<Vec<_>>(),
            [answered(70, 90), answered(71, 91)]
        );
    }
    let words = comments.map(|read| {
        let each = read.as_array().unwrap().iter();
        each.map(|comment| (comment["comment"].clone(), comment["body"].clone()))
            .collect::<Vec<_>>()
    });
    let [first, second] = [90, 91].map(|n| json!(CommentId::numbered(n)));
    let shown = vec![(first.clone(), json!(open)), (second.clone(), json!(held))];
    let kept_back = vec![(first, json!(open)), (second, Value::Null)];
    assert_eq!(words, [shown.clone(), kept_back.clone(), kept_back, shown]);
}

/// The line of a hand-over is told in the feed, whole, to whoever reads the card's board, though the answer is held: it says which consult was answered, and by which comment, and holds no word of it. The comment's own line stands before it, and its words are there for few.
///
/// Scenario: a reporter creates the card 1. A build asks it the consult 70, and an investigation answers that by the comment 90, while it may read private data. An engineer and the reporter each read the card's lines in the feed.
///
/// Expected behavior:
/// - each is told one line of the kind `handover.given`, whose payload is the consult 70 and the comment 90;
/// - the line of the comment 90 stands there for both, and holds its words for the engineer alone.
#[tokio::test]
async fn the_line_of_a_hand_over_is_told_to_whoever_reads_its_board() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let build = Caller::Turn(turn(Kind::Build));
    let held = "It holds those of Example.";

    sends(&store, &reporter(), &untaken(1), "create").await;
    sends(&store, &build, &consult(70, PLAIN), "first").await;
    hands_over(&store, 90, held, Classification::Restricted).await;
    let engineers = fed(&store, &given::caller()).await;
    let reporters = fed(&store, &reporter()).await;
    empty.remove().await.unwrap();

    let comment = CommentId::numbered(90);
    let of = |lines: &[Value], kind: &str| {
        let of_kind = lines.iter().filter(|line| line["kind"] == kind);
        of_kind
            .map(|line| line["payload"].clone())
            .collect::<Vec<_>>()
    };
    let given = [json!({ "consult": ConsultId::numbered(70), "comment": comment })];
    for lines in [&engineers, &reporters] {
        assert_eq!(of(lines, "handover.given"), given, "{lines:?}");
    }
    let words = [&engineers, &reporters].map(|lines| {
        let comments = of(lines, "comment.added");
        assert_eq!(comments.len(), 1, "{lines:?}");
        comments[0]["body"].clone()
    });
    assert_eq!(words, [json!(held), Value::Null]);
}
