// SPDX-License-Identifier: Apache-2.0
//! The committed files that are written from the types of this crate.
//!
//! Other languages read these files and never the Rust source, so a committed file that differs from its type would tell them something false. Writing and checking share one answer, [`Generated::stale`]: the example `schemas` writes the files, and the tests ask whether one is stale.

use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde_json::{Map, Value, json};

use crate::access::{OrganisationId, Permission};
use crate::board::{CardView, Command, Committed, Drifted, Receipt, Replayed};
use crate::landing::ForgeAnswers;
use crate::log::Entry;
use crate::open::{KNOWN, by_case, open_inside, open_tagged, open_within};
use crate::policy::{Checked, Problems};
use crate::{CaseAnswers, Description, Envelope, Refusal, Saying, Served};

/// A file that is written from a type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Generated {
    /// Where the file stands, from the repository's root.
    pub path: &'static str,
    /// What it holds, as the type stands now.
    pub text: String,
}

impl Generated {
    /// Returns whether the `committed` text, or none where the file does not exist, is not what the type says now.
    #[must_use]
    pub fn stale(&self, committed: Option<&str>) -> bool {
        committed != Some(self.text.as_str())
    }
}

/// Returns every file that is written from the types of this crate.
#[must_use]
pub fn generated() -> Vec<Generated> {
    vec![
        // Not bounded: these two published a scalar's whole number with no bounds before the pass came, and a bound added now would narrow it.
        Generated {
            path: "contracts/describe.json",
            text: written(said(schema::<Envelope<Description>>(), KEPT)),
        },
        Generated {
            path: "contracts/dev-cases.json",
            text: written(said(schema::<Envelope<CaseAnswers>>(), KEPT)),
        },
        Generated {
            path: "contracts/dev-read.json",
            text: written(found()),
        },
        Generated {
            path: "contracts/events.json",
            text: written(entries()),
        },
        Generated {
            path: "contracts/commands.json",
            text: written(commands()),
        },
        Generated {
            path: "contracts/policy-check.json",
            text: written(checked()),
        },
        Generated {
            path: "contracts/receipt.json",
            text: written(receipt()),
        },
        Generated {
            path: "contracts/serve.json",
            text: written(served()),
        },
        Generated {
            path: "contracts/serve-sayings.json",
            text: written(sayings()),
        },
        Generated {
            path: "contracts/card-view.json",
            text: written(answered::<CardView>()),
        },
        Generated {
            path: "contracts/committed.json",
            text: written(answered::<Committed>()),
        },
        Generated {
            path: "contracts/doctor-replay.json",
            text: written(replayed()),
        },
        Generated {
            path: "contracts/organisation-id.json",
            text: written(schema::<OrganisationId>()),
        },
        Generated {
            path: "contracts/permissions.json",
            text: written(permissions()),
        },
        Generated {
            path: REFUSAL,
            text: format!("{:#}\n", Value::Object(refusal())),
        },
    ]
}

/// The contract of a refusal, which every other contract that holds one refers to.
const REFUSAL: &str = "contracts/refusal.json";

/// The definitions that a contract holds of a refusal, each with what it refers to in [`REFUSAL`]: its own root, and its definitions.
const SHARED: [(&str, &str); 3] = [
    ("Refusal", "refusal.json"),
    ("Code", "refusal.json#/$defs/Code"),
    ("Class", "refusal.json#/$defs/Class"),
];

/// The keywords that a contract may add to its refusal beside the reference: the shape of `details` for one code.
const BESIDE: [&str; 2] = ["if", "then"];

/// Returns the schema of a refusal, with its code and its class, which [`REFUSAL`] holds.
fn refusal() -> Map<String, Value> {
    let mut root = schema::<Refusal>();
    root.values_mut().for_each(bounded);
    said(root, KEPT)
}

/// Writes in `root`'s definitions each of [`SHARED`] as a reference to [`REFUSAL`], keeping beside the refusal's only what [`BESIDE`] names; where one of them is not what `REFUSAL` holds, it leaves all three as they are, so that the contract says no less than it did.
fn shared(root: &mut Map<String, Value>) {
    let held = refusal();
    let definitions = match root.get_mut("$defs") {
        Some(Value::Object(definitions)) => definitions,
        Some(
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_),
        )
        | None => return,
    };
    let own = |name: &str| -> Option<Value> {
        match name {
            "Refusal" => Some(Value::Object(
                held.clone()
                    .into_iter()
                    .filter(|(key, _)| !["$schema", "title", "$defs"].contains(&key.as_str()))
                    .collect(),
            )),
            _ => held.get("$defs").and_then(|inner| inner.get(name)).cloned(),
        }
    };
    let alike = SHARED.iter().all(|&(name, _)| {
        let mut written = definitions.get(name).cloned();
        if let Some(Value::Object(written)) = &mut written {
            written.retain(|key, _| !BESIDE.contains(&key.as_str()));
        }
        written.is_some() && written == own(name)
    });
    if !alike {
        return;
    }
    for (name, target) in SHARED {
        if let Some(Value::Object(definition)) = definitions.get_mut(name) {
            let mut referred = Map::new();
            referred.insert("$ref".to_owned(), target.into());
            referred.extend(
                definition
                    .iter()
                    .filter(|(key, _)| BESIDE.contains(&key.as_str()))
                    .map(|(key, said)| (key.clone(), said.clone())),
            );
            *definition = referred;
        }
    }
}

/// What a reader of what the program writes does with a value of a set that may grow that it does not know.
const KEPT: &str = "A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it.";

/// What the program does with a command that holds a value of a set that it does not know.
const REFUSED: &str =
    "A command that holds a value that the program does not know is refused as invalid.";

/// Returns the schema of an entry of the log, whose event is published as a sum that may grow: its `kind` any text, and its `payload` the definition named for its kind.
fn entries() -> Map<String, Value> {
    let mut root = schema::<Entry>();
    open_tagged(&mut root, "kind", "payload");
    open_within(&mut root, "Target", "form", "locator");
    open_inside(&mut root, "Holder", "who");
    root.values_mut().for_each(bounded);
    said(root, KEPT)
}

/// Returns the definitions of the commands' arguments, each named for its command. No union of them is published, since a command's name is its route.
fn commands() -> Map<String, Value> {
    let mut root = schema::<Command>();
    by_case(&mut root, "command", "args");
    open_within(&mut root, "Target", "form", "locator");
    root.values_mut().for_each(bounded);
    said(root, REFUSED)
}

/// Returns the schema of a receipt, as the store keeps it under a command's key: a sum published closed, a committed command's lines or its refusal.
fn receipt() -> Map<String, Value> {
    let mut root = schema::<Receipt>();
    root.values_mut().for_each(bounded);
    said(root, KEPT)
}

/// Returns the schema of what an endpoint of the cards answers, a result of `R` or a refusal, in the envelope that every command answers: a link's target and a holder published open, as the log's are, and every definition bounded but the envelope's scalar, as `checked` says.
fn answered<R: JsonSchema>() -> Map<String, Value> {
    let mut root = schema::<Envelope<R>>();
    open_within(&mut root, "Target", "form", "locator");
    open_inside(&mut root, "Holder", "who");
    if let Some(Value::Object(definitions)) = root.get_mut("$defs") {
        definitions
            .iter_mut()
            .filter(|(name, _)| name.as_str() != "Scalar")
            .for_each(|(_, definition)| bounded(definition));
    }
    said(root, KEPT)
}

/// Returns the schema of a permission, a set that may grow, and under `x-permissions`, for each known permission, whether it is `personal`, of the `configuration`, and given `by_relation`.
fn permissions() -> Map<String, Value> {
    let mut root = schema::<Permission>();
    let published: Map<String, Value> = Permission::ALL
        .iter()
        .filter_map(|permission| {
            let name = serde_json::to_value(permission).ok()?.as_str()?.to_owned();
            let facts = json!({
                "personal": permission.personal(),
                "configuration": permission.configuration(),
                "by_relation": permission.by_relation(),
            });
            Some((name, facts))
        })
        .collect();
    root.insert("x-permissions".to_owned(), published.into());
    root
}

/// Returns the schema of what `serve` answers. Its envelope holds the same scalar as `describe`'s, left unbounded, as `checked` says; the definitions of what it served are bounded.
fn served() -> Map<String, Value> {
    let mut root = schema::<Envelope<Served>>();
    if let Some(Value::Object(definitions)) = root.get_mut("$defs") {
        for name in ["Served", "PolicyNumber"] {
            definitions.get_mut(name).into_iter().for_each(bounded);
        }
    }
    said(root, KEPT)
}

/// Returns the schema of a line that `serve` says before its answer, a sum that may grow published open at the root: its `said` any text, and each case's other fields the definition named for the case.
fn sayings() -> Map<String, Value> {
    let mut root = schema::<Saying>();
    let cases = root.shift_remove("oneOf").unwrap_or_default();
    if let Value::Object(definitions) = root
        .entry("$defs")
        .or_insert_with(|| Value::Object(Map::new()))
    {
        definitions.insert("Saying".to_owned(), json!({ "oneOf": cases }));
    }
    open_inside(&mut root, "Saying", "said");
    root.insert("$ref".to_owned(), "#/$defs/Saying".into());
    said(root, KEPT)
}

/// Returns the schema of what `dev read` answers, whose failure (of the forge) is published as a sum that may grow: its `why` any text, and each case's other fields the definition named for the case. Its envelope holds the same scalar as `describe`'s, left unbounded, as `checked` says; the definitions of what the forge answered are bounded.
fn found() -> Map<String, Value> {
    let mut root = schema::<Envelope<ForgeAnswers>>();
    open_inside(&mut root, "ForgeFailure", "why");
    if let Some(Value::Object(definitions)) = root.get_mut("$defs") {
        definitions
            .iter_mut()
            .filter(|(name, _)| name.as_str() != "Scalar")
            .for_each(|(_, definition)| bounded(definition));
    }
    said(root, KEPT)
}

/// Returns the schema of what `policy check` answers, with the `details` of its refusal `bad_policy` stated as `Problems`.
///
/// Its envelope holds the same scalar as `describe` and `dev cases`, whose whole number is any 64-bit one and is left unbounded, since its bounds would pass 2^53 − 1; the definitions of the problems are bounded.
fn checked() -> Map<String, Value> {
    let mut root = schema::<Envelope<Checked>>();
    detailed(&mut root, "bad_policy", "Problems", schema::<Problems>());
    let own = root
        .get("$defs")
        .and_then(|definitions| definitions.get("Problem"))
        .cloned();
    open_inside(&mut root, "Problem", "location");
    if let (Some(own), Some(Value::Object(problem))) = (
        own,
        root.get_mut("$defs")
            .and_then(|definitions| definitions.get_mut("Problem")),
    ) {
        beside(problem, &own, "location");
    }
    if let Some(Value::Object(definitions)) = root.get_mut("$defs") {
        definitions
            .iter_mut()
            .filter(|(name, _)| name.as_str() != "Scalar")
            .for_each(|(_, definition)| bounded(definition));
    }
    said(root, KEPT)
}

/// Returns the schema of what `doctor --replay` answers, with the `details` of its refusal `drifted` stated as `Drifted`, and every definition bounded but the envelope's scalar, as `checked` says.
fn replayed() -> Map<String, Value> {
    let mut root = schema::<Envelope<Replayed>>();
    detailed(&mut root, "drifted", "Drifted", schema::<Drifted>());
    if let Some(Value::Object(definitions)) = root.get_mut("$defs") {
        definitions
            .iter_mut()
            .filter(|(name, _)| name.as_str() != "Scalar")
            .for_each(|(_, definition)| bounded(definition));
    }
    said(root, KEPT)
}

/// States in `root`, the schema of an envelope, the `details` of its refusal of `code` as `details`, a definition of its own named `name`, and gives `root` the definitions that `details` refers to.
fn detailed(
    root: &mut Map<String, Value>,
    code: &str,
    name: &str,
    mut details: Map<String, Value>,
) {
    let below = details.shift_remove("$defs");
    details.shift_remove("$schema");
    details.shift_remove("title");
    if let Some(Value::Object(definitions)) = root.get_mut("$defs") {
        if let Some(Value::Object(below)) = below {
            definitions.extend(below);
        }
        definitions.insert(name.to_owned(), Value::Object(details));
        if let Some(Value::Object(refusal)) = definitions.get_mut("Refusal") {
            refusal.insert(
                "if".to_owned(),
                json!({"properties": {"code": {"const": code}}, "required": ["code"]}),
            );
            refusal.insert(
                "then".to_owned(),
                json!({"properties": {"details": {"$ref": format!("#/$defs/{name}")}}, "required": ["details"]}),
            );
        }
    }
}

/// Gives `sum`, a sum opened by [`open_inside`] under the tag `tag`, the fields that every case shares, as `own`, its schema before, held them: each in its place, the tag after the first, and each required as before.
fn beside(sum: &mut Map<String, Value>, own: &Value, tag: &str) {
    let mut fields = Map::new();
    let tagged = sum
        .get("properties")
        .and_then(|properties| properties.get(tag))
        .cloned()
        .unwrap_or_default();
    for (index, (name, field)) in own["properties"]
        .as_object()
        .into_iter()
        .flatten()
        .enumerate()
    {
        fields.insert(name.clone(), field.clone());
        if index == 0 {
            fields.insert(tag.to_owned(), tagged.clone());
        }
    }
    let mut required: Vec<Value> = own["required"].as_array().cloned().unwrap_or_default();
    required.insert(required.len().min(1), Value::from(tag));
    sum.insert("properties".to_owned(), Value::Object(fields));
    sum.insert("required".to_owned(), Value::Array(required));
}

/// Gives each set that may grow in `root`, at any depth, the sentence `unknown`, which says what is done with a value that it does not know, where its own description says nothing of one before its known values, whose sentences may say it of something else. The sentence goes before the known values.
fn said(mut root: Map<String, Value>, unknown: &str) -> Map<String, Value> {
    fn tell(value: &mut Value, unknown: &str) {
        match value {
            Value::Object(object) => {
                if object.contains_key("x-known-values") {
                    let own = object.get("description").and_then(Value::as_str);
                    let before =
                        own.map(|own| own.split_once(KNOWN).map_or(own, |(before, _)| before));
                    if !before.is_some_and(|before| before.contains("does not know")) {
                        let sentence = own.map_or_else(
                            || unknown.to_owned(),
                            |own| match own.split_once(KNOWN) {
                                Some((before, known)) => {
                                    format!("{before}{unknown} {KNOWN}{known}")
                                }
                                None => format!("{own} {unknown}"),
                            },
                        );
                        object.insert("description".to_owned(), sentence.into());
                    }
                }
                object.values_mut().for_each(|inner| tell(inner, unknown));
            }
            Value::Array(values) => values.iter_mut().for_each(|inner| tell(inner, unknown)),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }
    root.values_mut().for_each(|value| tell(value, unknown));
    root
}

/// Returns the JSON Schema of `T` as it is written, of the 2020-12 draft.
fn schema<T: JsonSchema>() -> Map<String, Value> {
    let mut root = SchemaSettings::draft2020_12()
        .for_serialize()
        .into_generator()
        .into_root_schema_for::<T>()
        .to_value();
    absent(&mut root);
    match root {
        Value::Object(root) => root,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => {
            Map::new()
        }
    }
}

/// Gives each whole number of `value`, at any depth, the bounds of what its type reads, where the schema leaves one out: an unsigned number's least is 0, a `NonZero` one's is 1 already, and each one's greatest is its width's.
///
/// The contracts of the board are written through it. `describe` and `dev cases` are not: their one whole number, a scalar's `int64`, was published unbounded, and a bound added now would narrow it, which a published shape never does. `dev read`, `policy check`, `serve` and `doctor --replay` keep the same scalar's unbounded, and bound their own definitions.
fn bounded(value: &mut Value) {
    match value {
        Value::Object(object) => {
            if let Some((least, greatest)) =
                object.get("format").and_then(Value::as_str).and_then(width)
            {
                let least = object.shift_remove("minimum").unwrap_or(least);
                let greatest = object.shift_remove("maximum").unwrap_or(greatest);
                let mut ordered = Map::new();
                for (name, field) in std::mem::take(object) {
                    let format = name == "format";
                    ordered.insert(name, field);
                    if format {
                        ordered.insert("minimum".to_owned(), least.clone());
                        ordered.insert("maximum".to_owned(), greatest.clone());
                    }
                }
                *object = ordered;
            }
            object.values_mut().for_each(bounded);
        }
        Value::Array(values) => values.iter_mut().for_each(bounded),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// Returns the least and the greatest whole number of `format`, as the schema names a Rust integer's type; none for a format of another sort.
fn width(format: &str) -> Option<(Value, Value)> {
    let bounds = match format {
        "uint8" => (0.into(), u8::MAX.into()),
        "uint16" => (0.into(), u16::MAX.into()),
        "uint32" => (0.into(), u32::MAX.into()),
        "uint64" => (0.into(), u64::MAX.into()),
        "int8" => (i8::MIN.into(), i8::MAX.into()),
        "int16" => (i16::MIN.into(), i16::MAX.into()),
        "int32" => (i32::MIN.into(), i32::MAX.into()),
        "int64" => (i64::MIN.into(), i64::MAX.into()),
        _ => return None,
    };
    Some(bounds)
}

/// Returns the text of a file that holds `schema`, its refusal written as a reference to [`REFUSAL`], as [`shared`] says.
fn written(mut schema: Map<String, Value>) -> String {
    shared(&mut schema);
    format!("{:#}\n", Value::Object(schema))
}

/// Gives each field of `value` that a shape may leave out the schema of its value alone, without null.
///
/// This crate leaves out a field that has no value, and never writes it as null, so an optional field's null is no value that a reader meets. A field that the schema requires keeps whatever its type says.
fn absent(value: &mut Value) {
    match value {
        Value::Object(object) => {
            let required = object
                .get("required")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            if let Some(Value::Object(properties)) = object.get_mut("properties") {
                for (name, property) in properties.iter_mut() {
                    if !required.iter().any(|field| field == name.as_str()) {
                        without_null(property);
                    }
                }
            }
            for inner in object.values_mut() {
                absent(inner);
            }
        }
        Value::Array(values) => {
            for inner in values {
                absent(inner);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// Takes null out of what the schema `property` admits: from a choice between a schema and null, and from a list of types.
fn without_null(property: &mut Value) {
    let Some(schema) = property.as_object_mut() else {
        return;
    };
    let null = json!({ "type": "null" });
    if let Some(Value::Array(cases)) = schema.get("anyOf")
        && cases.len() == 2
        && cases.contains(&null)
        && let Some(Value::Object(kept)) = cases.iter().find(|case| **case != null).cloned()
    {
        schema.remove("anyOf");
        let mut merged = kept;
        merged.append(schema);
        *schema = merged;
    }
    if let Some(Value::Array(types)) = schema.get_mut("type") {
        types.retain(|kind| kind != "null");
        if let [only] = types.as_slice() {
            let only = only.clone();
            schema.insert("type".to_owned(), only);
        }
    }
}
