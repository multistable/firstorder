// SPDX-License-Identifier: Apache-2.0
//! The build that goes on once an investigation answered what a build asked: what it is told of the answer, by its work order and by its card, where the answer is held for the card's engineer and where it is not. And what an answering turn is told whose attempt was lost after its hand-over.

use flow_application::{Advanced, Turned};
use serde_json::{Value, json};
use wire::access::Kind;
use wire::board::{Addressee, CommentAdded, CommentId};
use wire::flow::{AttemptNumber, AttemptRef, Occasion, ReturnedLoss, TurnNumber};
use wire::log::Event;

use super::{ANSWER, ASKED, NOTHING_TO_ANSWER, began, ordered};
use crate::engine::turn_endpoints::{claimed, refusal};
use crate::policy::policy;

/// How the build that goes on with an answer is opened.
const OPENING: &str = "An investigation answered a question that a build of the card asked, in the comment that its consult names. Where that comment shows no words, they are private, and what a person passed on of them, if anything, stands in a comment of that person's own.";

/// The word of [`ANSWER`] that an engineer passes on to nobody.
const PRIVATE: &str = "Swordfish";

/// What the engineer passes on of the answer.
const PASSED: &str = "The second holds them.";

/// Returns how the first consult of the card that `told` holds was settled, and by which comment.
fn settled(told: &Value) -> [Value; 2] {
    let consult = &told["result"]["card"]["consults"][0];
    ["settled", "comment"].map(|field| consult[field].clone())
}

/// Returns the id, the privacy and the words of each comment of the card that `told` holds.
fn comments(told: &Value) -> Vec<[Value; 3]> {
    let comments = told["result"]["card"]["comments"].as_array().unwrap();
    let said = |comment: &Value| ["comment", "private", "body"].map(|field| comment[field].clone());
    comments.iter().map(said).collect()
}

/// A build goes on with an answer that is held only once the card's engineer has passed it on, and is told that its question was answered, by which comment, and what the engineer wrote; and no word that they kept back, in its order or on its card.
///
/// Scenario: a card's build asks an investigation a question, by a consult, and ends. The investigation that the engine begins hands its answer over, which names a customer, and ends, and the engine advances the card. An engineer passes the answer on without the name, by the comment 2, and the engine advances the card again. The pool claims the turn that begins, which reads its card, and says that its work is done.
///
/// Expected behavior:
/// - the hand-over is answered that its words are held, and the card then waits for a line;
/// - once it is passed on, turn 3 begins, a build, since the question was answered, and its order is opened by the platform's sentence;
/// - the card told to it says that the consult was answered by the comment 1, which is private and shows no words, and holds the comment 2 in the engineer's words;
/// - neither the claim nor the card holds the customer's name;
/// - after the build's end the card waits for a line.
#[tokio::test]
async fn a_build_is_told_that_its_question_was_answered_and_no_held_word() {
    let (mut program, _, card, build) = claimed().await;
    program.takes(card).await;
    program.consults(&build).await;
    program.completes(&build, card).await;
    let answering = program.claims_next(card).await;
    let passes = Event::CommentAdded(CommentAdded {
        comment: CommentId::numbered(2),
        reply_to: None,
        to: Addressee::Everyone.into(),
        private: false,
        held_for: None,
        passes: Some(CommentId::numbered(1)),
        body: PASSED.to_owned(),
    });

    let (status, answer) = program.hands_over(&answering, 1).await;
    let mut advanced = vec![program.completes(&answering, card).await];
    program.writes(passes, card).await;
    advanced.push(program.advances(card).await);
    let goes_on = program.claims_next(card).await;
    let (_, told) = program.reads(&goes_on).await;
    advanced.push(program.completes(&goes_on, card).await);
    program.both.remove().await;

    assert_eq!(status, 200, "{answer}");
    assert!(answer["result"]["held"].is_string(), "{answer}");
    let waits = || Advanced::Waits { until: None };
    let third = TurnNumber::FIRST.next().next();
    assert_eq!(advanced, [waits(), began(third), waits()]);
    assert_eq!(
        ordered(&goes_on),
        (
            Kind::Build.into(),
            Occasion::Answered.into(),
            OPENING.to_owned()
        )
    );
    let [first, second] = [1, 2].map(|n| json!(CommentId::numbered(n)));
    assert_eq!(settled(&told), [json!("answered"), first.clone()]);
    assert_eq!(
        comments(&told),
        [
            [first, json!(true), Value::Null],
            [second, json!(false), json!(PASSED)],
        ]
    );
    for text in [serde_json::to_string(&goes_on).unwrap(), told.to_string()] {
        assert!(!text.contains(PRIVATE), "{text}");
    }
}

/// Where the policy lets an investigation read no private data, its answer is held for nobody: the build goes on with it as soon as the answering turn has ended, and reads it on its card, and never in its order; and a build of another card is told nothing of it.
///
/// Scenario: a policy by which an investigation may read internal data at the most is kept as a card's build runs. The build asks an investigation a question, by a consult, and ends; the investigation hands its answer over, and ends; and the engine advances the card. The pool claims the turn that begins, which reads its card, and ends. Then the engine begins the build of another card, which the pool claims, and that turn reads its own card.
///
/// Expected behavior:
/// - the hand-over is answered with no word of holding, and turn 3 begins at once, a build, since the question was answered;
/// - its card says that the consult was answered by the comment 1, which shows its words; and its order holds none of them;
/// - the other card's turn is told of no consult, and neither its claim nor its card holds a word of the answer.
#[tokio::test]
async fn an_answer_that_is_not_held_is_read_by_its_own_cards_build_alone() {
    let (mut program, _, card, build) = claimed().await;
    let mut lowered = policy();
    let internal = "[kind.investigate]\nmay_read = \"internal\"\n";
    lowered.insert("kinds.toml".to_owned(), internal.to_owned());
    program.both.keep(&lowered).await;
    program.takes(card).await;
    program.consults(&build).await;
    program.completes(&build, card).await;
    let answering = program.claims_next(card).await;

    let (status, answer) = program.hands_over(&answering, 1).await;
    let begins = program.completes(&answering, card).await;
    let goes_on = program.claims_next(card).await;
    let (_, told) = program.reads(&goes_on).await;
    program.completes(&goes_on, card).await;
    let other = program.waiting().await;
    program.advances(other).await;
    let next = program.claims_next(other).await;
    let (_, others) = program.reads(&next).await;
    program.both.remove().await;

    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["result"]["held"], Value::Null);
    assert_eq!(begins, began(TurnNumber::FIRST.next().next()));
    let (kind, why, _) = ordered(&goes_on);
    assert_eq!((kind, why), (Kind::Build.into(), Occasion::Answered.into()));
    let first = json!(CommentId::numbered(1));
    assert_eq!(settled(&told), [json!("answered"), first.clone()]);
    assert_eq!(comments(&told), [[first, json!(false), json!(ANSWER)]]);
    assert_eq!(settled(&others), [Value::Null, Value::Null]);
    let unspoken = [
        serde_json::to_string(&goes_on).unwrap(),
        serde_json::to_string(&next).unwrap(),
        others.to_string(),
    ];
    for text in unspoken {
        assert!(!text.contains(PRIVATE), "{text}");
    }
}

/// An answering turn whose attempt is lost after its hand-over goes on with the next, which is told what is so of it too: that a hand-over answers the consult while that stands. Where it hands its answer over once more, since it knows of no attempt before it, it is led out as any turn is that has nothing to answer.
///
/// Scenario: a card's build asks an investigation a question, by a consult, and ends. The investigation that the engine begins hands its answer over, by the comment 1; its pool returns the attempt, crashed; and the engine takes that and offers the next, which the pool claims. That one hands its answer over, by the comment 2.
///
/// Expected behavior:
/// - the turn goes on with its attempt 2, whose order is for the consult and is opened by the sentence of the first's;
/// - its hand-over is 409 `already_settled`, for the reason `no_consult_stands`, with the fix that sends it to its card and to a comment;
/// - the card holds the comment 1 alone.
#[tokio::test]
async fn an_attempt_after_a_hand_over_is_told_what_is_so_of_it() {
    let (mut program, _, card, build) = claimed().await;
    program.takes(card).await;
    program.consults(&build).await;
    program.completes(&build, card).await;
    let answering = program.claims_next(card).await;
    let second = TurnNumber::FIRST.next();
    let attempt = |attempt| AttemptRef {
        card,
        turn: second,
        attempt,
    };
    let (first, next) = (AttemptNumber::FIRST, AttemptNumber::FIRST.next());

    let (status, answer) = program.hands_over(&answering, 1).await;
    program.returns(attempt(first), ReturnedLoss::Crashed).await;
    program.takes(card).await;
    let goes_on = program.advances(card).await;
    let again = program.claims_next(card).await;
    let refused = program.hands_over(&again, 2).await;
    let held = program.both.read(card).await.comments.len();
    program.both.remove().await;

    assert_eq!(status, 200, "{answer}");
    assert_eq!(goes_on, Advanced::Turned(Turned::Offered(attempt(next))));
    let opened = (
        Kind::Investigate.into(),
        Occasion::Consulted.into(),
        ASKED.to_owned(),
    );
    assert_eq!([&answering, &again].map(ordered), [opened.clone(), opened]);
    assert_eq!(
        refusal(&refused),
        (409, "already_settled", "no_consult_stands")
    );
    assert_eq!(refused.1["fix"], NOTHING_TO_ANSWER);
    assert_eq!(held, 1);
}
