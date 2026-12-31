// SPDX-License-Identifier: Apache-2.0
//! A pool as an object, against `contracts/pools.json`: its slots, stated or from the program; what the making of one takes and refuses; and its token, which stands beside the object and is printed by nothing.

use firstorder_wire::Sample;
use firstorder_wire::object::{Object, PoolSlots, PoolSpec, Write, Written};
use serde_json::{Value, json};

use crate::contracts::{POOLS, admits, definition, schema};

/// A pool whose maker states no slots runs one turn of each kind of session, and the object says so beside the spec; stated slots are in force as they are.
///
/// Scenario: an empty spec is put in force; then one that states one build and one investigation, the program's own number, one that states three builds and no investigation, and one that states none of either.
///
/// Expected behavior:
/// - the first has one slot of each kind, and its one default is `slots`, from `binary`, with that value;
/// - the other three have the slots that they state, and no default.
#[test]
fn a_pool_that_states_no_slots_has_one_of_each_kind() {
    let slots = |build, investigate| PoolSlots { build, investigate };

    let (taken, defaults) = PoolSpec::default().in_force();

    assert_eq!(taken, slots(1, 1));
    assert_eq!(
        serde_json::to_value(defaults).unwrap(),
        json!({"slots": {"value": {"build": 1, "investigate": 1}, "from": "binary"}})
    );
    for stated in [slots(1, 1), slots(3, 0), slots(0, 0)] {
        let (taken, defaults) = PoolSpec {
            slots: Some(stated),
        }
        .in_force();
        assert_eq!(taken, stated);
        assert!(defaults.is_empty(), "{defaults:?}");
    }
}

/// The making of a pool reads what the contract says that it takes, and the object that an answer held with it, and refuses the rest at the field that is wrong.
///
/// Scenario: the bodies of a making at the address `main` are read: an empty one, each sample, and the whole object of a sample's answer; then one that names a manager, one whose id is another's, one whose slots leave a kind out, one with a kind that no pool has, one with a slot that is no number, one with a field that the spec has not, and one that puts a token in the spec.
///
/// Expected behavior:
/// - each of the first is admitted by the contract and read, with the slots that it states;
/// - each of the rest is refused `invalid` with one problem, at the pointer of the field that is wrong.
#[test]
fn the_making_of_a_pool_is_refused_at_the_field_that_is_wrong() {
    let main = "main".parse().unwrap();
    let contract = definition(&schema(POOLS), "PoolWrite");
    let stated = json!({"slots": {"build": 3, "investigate": 0}});
    let answered = serde_json::to_value(&Object::<PoolSpec>::samples()[1]).unwrap();
    let mut good: Vec<Value> = Write::<PoolSpec>::samples()
        .iter()
        .map(|write| serde_json::to_value(write).unwrap())
        .collect();
    good.extend([json!({}), answered]);

    for body in &good {
        let Write { spec } = Write::<PoolSpec>::read(&main, body).unwrap();
        assert!(admits(&contract, body), "{body}");
        let spec = serde_json::to_value(spec).unwrap();
        let written = body.get("spec").cloned().unwrap_or(json!({}));
        assert!(spec == written && (spec == json!({}) || spec == stated));
    }
    for (body, pointer) in [
        (
            json!({"managed_by": {"manager": "files", "id": "ops"}}),
            "/managed_by",
        ),
        (json!({"id": "other"}), "/id"),
        (json!({"spec": {"slots": {"build": 1}}}), "/spec/slots"),
        (
            json!({"spec": {"slots": {"build": 1, "investigate": 1, "deploy": 1}}}),
            "/spec/slots",
        ),
        (
            json!({"spec": {"slots": {"build": "one", "investigate": 1}}}),
            "/spec/slots",
        ),
        (json!({"spec": {"proof": "issued"}}), "/spec/proof"),
        (json!({"spec": {"token": "fo_pool_acme_1"}}), "/spec/token"),
    ] {
        let refused = Write::<PoolSpec>::read(&main, &body).unwrap_err();
        let refused = serde_json::to_value(refused).unwrap();
        assert_eq!(refused["code"], "invalid", "{refused}");
        let problems = refused["details"]["problems"].as_array().unwrap();
        let pointers: Vec<&Value> = problems.iter().map(|problem| &problem["pointer"]).collect();
        assert_eq!(pointers, [pointer], "{refused}");
    }
}

/// Whatever is wrong with the making of a pool is said in one refusal, each at its place, a manager that it names among it, so that its maker mends the whole at once.
///
/// Scenario: a making at the address `main` names a manager, an id that is another's, and in its spec one kind of slot alone and a field that the spec has not; then one names a manager that does not read, and a spec that is no object.
///
/// Expected behavior:
/// - the first is refused `invalid` at each of the four places, and at the manager in the words that no request says which manager it comes from;
/// - the second is refused at its two places, at the manager once, in the same words.
#[test]
fn each_fault_of_a_making_is_told_at_once_a_manager_among_them() {
    let faults = |body: &Value| -> Value {
        let refused = Write::<PoolSpec>::read(&"main".parse().unwrap(), body).unwrap_err();
        let mut refused = serde_json::to_value(refused).unwrap();
        assert_eq!(refused["code"], "invalid", "{refused}");
        let problems = refused["details"]["problems"].take();
        let each = problems.as_array().unwrap().iter();
        each.map(|one| json!([one["pointer"], one["message"]]))
            .collect()
    };
    let unmanaged = json!([
        "/managed_by",
        "No request says yet which manager it comes from, so a write names none.",
    ]);

    let four = faults(&json!({
        "id": "other",
        "managed_by": {"manager": "terraform", "id": "ops"},
        "spec": {"proof": "issued", "slots": {"build": 1}},
    }));
    let two = faults(&json!({"managed_by": "terraform", "spec": "issued"}));

    assert_eq!(
        four,
        json!([
            [
                "/id",
                "The id is the address's, `main`, where the write gives one."
            ],
            unmanaged,
            ["/spec/proof", "No field of this spec has this name."],
            [
                "/spec/slots",
                "The value does not read: missing field `investigate`."
            ],
        ])
    );
    assert_eq!(
        two,
        json!([unmanaged, ["/spec", "A spec is a JSON object."]])
    );
}

/// The making's answer holds the pool as every object is, and the token beside it, which nothing that prints the answer writes.
///
/// Scenario: each sample of the answer is written, checked against the contract and read again; the first is read whole, and printed as a log line would print it.
///
/// Expected behavior:
/// - each is admitted by the contract, and reads as the one that was written;
/// - the first is what this test writes out: the pool's id, its etag, generation 1, an empty spec, its one default, its status, and beside the pool its token;
/// - what is printed holds no token.
#[test]
fn the_answer_holds_the_token_beside_the_pool_and_prints_none() {
    let contract = definition(&schema(POOLS), "PoolWritten");
    let samples = Written::<PoolSpec>::samples();

    for made in &samples {
        let value = serde_json::to_value(made).unwrap();
        assert!(admits(&contract, &value), "{value}");
        let read = serde_json::from_value::<Written<PoolSpec>>(value).unwrap();
        assert_eq!(&read, made);
    }
    let token = samples[0].token.as_ref().unwrap();
    assert_eq!(
        serde_json::to_value(&samples[0]).unwrap(),
        json!({
            "object": {
                "id": "main",
                "etag": "7d41c8",
                "generation": 1,
                "spec": {},
                "defaults": {
                    "slots": {"value": {"build": 1, "investigate": 1}, "from": "binary"},
                },
                "status": {"observed": 1, "conditions": []},
            },
            "token": "a-pool-token",
        })
    );
    let printed = format!("{:?}", samples[0]);
    assert!(!printed.contains(token.as_str()), "{printed}");
    assert!(printed.contains("PoolToken(…)"), "{printed}");
}

/// The answer of a write that gives no token leaves the token out, and never says it as null, so that a reader tells by the field alone whether there is one to keep.
///
/// Scenario: the sample of the pool `main` as a write with no token of its own answers it is written, and checked against the contract; and then so is that text with a token of null.
///
/// Expected behavior:
/// - the answer holds the object, as it is written alone, and nothing beside it;
/// - the contract admits it, and does not admit the null.
#[test]
fn the_answer_of_a_write_that_gives_no_token_holds_none() {
    let contract = definition(&schema(POOLS), "PoolWritten");
    let object = Object::<PoolSpec>::samples().remove(0);
    let alone = serde_json::to_value(&object).unwrap();

    let written = Written {
        object,
        token: None,
    };
    let written = serde_json::to_value(written).unwrap();
    let mut null = written.clone();
    null["token"] = Value::Null;

    assert_eq!(written, json!({"object": alone}));
    assert!(admits(&contract, &written), "{written}");
    assert!(!admits(&contract, &null), "{null}");
}
