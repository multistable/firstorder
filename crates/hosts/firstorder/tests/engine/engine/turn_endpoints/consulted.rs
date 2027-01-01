// SPDX-License-Identifier: Apache-2.0
//! A consult from its asking until the build goes on, as a turn sends it over HTTP and the engine follows it: the investigation that it begins, which a pool has a slot for or has none, and the one build that begins after.

use flow_application::{Advanced, Pool, Slots, Turned};
use serde_json::{Value, json};
use wire::Open;
use wire::access::Kind;
use wire::board::{
    Addressee, CardId, CommentAdded, CommentId, ConsultId, ConsultUnanswered, Seq, UnansweredWhy,
};
use wire::flow::{AttemptNumber, AttemptRef, HandedClaim, Occasion, TurnNumber};
use wire::log::Event;

use super::super::pools::{made, pool, registered};
use super::super::turns::{Program, kinds};
use super::{claimed, end, refusal, token_of};
use crate::engine::{Both, POOL, card};

/// The question that the build asks.
const QUESTION: &str = "Which table holds the old rows?";

impl Program {
    /// Has the pool claim the one offer that waits, and the engine take that, for `card`; and returns the claim.
    async fn claims_next(&mut self, card: CardId) -> HandedClaim {
        let claim = self.claims(&[]).await.claims.remove(0);
        self.takes(card).await;
        claim
    }

    /// Sends the consult 1 for the turn whose attempt `claim` hands, and fails where it is refused.
    async fn consults(&mut self, claim: &HandedClaim) {
        let args = json!({ "consult": ConsultId::numbered(1), "question": QUESTION });
        let sent = vec![("consult", "consult-1".to_owned(), args)];
        let answers = self.sends(claim, &token_of(claim), sent).await;
        assert_eq!(answers[0].0, 200, "{answers:?}");
    }

    /// Has the turn whose attempt `claim` hands say that its work is done, and that its session read a line past every one of the log, and the engine take that and advance `card`; and returns what the advance answered.
    async fn completes(&mut self, claim: &HandedClaim, card: CardId) -> Advanced {
        let said = end("completed", 0, Seq::new(9_000));
        let (status, answer) = self.tells(claim, &token_of(claim), "end", &said).await;
        assert_eq!(status, 200, "{answer}");
        self.takes(card).await;
        self.advances(card).await
    }
}

/// Returns that the turn `turn` of the card 1 began, with its first attempt.
fn began(turn: TurnNumber) -> Advanced {
    Advanced::Turned(Turned::Began(AttemptRef {
        card: card(1),
        turn,
        attempt: AttemptNumber::FIRST,
    }))
}

/// Returns that the consult 1 went unanswered.
fn unanswered() -> Advanced {
    Advanced::Turned(Turned::Unanswered(ConsultId::numbered(1)))
}

/// Returns what the work order of `claim` says of its turn: its session's kind, why it began, and the platform's sentence for that.
fn ordered(claim: &HandedClaim) -> (Open<Kind>, Open<Occasion>, String) {
    let order = claim.work_order.read().unwrap();
    (order.kind, order.why, order.opening)
}

/// A build asks an investigation of its card a question, and is begun again once, when that investigation has ended, whatever a person says meanwhile; the investigation reads the question on the card, as what the build asked, and in no order.
///
/// Scenario: the engine begins the build of a card that waits to start, and the pool, which has a slot of each kind, claims it. The build asks, by a consult, and a person comments on the card; the build says that its work is done, and the engine advances the card. The pool claims what was offered, and its turn reads the card, and says that its work is done. The engine advances the card twice, the pool claims again, and that turn says that its work is done.
///
/// Expected behavior:
/// - the engine begins turn 2, says that the consult went unanswered once it ended, since the turn ended, and begins turn 3; after which the card waits for a line, though the comment came before both;
/// - turn 2 is an investigation, for the consult, and turn 3 a build, since it went unanswered, each opened by the platform's sentence; and no order holds the question;
/// - the card told to turn 2 holds the consult: who asked it, the actor of the build's line, when, and what;
/// - each turn's end names the line of that turn's own start as what its session read, turn 2's too, since the program knows of no later line that it was given.
#[tokio::test]
async fn a_consult_begins_an_investigation_and_then_the_build_once() {
    let (mut program, _, card, build) = claimed().await;
    program.takes(card).await;

    program.consults(&build).await;
    let asked = program.both.entries(card).await.last().unwrap().clone();
    let comment = Event::CommentAdded(CommentAdded {
        comment: CommentId::numbered(1),
        reply_to: None,
        private: false,
        held_for: None,
        passes: None,
        to: Addressee::Everyone.into(),
        body: "It is for the report of May.".to_owned(),
    });
    program.writes(comment, card).await;
    let mut advanced = vec![program.completes(&build, card).await];
    let answering = program.claims_next(card).await;
    let (_, told) = program.reads(&answering).await;
    advanced.push(program.completes(&answering, card).await);
    advanced.push(program.advances(card).await);
    let goes_on = program.claims_next(card).await;
    advanced.push(program.completes(&goes_on, card).await);
    let lines = program.both.entries(card).await;
    program.both.remove().await;

    let second = TurnNumber::FIRST.next();
    let waits = Advanced::Waits { until: None };
    assert_eq!(
        advanced,
        [began(second), unanswered(), began(second.next()), waits]
    );
    let said =
        |kind: Kind, why: Occasion, opening: &str| (kind.into(), why.into(), opening.to_owned());
    assert_eq!(
        [&answering, &goes_on].map(ordered),
        [
            said(
                Kind::Investigate,
                Occasion::Consulted,
                "A build of the card asked an investigation a question, by a consult that stands on the card."
            ),
            said(
                Kind::Build,
                Occasion::Unanswered,
                "The question that the card's last build asked went unanswered."
            ),
        ]
    );
    for claim in [&answering, &goes_on] {
        let written = serde_json::to_string(claim).unwrap();
        assert!(!written.contains(QUESTION), "{written}");
    }
    let consults: &Value = &told["result"]["card"]["consults"];
    let stands = json!({
        "consult": ConsultId::numbered(1), "asker": asked.actor, "at": asked.at, "question": QUESTION,
    });
    assert_eq!(consults, &json!([stands]));
    let (mut starts, mut read) = (Vec::new(), Vec::new());
    for line in &lines {
        if line.event.kind() == "turn.started" {
            starts.push(Some(line.seq));
        }
        if let Event::TurnEnded(ended) = &line.event {
            read.push(ended.read_through);
        }
    }
    let events: Vec<Event> = lines.into_iter().map(|line| line.event).collect();
    let unanswered = Event::ConsultUnanswered(ConsultUnanswered {
        consult: ConsultId::numbered(1),
        why: UnansweredWhy::TurnEnded.into(),
    });
    assert!(events.contains(&unanswered), "{events:?}");
    let of_turns = kinds(&events)
        .into_iter()
        .filter(|kind| *kind == "turn.started");
    assert_eq!(of_turns.count(), 3);
    assert_eq!(read, starts);
}

/// A build's second question, while its first stands, is refused in words that lead its turn out: they tell it to end, and never to send anything again.
///
/// Scenario: the engine begins the build of a card that waits to start, and the pool claims it. The build asks an investigation a question, by the consult 1; then another question, by the consult 2; and then the first once more, by the consult 1 and under another key.
///
/// Expected behavior:
/// - the second and the third are each 409 `duplicate`, for the reason `consult_stands`, with the fix that this test writes out: to end the turn, since the investigation begins then;
/// - the fix speaks of no new id, no new key and no sending again;
/// - the card holds the one consult.
#[tokio::test]
async fn a_second_question_is_told_to_end_the_turn_and_never_to_ask_again() {
    let (mut program, _, card, build) = claimed().await;
    program.takes(card).await;

    program.consults(&build).await;
    let asks = [(2, "How many of them are there?"), (1, QUESTION)];
    let sent = asks.map(|(n, question)| {
        let args = json!({ "consult": ConsultId::numbered(n), "question": question });
        ("consult", format!("another-{n}"), args)
    });
    let answers = program
        .sends(&build, &token_of(&build), sent.to_vec())
        .await;
    let held = program.both.read(card).await.consults.len();
    program.both.remove().await;

    let fix = "Read the turn's card: a consult stands on it already, and a card has one at a time. Ask no more of an investigation now, and end this turn: the investigation begins once it has ended, and a build of the card goes on after.";
    for answer in &answers {
        assert_eq!(refusal(answer), (409, "duplicate", "consult_stands"));
        assert_eq!(answer.1["fix"], fix);
    }
    for round in ["new id", "new key", "again", "once more"] {
        assert!(!fix.contains(round), "{round}");
    }
    assert_eq!((answers.len(), held), (2, 1));
}

/// Where the pool that the card's turns go to has no slot for an investigation, a consult goes unanswered as its turn would begin, and the build begins again: no offer is made that nothing would ever claim.
///
/// Scenario: an organisation's one pool has a slot of a build and none of an investigation. The engine begins the build of a card that waits to start, and the pool claims it; the build asks an investigation a question, by a consult, and says that its work is done. The engine advances the card twice.
///
/// Expected behavior:
/// - the first advance says that the consult went unanswered, and begins nothing; its line says that there is no slot;
/// - the second begins turn 2, a build, since the consult went unanswered.
#[tokio::test]
async fn a_consult_of_a_pool_with_no_slot_for_an_investigation_goes_unanswered_at_once() {
    let both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let builds_alone = Pool {
        slots: Slots {
            build: 1,
            investigate: 0,
        },
        ..pool(POOL, 1)
    };
    made(&both, &builds_alone).await.unwrap();
    assert!(registered(&both, &both.pools(), 1, POOL, "one").await);
    let mut program = both.driven(lease, 1);
    let card = program.waiting().await;
    program.advances(card).await;
    let build = program.claims_next(card).await;

    program.consults(&build).await;
    let first = program.completes(&build, card).await;
    let line = program.both.entries(card).await.last().unwrap().clone();
    let second = program.advances(card).await;
    let goes_on = program.claims_next(card).await;
    program.both.remove().await;

    assert_eq!(
        [first, second],
        [unanswered(), began(TurnNumber::FIRST.next())]
    );
    assert_eq!(
        line.event,
        Event::ConsultUnanswered(ConsultUnanswered {
            consult: ConsultId::numbered(1),
            why: UnansweredWhy::NoSlot.into(),
        })
    );
    let (kind, why, _) = ordered(&goes_on);
    assert_eq!(
        (kind, why),
        (Kind::Build.into(), Occasion::Unanswered.into())
    );
}
