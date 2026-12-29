// SPDX-License-Identifier: Apache-2.0
//! The bodies of an attempt's arrivals against `contracts/attempt-arrivals.json`: each is written as its definition says and reads back from that text as it was; one that a newer program wrote is read, with a loss that no program here knows kept as it came; and one that lacks what its type needs is refused.

use std::fmt::Debug;

use firstorder_wire::flow::{ClaimedArrival, GoneArrival, Loss, ReturnArrival};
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
/// Scenario: each sample of the three bodies is written as the text that an arrival holds, held to the definition of its type, and read back from the text.
///
/// Expected behavior:
/// - each definition admits each of its samples, and each text reads back as the sample;
/// - a claim's names the attempt, the pool and the runner (of a pool);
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

/// A body that a newer program wrote is read, and a loss that this program does not know is kept as it came: never as another loss, nor as none.
///
/// Scenario: a body of each of the three types gains a field that this program does not know, and the two that say a loss say `evicted`, which is none that it knows; each is held to its definition and read, and the two are written again.
///
/// Expected behavior:
/// - each definition admits its body, and each reads;
/// - the claim reads as the sample, which has no such field;
/// - each loss reads as unknown, `evicted`, and is written again as `evicted`.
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
}

/// A body that lacks what its type needs is refused, so that no attempt, no claimant and no return's loss is ever guessed at.
///
/// Scenario: a claim's body, a return's, and a gone attempt's that names no loss each have each of their fields left out in turn, and are held to their definition and read.
///
/// Expected behavior:
/// - neither the definition nor the type takes any of them: each needs its card, its turn and its attempt, a claim's its pool and its runner (of a pool) too, and a return's its loss.
#[test]
fn a_body_that_lacks_what_its_type_needs_is_refused() {
    let attempt = json!({"card": CARD, "turn": 1, "attempt": 2});
    let mut claimed = attempt.clone();
    claimed["pool"] = json!("default");
    claimed["runner"] = json!("runner-7f9c");
    let mut returned = attempt.clone();
    returned["how"] = json!("crashed");

    check_each_field_is_needed("ClaimedArrival", &claimed, refused::<ClaimedArrival>);
    check_each_field_is_needed("GoneArrival", &attempt, refused::<GoneArrival>);
    check_each_field_is_needed("ReturnArrival", &returned, refused::<ReturnArrival>);
}
