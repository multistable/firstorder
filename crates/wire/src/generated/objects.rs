// SPDX-License-Identifier: Apache-2.0
//! The contracts of the configured objects, one for each collection, in each of which the definitions of the object, of a write of it and of what that answers are named for the collection, as `Pool`, `PoolWrite` and `PoolWritten` beside `PoolSpec`.

use schemars::JsonSchema;
use serde_json::{Map, Value};

use super::{Generated, KEPT, answered, pool, said, schema};
use crate::object::{BoardSpec, Object, PoolSpec, RepositorySpec, SettingsSpec, Write, Written};
use crate::policy::Tag;
use crate::{Page, Refused};

/// Returns the files of the configured objects, one for each collection: of one that is read alone, the object in the envelope; and of the boards, the tags and the repositories, which are listed too, and of the pools, which are made and not read, as [`collection`] says.
pub(super) fn objects() -> [Generated; 5] {
    [
        Generated::of(
            "contracts/boards.json",
            collection::<BoardSpec>("Boards", Does::Reads),
        ),
        Generated::of(
            "contracts/settings.json",
            named(answered::<Object<SettingsSpec>>()),
        ),
        Generated::of(
            "contracts/tags.json",
            collection::<Tag>("Tags", Does::Reads),
        ),
        Generated::of(
            "contracts/repositories.json",
            collection::<RepositorySpec>("Repositories", Does::Reads),
        ),
        Generated::of(
            "contracts/pools.json",
            collection::<PoolSpec>("Pools", Does::Writes),
        ),
    ]
}

/// What the endpoints of a collection do with its objects, which says the shapes that its contract holds.
#[derive(Clone, Copy)]
enum Does {
    /// They list them, and read one.
    Reads,
    /// They write one.
    Writes,
}

/// Returns the contract, titled `title`, of a collection of objects of the spec `S`, whose endpoints do what `does` says: what each takes, where it takes a body; the whole answer that each writes, named for what it did; and a refusal of any. No union of them is published, since an answer's endpoint says which it is.
fn collection<S: JsonSchema>(title: &str, does: Does) -> Map<String, Value> {
    let (says, shapes) = match does {
        Does::Reads => (
            "What the reads of the collection answer: `ListAnswered`, a page of its objects; `ReadAnswered`, one of them; and `Refused`, where either was refused.",
            [
                pool::answered::<Page<Object<S>>>("ListAnswered"),
                pool::answered::<Object<S>>("ReadAnswered"),
            ],
        ),
        Does::Writes => (
            "What a write of an object of the collection takes and answers: the write, the one definition whose name ends in `Write`; `WriteAnswered`, the object as it leaves it, with its token where it gave one; and `Refused`, where it was refused.",
            [
                schema::<Write<S>>(),
                pool::answered::<Written<S>>("WriteAnswered"),
            ],
        ),
    };
    let shapes = shapes.into_iter().chain([schema::<Refused>()]);
    said(named(pool::defined(title, says, shapes)), KEPT)
}

/// How a reference to a definition of its own contract begins.
const DEFINITIONS: &str = "#/$defs/";

/// Returns `root` with its definitions of an object, of a write of it and of what that answers named for their collection: the object as its spec is named, without the ending `Spec`, and the two by that name before their own. So no two contracts hold two objects under one name, and a language that reads one keeps its own `Object`. A `root` that defines no object, or one whose spec is named otherwise, is returned as it is, and the test of the contracts' marks finds it.
fn named(mut root: Map<String, Value>) -> Map<String, Value> {
    let name = root
        .get("$defs")
        .and_then(|definitions| definitions.pointer("/Object/properties/spec/$ref"))
        .and_then(Value::as_str)
        .and_then(|reference| reference.strip_prefix(DEFINITIONS)?.strip_suffix("Spec"))
        .map(str::to_owned);
    let Some(name) = name else {
        return root;
    };
    let own = |definition: &str| match definition {
        "Object" => name.clone(),
        "Write" | "Written" => format!("{name}{definition}"),
        _ => definition.to_owned(),
    };
    if let Some(Value::Object(definitions)) = root.get_mut("$defs") {
        *definitions = std::mem::take(definitions)
            .into_iter()
            .map(|(key, definition)| (own(&key), definition))
            .collect();
    }
    root.values_mut().for_each(|value| refer(value, &own));
    root
}

/// Names each definition that a reference in `value` names, at any depth, as `own` returns it.
fn refer(value: &mut Value, own: &impl Fn(&str) -> String) {
    match value {
        Value::Object(fields) => {
            for (key, field) in fields {
                let named = field
                    .as_str()
                    .filter(|_| key == "$ref")
                    .and_then(|reference| reference.strip_prefix(DEFINITIONS))
                    .map(|definition| format!("{DEFINITIONS}{}", own(definition)));
                match named {
                    Some(named) => *field = named.into(),
                    None => refer(field, own),
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|item| refer(item, own)),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}
