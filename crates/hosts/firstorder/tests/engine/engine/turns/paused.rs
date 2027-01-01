// SPDX-License-Identifier: Apache-2.0
//! A card's pause from its command to its turn: the board's endpoint, asked over HTTP by the token of an engineer's laptop, and the engine and the pool that a test drives by hand, on one database.

use access_domain::{Email, TokenType};
use access_infrastructure::PostgresStore as AccessStore;
use access_ports::suite::keep_persons_token;
use board_infrastructure::PostgresStore as BoardStore;
use board_infrastructure::testing::bound_to;
use flow_application::{Advanced, Turned};
use serde_json::{Value, json};
use wire::Open;
use wire::access::OrganisationId;
use wire::board::{ActorId, CardId, Via};
use wire::flow::{AttemptRef, Ending, TurnNumber};
use wire::policy;

use super::whole::{Program, handed};
use crate::asking::{command, served, token};
use crate::engine::arrivals::kinds::end;
use crate::engine::arrivals::reference;
use crate::engine::micros;

/// Ada, an engineer whom the policy lists.
const ADA: ActorId = ActorId::numbered(1);

impl Program {
    /// Lists Ada as an engineer, keeps a token of her laptop's, and returns its text.
    async fn adas_laptop(&mut self) -> String {
        let (ada, alan) = ("ada@example.com", "alan@example.com");
        self.both
            .lists([(ada, "Ada", "engineer", 1), (alan, "Alan", "reporter", 2)])
            .await;
        let bound = self.both.bound().fixed(micros(self.next()));
        let made = token(TokenType::Laptop, self.both.organisation.as_str(), 1);
        let address: policy::Email = ada.parse().unwrap();
        let unit = bound.begin().await.unwrap();
        let store = AccessStore::new(bound);
        let kept = keep_persons_token(&store, unit, &Email::read(&address), ADA, &made).await;
        kept.unwrap().finish().await.unwrap();
        made.written().to_owned()
    }

    /// Sends the command `name` of `args` to `card` over HTTP, at the second after the last unit's, by the token `shown`, under its own name as its key; and returns the status and the JSON that it answers.
    async fn sends_to_card(
        &mut self,
        shown: &str,
        card: CardId,
        name: &'static str,
        args: &Value,
    ) -> (u16, Value) {
        let (database, now) = (self.both.empty.database().clone(), micros(self.next()));
        let stores = move |organisation: &OrganisationId| {
            let bound = bound_to(database.clone(), organisation).fixed(now);
            board_api::Stores {
                board: BoardStore::new(bound.clone()),
                access: AccessStore::new(bound),
            }
        };
        let path = format!("/v1/orgs/local/cards/{card}/{name}");
        let (shown, args) = (shown.to_owned(), args.to_string());
        let answer = served(board_api::endpoints(stores, None), move |listen| {
            command(listen, &path, &shown, name, &args)
        })
        .await;
        // A unit of the endpoint's that only read was dropped, and may hold the card, which the next unit locks.
        self.both.until_free().await;
        answer
    }
}

/// An agent on an engineer's laptop pauses a card whose turn runs, by one request over HTTP: the turn is asked to stop, and none begins on the card, however long it stands paused; and by another it resumes the card, and the next turn begins.
///
/// Scenario: Ada is an engineer, and a token of her laptop's is kept. The turn 1 of a card is begun and claimed, and the claim taken. Her laptop sends `pause` to the card, for a reason, and the engine advances it; the pool claims, naming the attempt, and then naming none; the engine takes what arrived; and four hours later the engine advances the card, and the pool claims. Her laptop sends `resume`, the engine advances the card, and the pool claims.
///
/// Expected behavior:
/// - the pause is 200, and the advance after it leaves the turn stopping; the pool is told to remove the attempt, and once it is gone the turn ends, stopped;
/// - four hours later the card waits, for no time, and the pool is handed nothing;
/// - the resume is 200, the turn 2 begins, and the pool is handed its attempt 1;
/// - the log holds that Ada put the tag `paused` on the card and took it off, each through a laptop.
#[tokio::test]
async fn a_laptop_pauses_a_card_and_no_turn_begins_on_it_until_the_laptop_resumes_it() {
    let mut program = Program::begun().await;
    let laptop = program.adas_laptop().await;
    let card = program.waiting().await;
    program.advances(card).await;
    program.claims(&[]).await;
    program.takes(card).await;
    let one = reference(1, 1);

    let why = json!({ "reason": "The brief names the wrong repository." });
    let paused = program.sends_to_card(&laptop, card, "pause", &why).await;
    let stopping = program.advances(card).await;
    let told = program.claims(&[one]).await;
    program.claims(&[]).await;
    let ended = program.takes(card).await;
    program.waits_out_the_limit();
    let waits = program.advances(card).await;
    let nothing = handed(&program.claims(&[]).await);
    let resumed = program
        .sends_to_card(&laptop, card, "resume", &json!({}))
        .await;
    let begins = program.advances(card).await;
    let next = handed(&program.claims(&[]).await);
    let lines = program.both.entries(card).await;
    program.both.remove().await;

    assert_eq!([paused.0, resumed.0], [200; 2], "{paused:?} {resumed:?}");
    assert_eq!(stopping, Advanced::Turned(Turned::Stopping(one)));
    assert_eq!((handed(&told), told.stopped), (vec![], vec![one]));
    assert_eq!(ended, [end(1, Ending::Stopped)]);
    assert_eq!(waits, Advanced::Waits { until: None });
    assert_eq!(nothing, []);
    let two = AttemptRef {
        turn: TurnNumber::FIRST.next(),
        ..one
    };
    assert_eq!(begins, Advanced::Turned(Turned::Began(two)));
    assert_eq!(next, [two]);
    let tags: Vec<_> = lines
        .iter()
        .filter(|line| line.event.kind().starts_with("tag."))
        .map(|line| (line.event.kind(), line.actor, line.via.clone()))
        .collect();
    let by_ada = |kind| (kind, ADA, Open::Known(Via::Laptop));
    assert_eq!(tags, ["tag.added", "tag.removed"].map(by_ada));
}
