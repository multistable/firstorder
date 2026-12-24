// SPDX-License-Identifier: Apache-2.0
//! A client's write of an object: its body as it is read, and how it is judged against the object as held.
//!
//! A body may be what a read answered, edited: the fields that are the server's own are taken and dropped, so that a read, an edit and a write work for any client. Any other field that the write does not know is refused `invalid`, at its path, so that a misspelt field never passes as no field. Whether the write may go ahead is judged before anything is written: `already_exists` where it would make an object that is there, `managed_elsewhere` where another manager manages it, and `stale` where it was read at another etag.

use schemars::generate::SchemaSettings;
use schemars::{JsonSchema, Schema};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::object::{Etag, Id, ManagedBy, Object};
use crate::policy::Location;
use crate::{Code, Refusal};

/// The fields of an object that are the server's own: a write may carry them, and they are dropped.
const SERVERS: [&str; 4] = ["etag", "generation", "defaults", "status"];

/// A client's write of an object, as its body is read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Write<S> {
    /// What the client wrote of the object: its spec, whole.
    pub spec: S,
    /// The manager that the write hands the object to. Absent where it names none.
    pub managed_by: Option<ManagedBy>,
}

/// What a write expects of the object as held, as a command (to the board) expects a card's revision: its expect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expect {
    /// That no object of its id is held: a write that makes one.
    Absent,
    /// That the object is held at this etag, which the client read: a write that replaces one.
    At(Etag),
}

/// One thing wrong with a write: where, and what.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Problem {
    /// Where it is, as a JSON pointer from the top of the body, as RFC 6901 writes one: `/spec/prefix` is the spec's prefix, and the empty pointer the body as a whole.
    pub path: String,
    /// What is wrong, in a sentence.
    pub message: String,
}

/// The `details` of a refusal whose code is `invalid`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Problems {
    /// The write's problems, at least one: those of the body's top in the order of its fields, then those of its spec in the order of the spec's.
    #[schemars(length(min = 1))]
    pub problems: Vec<Problem>,
}

impl<S: DeserializeOwned + JsonSchema> Write<S> {
    /// Reads the body of a write to the object whose address names `address`. A body with no spec writes an empty one, so that an object is made from its id alone.
    ///
    /// # Errors
    ///
    /// Refuses the body `invalid`, with each of its problems in `details`: a body that is not an object; an `id` that is not the address's; a `managed_by` that does not read; a field at the top, or of the spec, that the write does not know; and a value of the spec that does not read.
    pub fn read(address: &Id, body: &Value) -> Result<Self, Box<Refusal>> {
        let Some(fields) = body.as_object() else {
            return Err(Box::new(invalid(&[problem(
                &[],
                "A write is a JSON object.",
            )])));
        };
        let mut problems = Vec::new();
        let mut managed_by = None;
        let empty = Value::Object(Map::new());
        let mut spec = &empty;
        for (name, value) in fields {
            match name.as_str() {
                "id" => {
                    if value.as_str() != Some(address.as_str()) {
                        problems.push(problem(
                            &["id"],
                            &format!("The id is the address's, `{}`, where the write gives one.", address.as_str()),
                        ));
                    }
                }
                "spec" => spec = value,
                "managed_by" => match serde_json::from_value(value.clone()) {
                    Ok(manager) => managed_by = Some(manager),
                    Err(error) => problems.push(problem(&["managed_by"], &unread(&error))),
                },
                server if SERVERS.contains(&server) => {}
                _ => problems.push(problem(
                    &[name],
                    "No field of a write has this name: it holds `spec`, and may hold `id` and `managed_by`.",
                )),
            }
        }
        match spec_of::<S>(spec, &mut problems) {
            Some(spec) if problems.is_empty() => Ok(Self { spec, managed_by }),
            Some(_) | None => Err(Box::new(invalid(&problems))),
        }
    }
}

/// Returns the spec that `spec` holds, adding to `problems` each field of it that `S` does not know, and each value that does not read; none where there is one.
fn spec_of<S: DeserializeOwned + JsonSchema>(
    spec: &Value,
    problems: &mut Vec<Problem>,
) -> Option<S> {
    let Some(fields) = spec.as_object() else {
        problems.push(problem(&["spec"], "A spec is a JSON object."));
        return None;
    };
    let known = fields_of::<S>();
    let before = problems.len();
    for (name, value) in fields {
        if !known.contains(name) {
            problems.push(problem(
                &["spec", name],
                "No field of this spec has this name.",
            ));
            continue;
        }
        // Every field that a spec reads alone, as it stands with no other, is told apart this way: the shape's own reading says no path.
        let alone = Value::Object(Map::from_iter([(name.clone(), value.clone())]));
        if let Err(error) = serde_json::from_value::<S>(alone) {
            problems.push(problem(&["spec", name], &unread(&error)));
        }
    }
    if problems.len() > before {
        return None;
    }
    serde_json::from_value(spec.clone())
        .map_err(|error| problems.push(problem(&["spec"], &unread(&error))))
        .ok()
}

/// Returns the names of the fields of `S`, as its schema states them.
fn fields_of<S: JsonSchema>() -> Vec<String> {
    let schema: Schema = SchemaSettings::draft2020_12()
        .for_deserialize()
        .into_generator()
        .into_root_schema_for::<S>();
    schema
        .get("properties")
        .and_then(Value::as_object)
        .map_or_else(Vec::new, |properties| properties.keys().cloned().collect())
}

/// Returns the sentence that says why a value does not read, from what its reading said.
fn unread(error: &serde_json::Error) -> String {
    let said = error.to_string();
    if said.ends_with('.') {
        said
    } else {
        format!("The value does not read: {said}.")
    }
}

/// Returns the problem that `message` says at the value that `steps` lead to from the top of the body.
fn problem(steps: &[&str], message: &str) -> Problem {
    let path = match Location::value(steps) {
        Location::Value { pointer } => pointer,
        Location::Whole | Location::Text { line: _, column: _ } => String::new(),
    };
    Problem {
        path,
        message: message.to_owned(),
    }
}

/// Returns the refusal `invalid` that says each of `problems`: its message the first, for a person, and its `details` all of them, for a program.
fn invalid(problems: &[Problem]) -> Refusal {
    let message = match problems.split_first() {
        None => "The write does not hold.".to_owned(),
        Some((first, [])) => format!("The write has a problem{}: {}", at(first), first.message),
        Some((first, _)) => format!(
            "The write has {} problems, each in `details`; the first is{}: {}",
            problems.len(),
            at(first),
            first.message
        ),
    };
    let details = Problems {
        problems: problems.to_vec(),
    };
    Refusal::new(Code::Invalid, &message).with_details(object(&details))
}

/// Returns where `problem` is, for a sentence: nothing for the body as a whole.
fn at(problem: &Problem) -> String {
    if problem.path.is_empty() {
        String::new()
    } else {
        format!(" at `{}`", problem.path)
    }
}

/// Judges a write against the object as held under its id, `held`, or none: what the write expects of it, `expect`; who writes, `writer`, a manager or none for a person; and the manager that the write hands it to, `handed`. Returns who manages the object once the write is made: the manager that the write names; else whoever managed it; else the writer, where a manager writes an object that nobody manages.
///
/// # Errors
///
/// Refuses `already_exists` a write that makes an object where one is held; `managed_elsewhere` a write by anyone but the manager of an object that one manages, with that manager in `details`; and `stale` a write that replaces an object that is not held at the etag that it read, or not held at all.
pub fn judged<S>(
    held: Option<&Object<S>>,
    expect: &Expect,
    writer: Option<&ManagedBy>,
    handed: Option<ManagedBy>,
) -> Result<Option<ManagedBy>, Box<Refusal>> {
    let stale = || {
        Box::new(Refusal::new(
            Code::Stale,
            "The object is not at the etag that the write sent: it changed, or is gone, since it was read. Read it again, and write what is still wanted under its etag.",
        ))
    };
    let Some(held) = held else {
        return match expect {
            Expect::Absent => Ok(handed.or_else(|| writer.cloned())),
            Expect::At(_) => Err(stale()),
        };
    };
    let etag = match expect {
        Expect::Absent => {
            return Err(Box::new(Refusal::new(
                Code::AlreadyExists,
                "An object of this id is there already: read it, and replace it under the etag that it carries.",
            )));
        }
        Expect::At(etag) => etag,
    };
    let manager = match &held.managed_by {
        Some(manager) if writer != Some(manager) => {
            return Err(Box::new(
                Refusal::new(
                    Code::ManagedElsewhere,
                "Another manager manages the object, as `details` names it: only that manager writes it, or hands it over.",
                )
                .with_details(object(manager)),
            ));
        }
        Some(_) | None => held.managed_by.clone().or_else(|| writer.cloned()),
    };
    if *etag != held.etag {
        return Err(stale());
    }
    Ok(handed.or(manager))
}

/// Returns `shape` as the object of fields that it is written as.
fn object<T: Serialize>(shape: &T) -> Map<String, Value> {
    // A shape of texts and lists is always written as an object, so the default is never taken.
    serde_json::to_value(shape)
        .ok()
        .and_then(|written| written.as_object().cloned())
        .unwrap_or_default()
}
