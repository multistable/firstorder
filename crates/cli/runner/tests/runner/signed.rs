// SPDX-License-Identifier: Apache-2.0
//! What a runner that was given its engine's key starts an attempt from: the very text that the engine signed, once the signature holds, and nothing that the program wrote beside it.

use std::sync::Arc;

use firstorder_runner::testing::{Act, Call, EngineKey, Fault, LauncherInMemory, ProgramOfAPool};
use firstorder_runner::{Orders, Outcome, Runner, Unstarted, WhyUnstarted};
use serde_json::{Map, Value, json};
use wire::Open;
use wire::board::CardId;
use wire::flow::{HandedClaim, ReturnedLoss, SignedOrder, WhyNeverStarted};

use crate::made::{attempt, claim, claim_with, last_time, runner};

/// Returns the key of the tests' engine.
fn engine() -> EngineKey {
    EngineKey::read(&"k".repeat(43)).unwrap()
}

/// Returns [`runner`], which was given the key of [`engine`].
fn keyed() -> Runner {
    Runner {
        orders: Orders::SignedBy(Arc::new(engine())),
        ..runner()
    }
}

/// Returns the text of the work order that `claim` holds.
fn text_of(claim: &HandedClaim) -> String {
    serde_json::to_string(&claim.work_order).unwrap()
}

/// Returns `claim` with `signed` as what its engine signed.
fn with(claim: HandedClaim, signed: SignedOrder) -> HandedClaim {
    HandedClaim {
        signed_order: Some(signed),
        ..claim
    }
}

/// Returns the claim of the card `card`, whose work order is changed by `change`, and is signed so by [`engine`].
fn signed_with(card: u128, change: impl FnOnce(&mut Value)) -> HandedClaim {
    let claim = claim_with(card, change);
    let signed = engine().signs(&text_of(&claim));
    with(claim, signed)
}

/// Returns the claim of the card `card`, whose work order can be used, and is signed by [`engine`].
fn signed(card: u128) -> HandedClaim {
    signed_with(card, |_| {})
}

/// How the attempt of a return was lost, and why it never started.
type Returned = (ReturnedLoss, Option<Open<WhyNeverStarted>>);

/// What a round came to, each return that it made, and what the launcher did.
type Round = (Outcome, Vec<Returned>, Vec<Act>);

/// Returns each return of card 1's attempt that `program` was given, in order, and fails the test where it was given one of another.
fn returns(program: &ProgramOfAPool) -> Vec<Returned> {
    let calls = program.calls().into_iter();
    let returns = calls.filter_map(|call| match call {
        Call::HandBack(call) => {
            assert_eq!(call.card, attempt(1).card);
            Some((call.how, call.why))
        }
        Call::Register(_) | Call::Claim(_) | Call::Retire(_) => None,
    });
    returns.collect()
}

/// Returns the round of [`keyed`], at the last time of every order here, where card 1's attempt is handed out as `odd` beside card 2's, whose order is signed and can be used.
fn beside_a_good_one(odd: HandedClaim) -> Round {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    program.offer(odd);
    program.offer(signed(2));

    let outcome = keyed().round(&program, &launcher, last_time);

    (outcome, returns(&program), launcher.acts())
}

/// Returns the round in which card 1's attempt alone was not started, for `why`, and was returned as never started for `said`.
fn unstarted(why: WhyUnstarted, said: WhyNeverStarted) -> Round {
    let outcome = Outcome {
        unstarted: vec![Unstarted {
            attempt: attempt(1),
            why,
        }],
        ..Outcome::default()
    };
    let returned = (ReturnedLoss::NeverStarted, Some(Open::Known(said)));
    (outcome, vec![returned], vec![Act::Started(signed(2))])
}

/// An attempt is started from the text that its engine signed, however that text is written: the signature is asked of its bytes, and not of what a reader would write of it.
///
/// Scenario: card 1's attempt is handed out with a signed text that writes the order's fields from the last to the first, on lines of their own, with a field that this release does not know, the number `1.50`, which a reader writes as `1.5`.
///
/// Expected behavior:
/// - the attempt is started, from an order whose fields are those of the text, in its order, the one that is not known among them.
#[test]
fn an_attempt_is_started_from_the_text_that_was_signed_however_it_is_written() {
    let mut fields = Map::new();
    fields.insert("later".to_owned(), json!("a number"));
    let order: Map<String, Value> = serde_json::from_str(&text_of(&claim(1))).unwrap();
    fields.extend(order.into_iter().rev());
    let text = serde_json::to_string_pretty(&fields).unwrap();
    let text = text.replace("\"a number\"", "1.50");

    let handed = with(claim(1), engine().signs(&text));
    let (outcome, returns, acts) = beside_a_good_one(handed.clone());

    fields["later"] = json!(1.5);
    let started = HandedClaim {
        work_order: serde_json::from_value(json!(fields)).unwrap(),
        ..handed
    };
    assert_ne!(text_of(&started), text);
    assert_eq!((outcome, returns), (Outcome::default(), Vec::new()));
    let written = acts.iter().map(|act| match act {
        Act::Started(claim) => text_of(claim),
        Act::Removed(attempt) => panic!("{attempt:?}"),
    });
    assert_eq!(
        written.collect::<Vec<_>>(),
        [text_of(&started), text_of(&claim(2))]
    );
    assert_eq!(acts, [Act::Started(started), Act::Started(signed(2))]);
}

/// An order that is not known for the engine's starts nothing and costs its own claim alone: one that is not signed, though it could be used as it stands, and one whose signature does not hold.
///
/// Scenario: card 1's attempt is handed out beside card 2's, each time with a work order that could be used: with none that is signed; with the signature of a text of one byte more, and of one whose turn is another; by another key; by another key under the name of the engine's; and with a signature, and a key's id, that is none.
///
/// Expected behavior:
/// - each time, card 1's attempt is returned as never started, `unsigned` the first time and `wrong_signature` each other, nothing of it is started, and card 2's is.
#[test]
fn an_order_that_the_engine_did_not_sign_starts_nothing() {
    let good = engine().signs(&text_of(&claim(1)));
    let another = EngineKey::read(&"a".repeat(43)).unwrap();
    let theirs = another.signs(&good.text);
    let turned = good.text.replacen(r#""turn":1"#, r#""turn":2"#, 1);
    assert_ne!(turned, good.text);
    let wrong = [
        SignedOrder {
            text: format!("{} ", good.text),
            ..good.clone()
        },
        SignedOrder {
            signature: engine().signs(&turned).signature,
            ..good.clone()
        },
        theirs.clone(),
        SignedOrder {
            key: good.key.clone(),
            ..theirs
        },
        SignedOrder {
            signature: "none".to_owned(),
            ..good.clone()
        },
        SignedOrder {
            key: "none".to_owned(),
            ..good
        },
    ];

    let unsigned = beside_a_good_one(claim(1));
    let refused = wrong.map(|signed| beside_a_good_one(with(claim(1), signed)));

    assert_eq!(
        unsigned,
        unstarted(WhyUnstarted::Unsigned, WhyNeverStarted::Unsigned)
    );
    for round in refused {
        let why = WhyUnstarted::WrongSignature;
        assert_eq!(round, unstarted(why, WhyNeverStarted::WrongSignature));
    }
}

/// An order that the engine signed for another attempt or another pool, or whose last time has passed, starts nothing here, though its signature holds, so that an order of one pool is of no use at another, nor one of yesterday today.
///
/// Scenario: card 1's attempt is handed out beside card 2's, with an order that the engine signed for: another card, another turn and another attempt; a pool of the same id in another organisation; and another pool of the same one. Then with one of the shape 2, and with a text that is empty; and last, alone, with its own a second after its last time.
///
/// Expected behavior:
/// - each time, card 1's attempt is returned as never started, by why, and nothing of it is started; and card 2's is, where it was handed out.
#[test]
fn an_order_that_was_signed_for_elsewhere_or_for_before_starts_nothing() {
    let attempt = || {
        (
            WhyUnstarted::AnotherAttempt,
            WhyNeverStarted::AnotherAttempt,
        )
    };
    let pool = || (WhyUnstarted::AnotherPool, WhyNeverStarted::AnotherPool);
    for (field, value, (why, said)) in [
        ("card", json!(CardId::numbered(9)), attempt()),
        ("turn", json!(2), attempt()),
        ("attempt", json!(2), attempt()),
        ("org", json!("another"), pool()),
        ("pool", json!("another"), pool()),
    ] {
        let round = beside_a_good_one(signed_with(1, |order| order[field] = value));
        assert_eq!(round, unstarted(why, said), "{field}");
    }

    let newer = text_of(&claim_with(1, |order| order["v"] = json!(2)));
    let of_its_shape =
        "A work order of the shape 2 is not one that this program knows: it reads the shape 1.";
    let of_its_text = "EOF while parsing a value at line 1 column 0";
    for (text, why) in [(newer.as_str(), of_its_shape), ("", of_its_text)] {
        let round = beside_a_good_one(with(claim(1), engine().signs(text)));
        let why = WhyUnstarted::Unreadable(why.to_owned());
        assert_eq!(round, unstarted(why, WhyNeverStarted::Unreadable));
    }

    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    program.offer(signed(1));
    let outcome = keyed().round(&program, &launcher, || last_time().plus_seconds(1));
    let (expected, returned, _) = unstarted(WhyUnstarted::TooLate, WhyNeverStarted::TooLate);
    let late = (outcome, returns(&program), launcher.acts());
    assert_eq!(late, (expected, returned, Vec::new()));
}

/// What the program hands beside a signed order is never read: it neither starts anything nor stops what the engine signed.
///
/// Scenario: card 1's attempt is handed out beside card 2's, with an order that the engine signed, and beside it, as the program's own, one that asks for another model and names another pool; and then the other way round, the one that the engine signed being for another pool.
///
/// Expected behavior:
/// - the first time, the attempt is started, from the signed order alone: what the launcher is handed holds nothing of the other;
/// - the second time, it is returned as never started, for another pool.
#[test]
fn what_the_program_writes_beside_a_signed_order_is_never_read() {
    let own = claim(1);
    let forged = claim_with(1, |order| {
        order["runner"]["model"] = json!("another-model");
        order["pool"] = json!("another");
    });
    let beside = with(forged.clone(), engine().signs(&text_of(&own)));
    let swapped = with(own.clone(), engine().signs(&text_of(&forged)));

    let started = beside_a_good_one(beside.clone());
    let refused = beside_a_good_one(swapped);

    let from = HandedClaim {
        work_order: own.work_order,
        ..beside
    };
    let acts = vec![Act::Started(from), Act::Started(signed(2))];
    assert_eq!(started, (Outcome::default(), Vec::new(), acts));
    let why = WhyUnstarted::AnotherPool;
    assert_eq!(refused, unstarted(why, WhyNeverStarted::AnotherPool));
}

/// A runner that checks its orders hands its launcher no word of when a claim was handed out, since nothing signs that; one that was given no key hands on what the claim says.
///
/// Scenario: card 1's attempt, whose order is signed and whose claim says when it was handed out, is offered to the pool of a runner that was given its engine's key, and then to that of one that was given none.
///
/// Expected behavior:
/// - each starts it: the first from the claim without that time, and the second from the claim as it came.
#[test]
fn when_a_claim_was_handed_out_is_handed_on_by_a_runner_with_no_key_alone() {
    let timed = HandedClaim {
        claimed: Some(last_time()),
        ..signed(1)
    };

    let started = [keyed(), runner()].map(|runner| {
        let program = ProgramOfAPool::new(runner.id.clone());
        let launcher = LauncherInMemory::default();
        program.offer(timed.clone());
        let outcome = runner.round(&program, &launcher, last_time);
        (outcome, launcher.acts())
    });

    let whole = |claim| (Outcome::default(), vec![Act::Started(claim)]);
    assert_eq!(started, [whole(signed(1)), whole(timed)]);
}

/// A launcher that could not start an attempt is why its return says that it never started.
///
/// Scenario: card 1's attempt, whose order is signed, is offered to a pool whose launcher cannot start it.
///
/// Expected behavior:
/// - it is returned as never started, for `launcher_failed`, and with none of what the launcher said.
#[test]
fn a_launchers_failure_is_said_by_its_code_alone() {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    launcher.fail_at(vec![Fault::Starting(attempt(1))]);
    program.offer(signed(1));

    let outcome = keyed().round(&program, &launcher, last_time);

    assert_eq!(outcome.unstarted.len(), 1, "{outcome:?}");
    let failed = Some(Open::Known(WhyNeverStarted::LauncherFailed));
    assert_eq!(returns(&program), [(ReturnedLoss::NeverStarted, failed)]);
}
