// SPDX-License-Identifier: Apache-2.0
//! Law 82: what a card's view tells of its consults, to whoever reads the card, a turn among them.

use board_ports::Line;
use firstorder_board_application::{Judging, Store, begin, finish, lock, turn_card};
use serde_json::{Value, json};
use wire::access::{Caller, Kind, Role, Surface, Turn};
use wire::board::{
    ActorId, Close, Closing, Command, Consult, ConsultId, ConsultUnanswered, UnansweredWhy, Via,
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

/// Returns the consults of the card 1 as an engineer, its reporter, a build and an investigation are each told them.
async fn told(store: &impl Store) -> [Value; 4] {
    let (access, policy) = (Granted::default(), policy());
    let organisation = ORGANISATION.parse().unwrap();
    let named = card(1).to_string();
    let viewed = async |caller: &Caller| {
        let view = given::viewed(store, (&access, &policy), &named, caller).await;
        json!(view.unwrap())["consults"].clone()
    };
    let turns = async |kind| {
        let read = turn_card(store, &access, &policy, &organisation, turn(kind)).await;
        json!(read.unwrap())["card"]["consults"].clone()
    };
    [
        viewed(&given::caller()).await,
        viewed(&reporter()).await,
        turns(Kind::Build).await,
        turns(Kind::Investigate).await,
    ]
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
    let none = told(&store).await;
    sends(&store, &build, &consult(70, HIDING), "first").await;
    let first = told(&store).await;
    goes_unanswered(&engines, 70).await;
    sends(&store, &build, &consult(71, PLAIN), "second").await;
    let second = told(&store).await;
    sends(&store, &given::caller(), &close, "close").await;
    let closed = told(&store).await;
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
