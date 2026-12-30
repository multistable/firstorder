// SPDX-License-Identifier: Apache-2.0
//! The bodies of an attempt's arrivals against `contracts/attempt-arrivals.json`: each is written as its definition says and reads back from that text as it was; an arrival's kind says which body is read; one that a newer program wrote is read, with a loss or an ending that no program here knows kept as it came; and one that lacks what its type needs is refused. And the one sum of what an arrival tells, which reads a kind with its body, and writes each body.

use std::fmt::Debug;

use firstorder_wire::flow::{
    Arrived, AttemptArrival, AttemptNumber, AttemptRef, ClaimedArrival, EndedArrival, Ending,
    GoneArrival, Loss, ReturnArrival, StartedArrival, TurnNumber,
};
use firstorder_wire::landing::DeliveryArrival;
use firstorder_wire::{Open, Sample};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::contracts::{ATTEMPT_ARRIVALS, admits, definition, schema};

/// The first card of the samples, as its id is written.
const CARD: &str = "00000000-0000-0000-0000-000000000001";

/// Answers whether `T` refuses `body`.
fn refused<T: DeserializeOwned>(body: Value) -> bool {
    serde_json::from_value::<T>(body).is_err()
}

/// Returns each sample of `T` as the text that an arrival holds, with whether the definition `name` admits it, and whether the text reads back as the sample.
fn kept<T>(name: &str) -> Vec<(String, bool, bool)>
where
    T: Sample + Serialize + DeserializeOwned + PartialEq + Debug,
{
    let defined = definition(&schema(ATTEMPT_ARRIVALS), name);
    T::samples()
        .iter()
        .map(|sample| {
            let body = serde_json::to_string(sample).unwrap();
            let admitted = admits(&defined, &serde_json::from_str(&body).unwrap());
            let back = serde_json::from_str::<T>(&body).unwrap();
            (body, admitted, back == *sample)
        })
        .collect()
}

/// Asserts that `whole` with any one of its fields left out is not admitted by the definition `name`, and is refused by its type, as `refused` says.
fn check_each_field_is_needed(name: &str, whole: &Value, refused: fn(Value) -> bool) {
    let defined = definition(&schema(ATTEMPT_ARRIVALS), name);
    let fields: Vec<String> = whole.as_object().unwrap().keys().cloned().collect();
    assert!(!fields.is_empty(), "{name}");
    for field in fields {
        let mut part = whole.clone();
        part.as_object_mut().unwrap().remove(&field);

        assert!(!admits(&defined, &part), "{name} without {field}");
        assert!(refused(part), "{name} without {field}");
    }
}

/// The body of each of an attempt's arrivals is written as its definition says, and what an arrival keeps reads back as the type.
///
/// Scenario: each sample of the five bodies is written as the text that an arrival holds, held to the definition of its type, and read back from the text.
///
/// Expected behavior:
/// - each definition admits each of its samples, and each text reads back as the sample;
/// - a claim's names the attempt, the pool and the runner (of a pool);
/// - that of an attempt that was heard to run names the attempt alone;
/// - that of one that has ended names the attempt, how it ended, an ending that a newer program writes among them, what it had spent, and the line (of the log) that its session read through, where it says one;
/// - a gone attempt's names the attempt and what took it, and one that went as its stopping turn asked names no loss;
/// - a return's names the attempt and what took it, a loss that a newer program writes among them.
#[test]
fn the_body_of_each_of_an_attempts_arrivals_reads_back_as_its_type() {
    let attempt = format!(r#""card":"{CARD}","turn":1,"attempt":2"#);
    let whole = |body: String| (body, true, true);

    assert_eq!(
        kept::<ClaimedArrival>("ClaimedArrival"),
        [whole(format!(
            r#"{{{attempt},"pool":"default","runner":"runner-7f9c"}}"#
        ))]
    );
    assert_eq!(
        kept::<StartedArrival>("StartedArrival"),
        [whole(format!("{{{attempt}}}"))]
    );
    assert_eq!(
        kept::<EndedArrival>("EndedArrival"),
        [
            whole(format!(
                r#"{{{attempt},"how":"completed","spend":{{"usd_micros":1250000}},"read_through":3}}"#
            )),
            whole(format!(
                r#"{{{attempt},"how":"newer","spend":{{"usd_micros":0}}}}"#
            )),
        ]
    );
    assert_eq!(
        kept::<GoneArrival>("GoneArrival"),
        [
            whole(format!(r#"{{{attempt},"how":"vanished"}}"#)),
            whole(format!("{{{attempt}}}")),
        ]
    );
    assert_eq!(
        kept::<ReturnArrival>("ReturnArrival"),
        [
            whole(format!(r#"{{{attempt},"how":"crashed"}}"#)),
            whole(format!(r#"{{{attempt},"how":"newer"}}"#)),
        ]
    );
}

/// Returns `sample` as the text of the body that an arrival holds.
fn text(sample: &impl Serialize) -> String {
    serde_json::to_string(sample).unwrap()
}

/// An arrival's kind says which body is read of it, and so what it tells of which attempt.
///
/// Scenario: the first sample of each of the five bodies is read as the body of an arrival of its kind; that of a claim is read as one of the kind `newer`, which no program here knows; and `{}` is read as one of each kind.
///
/// Expected behavior:
/// - each reads as what its kind tells, with its body whole, and names the attempt 2 of the turn 1 of the card;
/// - of the kind that is not known, nothing is read, and that is no fault;
/// - `{}` reads as no kind's body.
#[test]
fn an_arrivals_kind_says_which_body_is_read_of_it() {
    let (claimed, started) = (ClaimedArrival::samples(), StartedArrival::samples());
    let (ended, gone) = (EndedArrival::samples(), GoneArrival::samples());
    let returned = ReturnArrival::samples();
    let attempt = AttemptRef {
        card: CARD.parse().unwrap(),
        turn: TurnNumber::FIRST,
        attempt: AttemptNumber::FIRST.next(),
    };

    for (kind, body, told) in [
        (
            "claimed",
            text(&claimed[0]),
            AttemptArrival::Claimed(claimed[0].clone()),
        ),
        (
            "started",
            text(&started[0]),
            AttemptArrival::Started(started[0]),
        ),
        (
            "ended",
            text(&ended[0]),
            AttemptArrival::Ended(ended[0].clone()),
        ),
        (
            "gone",
            text(&gone[0]),
            AttemptArrival::Gone(gone[0].clone()),
        ),
        (
            "return",
            text(&returned[0]),
            AttemptArrival::Return(returned[0].clone()),
        ),
    ] {
        let read = AttemptArrival::read(kind, &body).unwrap();

        assert_eq!(
            read.as_ref().map(AttemptArrival::attempt_ref),
            Some(attempt)
        );
        assert_eq!(read, Some(told), "{kind}");
        assert!(AttemptArrival::read(kind, "{}").is_err(), "{kind}");
    }
    let unknown = AttemptArrival::read("newer", &text(&claimed[0])).unwrap();
    assert_eq!(unknown, None);
}

/// What an arrival tells writes its body, which its kind reads back as it was: an attempt's and a delivery's (of the forge) alike.
///
/// Scenario: each sample of what an arrival tells, two of an attempt that has ended, two of one that is gone, two of a return and one of each other kind, writes its body, which is read as one of its kind; the delivery's body is read as one of the kind `gone`; and `{}` is read as one of the kind `delivery`, and as one of the kind `newer`, which no program here knows.
///
/// Expected behavior:
/// - each reads back as it was;
/// - the delivery's body names its event and holds the forge's body, and reads as nothing of an attempt;
/// - `{}` is no delivery's body, and of the kind that is not known nothing is read, which is no fault.
#[test]
fn what_an_arrival_tells_writes_the_body_that_its_kind_reads() {
    let told = Arrived::samples();
    let kinds = [
        "claimed", "started", "ended", "ended", "gone", "gone", "return", "return", "delivery",
    ];
    let delivery = Arrived::Delivery(DeliveryArrival::samples().remove(0));

    assert_eq!(told.len(), kinds.len());
    for (arrived, kind) in told.iter().zip(kinds) {
        let read = Arrived::read(kind, &arrived.body()).unwrap();

        assert_eq!(read.as_ref(), Some(arrived));
    }
    assert_eq!(
        delivery.body(),
        r#"{"event":"pull_request","body":"{\"action\":\"opened\"}"}"#
    );
    assert!(Arrived::read("gone", &delivery.body()).is_err());
    assert!(Arrived::read("delivery", "{}").is_err());
    assert_eq!(Arrived::read("newer", "{}").unwrap(), None);
}

/// A body that a newer program wrote is read, and a loss or an ending that this program does not know is kept as it came: never as another, nor as none.
///
/// Scenario: a body of each of the five types gains a field that this program does not know; the two that say a loss say `evicted`, and the one that says an ending says `exhausted`, which are none that it knows. Each is held to its definition and read, and the three are written again.
///
/// Expected behavior:
/// - each definition admits its body, and each reads;
/// - the claim and the start read as their samples, which have no such field;
/// - each loss reads as unknown, `evicted`, and is written again as `evicted`; and so the ending, as `exhausted`.
#[test]
fn a_newer_programs_body_is_read_and_its_loss_is_kept_as_it_came() {
    let root = schema(ATTEMPT_ARRIVALS);
    let mut claimed = serde_json::to_value(&ClaimedArrival::samples()[0]).unwrap();
    claimed["later"] = json!({"a": 1});
    let lost = json!({"card": CARD, "turn": 1, "attempt": 2, "how": "evicted", "later": {"a": 1}});
    let evicted: Open<Loss> = Open::Unknown("evicted".into());

    assert!(admits(&definition(&root, "ClaimedArrival"), &claimed));
    assert!(admits(&definition(&root, "GoneArrival"), &lost));
    assert!(admits(&definition(&root, "ReturnArrival"), &lost));
    assert_eq!(
        serde_json::from_value::<ClaimedArrival>(claimed).unwrap(),
        ClaimedArrival::samples()[0]
    );
    let gone: GoneArrival = serde_json::from_value(lost.clone()).unwrap();
    let returned: ReturnArrival = serde_json::from_value(lost).unwrap();
    assert_eq!(gone.how, Some(evicted.clone()));
    assert_eq!(returned.how, evicted);
    assert_eq!(serde_json::to_value(&gone).unwrap()["how"], "evicted");
    assert_eq!(serde_json::to_value(&returned).unwrap()["how"], "evicted");
    let started = json!({"card": CARD, "turn": 1, "attempt": 2, "later": {"a": 1}});
    let mut ended = started.clone();
    ended["how"] = json!("exhausted");
    ended["spend"] = json!({"usd_micros": 5});
    let exhausted: Open<Ending> = Open::Unknown("exhausted".into());
    assert!(admits(&definition(&root, "StartedArrival"), &started));
    assert!(admits(&definition(&root, "EndedArrival"), &ended));
    assert_eq!(
        serde_json::from_value::<StartedArrival>(started).unwrap(),
        StartedArrival::samples()[0]
    );
    let ended: EndedArrival = serde_json::from_value(ended).unwrap();
    assert_eq!(ended.how, exhausted);
    assert_eq!(serde_json::to_value(&ended).unwrap()["how"], "exhausted");
}

/// A body that lacks what its type needs is refused, so that no attempt, no claimant, no return's loss, no ending and no spend is ever guessed at.
///
/// Scenario: a claim's body, that of an attempt that was heard to run, that of one that has ended and names no line (of the log), a return's, and a gone attempt's that names no loss each have each of their fields left out in turn, and are held to their definition and read.
///
/// Expected behavior:
/// - neither the definition nor the type takes any of them: each needs its card, its turn and its attempt, a claim's its pool and its runner (of a pool) too, a return's its loss, and an ended attempt's how it ended and what it had spent.
#[test]
fn a_body_that_lacks_what_its_type_needs_is_refused() {
    let attempt = json!({"card": CARD, "turn": 1, "attempt": 2});
    let mut claimed = attempt.clone();
    claimed["pool"] = json!("default");
    claimed["runner"] = json!("runner-7f9c");
    let mut returned = attempt.clone();
    returned["how"] = json!("crashed");
    let mut ended = attempt.clone();
    ended["how"] = json!("completed");
    ended["spend"] = json!({"usd_micros": 5});

    check_each_field_is_needed("ClaimedArrival", &claimed, refused::<ClaimedArrival>);
    check_each_field_is_needed("StartedArrival", &attempt, refused::<StartedArrival>);
    check_each_field_is_needed("EndedArrival", &ended, refused::<EndedArrival>);
    check_each_field_is_needed("GoneArrival", &attempt, refused::<GoneArrival>);
    check_each_field_is_needed("ReturnArrival", &returned, refused::<ReturnArrival>);
}
