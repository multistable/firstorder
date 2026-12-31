// SPDX-License-Identifier: Apache-2.0
//! The contracts of a pool: the work order that a claim hands its runner (of a pool), the four calls that the runner makes, what the turn host of an attempt says and is answered, what the making of a pool takes and answers, and the bodies of the arrivals that the inbox holds of its attempts.

use schemars::JsonSchema;
use serde_json::{Map, Value};

use super::{KEPT, bounded, own_bounded, referred, said, schema};
use crate::board::{CardView, TurnCard};
use crate::flow::{
    Acknowledged, ClaimAnswer, ClaimCall, ClaimedArrival, EndCall, EndedArrival, GoneArrival,
    HandedOrder, RegisterCall, ReportAnswer, ReportCall, RetireCall, ReturnAnswer, ReturnArrival,
    ReturnCall, StartedArrival, WorkOrder,
};
use crate::object::{PoolMade, PoolMake};
use crate::{Answered, Refused};

/// Returns the schema of a work order: every whole number bounded, and each set that may grow kept as the log's are.
pub(super) fn work_order() -> Map<String, Value> {
    let mut root = schema::<WorkOrder>();
    root.values_mut().for_each(bounded);
    said(root, KEPT)
}

/// Returns the definitions of a pool's four calls: what each takes, what it answers, that answer in the envelope that its endpoint writes, named for the call, and a refusal of any of them. No union of them is published, since a call's name is its endpoint.
pub(super) fn runner() -> Map<String, Value> {
    let root = defined(
        "PoolRunner",
        "What a pool's calls take and answer, each a definition named for its type; and, named for each call, the whole answer that its endpoint writes, as `ClaimAnswered`, beside `Refused`, that of a call that was refused.",
        [
            schema::<RegisterCall>(),
            schema::<ClaimCall>(),
            schema::<ClaimAnswer>(),
            schema::<ReturnCall>(),
            schema::<ReturnAnswer>(),
            schema::<RetireCall>(),
            schema::<Acknowledged>(),
            answered::<Acknowledged>("RegisterAnswered"),
            answered::<ClaimAnswer>("ClaimAnswered"),
            answered::<ReturnAnswer>("ReturnAnswered"),
            answered::<Acknowledged>("RetireAnswered"),
            schema::<Refused>(),
        ],
    );
    said(root, KEPT)
}

/// Returns the definitions of what the turn host of an attempt says and is answered: what each endpoint that takes a body takes, what each answers in the envelope that it writes, and a refusal of any of them.
pub(super) fn turn_host() -> Map<String, Value> {
    let root = defined(
        "TurnHost",
        "What the endpoints of a turn host take and answer, each a definition: `ReportCall` and `EndCall`, what `report` and `end` take; and, named for each endpoint, the whole answer that it writes: `CardAnswered`, which holds the card that the turn works on, as `card-view.json` states a card, `OrderAnswered`, which holds the work order of the attempt that the turn host runs, `ReportAnswered` and `EndAnswered`, beside `Refused`, that of a request that was refused.",
        [
            card_answered(),
            answered::<HandedOrder>("OrderAnswered"),
            schema::<ReportCall>(),
            schema::<ReportAnswer>(),
            answered::<ReportAnswer>("ReportAnswered"),
            schema::<EndCall>(),
            schema::<Acknowledged>(),
            answered::<Acknowledged>("EndAnswered"),
            schema::<Refused>(),
        ],
    );
    said(root, KEPT)
}

/// Returns the schema of the whole answer to a turn host that reads its turn's card, the card written as a reference to `card-view.json`, which states it.
fn card_answered() -> Map<String, Value> {
    let mut root = answered::<TurnCard>("CardAnswered");
    own_bounded(&mut root);
    let mut root = said(root, KEPT);
    referred(
        &mut root,
        &super::answered::<CardView>(),
        "card-view.json",
        &["CardView"],
    );
    root
}

/// Returns the definitions of a pool as an object: what its making takes, what it answers, in the envelope that its endpoint writes, and a refusal of it.
pub(super) fn pools() -> Map<String, Value> {
    let root = defined(
        "Pools",
        "What the endpoints of a pool as an object take and answer, each a definition: `PoolMake`, what the making of a pool takes, and `MakeAnswered`, the whole answer that it writes, beside `Refused`, that of a call that was refused.",
        [
            schema::<PoolMake>(),
            answered::<PoolMade>("MakeAnswered"),
            schema::<Refused>(),
        ],
    );
    said(root, KEPT)
}

/// Returns the schema of the envelope of an answer `R`, titled `name`, so that a contract may hold more than one.
pub(super) fn answered<R: JsonSchema>(name: &str) -> Map<String, Value> {
    let mut root = schema::<Answered<R>>();
    root.insert("title".to_owned(), name.into());
    root
}

/// Returns the definitions of the bodies of an attempt's arrivals, each set that may grow kept as the log's are. No union of them is published, since an arrival's kind says which its body is.
pub(super) fn arrivals() -> Map<String, Value> {
    let root = defined(
        "AttemptArrivals",
        "The bodies of an attempt's arrivals in the inbox, each a definition named for its type. The arrival's kind says which it is: `claimed`, `ClaimedArrival`; `started`, `StartedArrival`; `ended`, `EndedArrival`; `gone`, `GoneArrival`; `return`, `ReturnArrival`.",
        [
            schema::<ClaimedArrival>(),
            schema::<StartedArrival>(),
            schema::<EndedArrival>(),
            schema::<GoneArrival>(),
            schema::<ReturnArrival>(),
        ],
    );
    said(root, KEPT)
}

/// Returns a contract titled `title` that `says` what it holds: the definition of each of `shapes`, named for its type, beside every definition that they refer to, every whole number bounded but the envelope's scalar, as [`own_bounded`] says.
pub(super) fn defined<const N: usize>(
    title: &str,
    says: &str,
    shapes: [Map<String, Value>; N],
) -> Map<String, Value> {
    let mut root = Map::new();
    let mut definitions = Map::new();
    for mut shape in shapes {
        if let Some(Value::Object(below)) = shape.shift_remove("$defs") {
            definitions.extend(below);
        }
        if let Some(draft) = shape.shift_remove("$schema") {
            root.insert("$schema".to_owned(), draft);
        }
        if let Some(Value::String(name)) = shape.shift_remove("title") {
            definitions.insert(name, Value::Object(shape));
        }
    }
    root.insert("description".to_owned(), says.into());
    root.insert("title".to_owned(), title.into());
    root.insert("$defs".to_owned(), Value::Object(definitions));
    own_bounded(&mut root);
    root
}
