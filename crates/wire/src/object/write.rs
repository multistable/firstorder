// SPDX-License-Identifier: Apache-2.0
//! A client's write of an object: its body as it is read, how it is judged against the object as held, and what it is answered.
//!
//! A body may be what a read answered, edited: the fields that are the server's own, which the object's schema says are read-only, are taken and dropped, so that a read, an edit and a write work for any client. A body names no manager, whatever its collection, since no request says yet which manager it comes from: what it would hand over, nobody could write over HTTP again. Any other field that the write does not know is refused `invalid`, at its pointer, so that a misspelt field never passes as no field. Whether the write may go ahead is judged before anything is written: `already_exists` where it would make an object that is there, `managed_elsewhere` where another manager manages it, `stale` where it was read at another etag, and `invalid` where it changes a field of the spec that is fixed when the object is made, which the object's schema says too.

use schemars::generate::SchemaSettings;
use schemars::{JsonSchema, Schema};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::object::{Etag, Id, ManagedBy, Object, PoolToken};
use crate::sample::Sample;
use crate::{Code, Location, Problem, Problems, Refusal};

/// A client's write of an object: its spec. It may hold also what a read of the object answered, whose `id` is then the address's, and whose fields that are the server's own are dropped; but no `managed_by`, since no request says yet which manager it comes from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(transform = spec_left_out)]
pub struct Write<S> {
    /// What the client wrote of the object: its spec, whole. Absent where it leaves every field of it out.
    pub spec: S,
}

/// Says in `schema`, a write's, that its spec may be left out, as [`Write::read`] takes one with none.
fn spec_left_out(schema: &mut Schema) {
    schema.remove("required");
}

/// What a write of an object answers: the object as it now stands and, where the write gave it one, the token by which it proves itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Written<S> {
    /// The object, which never holds its token.
    pub object: Object<S>,
    /// The object's token, shown here once: the program keeps its hash alone, and cannot show it again. Absent where the write gave it none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<PoolToken>,
}

impl<S: Sample> Sample for Write<S> {
    /// Returns the write of each sample of the spec.
    fn samples() -> Vec<Self> {
        let specs = S::samples().into_iter();
        specs.map(|spec| Self { spec }).collect()
    }
}

impl<S> Sample for Written<S>
where
    Object<S>: Sample + Clone,
{
    /// Returns each sample of the object, made with a token, and then written with none.
    fn samples() -> Vec<Self> {
        let token = || PoolToken::new("a-pool-token".to_owned());
        let objects = Object::samples().into_iter();
        objects
            .flat_map(|object: Object<S>| {
                [Some(token()), None].map(|token| Self {
                    object: object.clone(),
                    token,
                })
            })
            .collect()
    }
}

/// What a write expects of the object as held, as a command (to the board) expects a card's revision: its expect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expect {
    /// That no object of its id is held: a write that makes one.
    Absent,
    /// That the object is held at this etag, which the client read: a write that replaces one.
    At(Etag),
}

impl<S: DeserializeOwned + JsonSchema> Write<S> {
    /// Reads the body of a write to the object whose address names `address`. A body with no spec writes an empty one, so that an object is made from its id alone.
    ///
    /// # Errors
    ///
    /// Refuses the body `invalid`, with each of its problems in `details`, as [`Problems::refusal`] says them, each in no file: a body that is not an object, as a whole; and each at its pointer from the top of the body, an `id` that is not the address's, a `managed_by`, whatever it holds, a field at the top, or of the spec, that the write does not know, and a value of the spec that does not read. Those of the body's top come in the order of its fields, then those of its spec in the order of the spec's.
    pub fn read(address: &Id, body: &Value) -> Result<Self, Box<Refusal>> {
        Self::read_and_judge(address, body, |_| Vec::new())
    }

    /// Reads the body of a write as [`Write::read`] does, and has `judge` judge its spec, so that what does not read and what does not hold are said in one refusal. Where a field of the spec does not read, `judge` is given the spec without it.
    ///
    /// # Errors
    ///
    /// Refuses the body `invalid` as [`Write::read`] does, and where `judge` finds a problem, whose problems come after the reading's.
    pub fn read_and_judge(
        address: &Id,
        body: &Value,
        judge: impl FnOnce(&S) -> Vec<Problem>,
    ) -> Result<Self, Box<Refusal>> {
        let Some(fields) = body.as_object() else {
            return Err(invalid(
                &Problem::at(Location::Whole, "A write is a JSON object."),
                &[],
            ));
        };
        let mut problems = Vec::new();
        let servers = read_only::<Object<S>>();
        let empty = Value::Object(Map::new());
        let mut spec = &empty;
        for (name, value) in fields {
            match name.as_str() {
                // Before the fields that a write reads by name, so that the schema alone says which fields are dropped.
                _ if servers.contains(name) => {}
                "id" => {
                    if value.as_str() != Some(address.as_str()) {
                        problems.push(problem(
                            &["id"],
                            &format!(
                                "The id is the address's, `{}`, where the write gives one.",
                                address.as_str()
                            ),
                        ));
                    }
                }
                "spec" => spec = value,
                "managed_by" => problems.push(problem(
                    &["managed_by"],
                    "No request says yet which manager it comes from, so a write names none.",
                )),
                _ => problems.push(problem(
                    &[name],
                    "No field of a write has this name: it holds `spec`, and may hold `id`.",
                )),
            }
        }
        let spec = spec_of::<S>(spec, &mut problems);
        problems.extend(spec.as_ref().map_or_default(judge));
        match (spec, problems.split_first()) {
            (Some(spec), None) => Ok(Self { spec }),
            (Some(_) | None, Some((first, rest))) => Err(invalid(first, rest)),
            // A spec that does not read adds its problem, so none with no problem is not met; were it met, it would be the spec as a whole that does not read.
            (None, None) => Err(invalid(&problem(&["spec"], "The spec does not read."), &[])),
        }
    }
}

/// Returns the spec that `spec` holds, without each field of it that `S` does not know and each whose value does not read, which it adds to `problems`; none where the rest reads as no spec, a problem too.
fn spec_of<S: DeserializeOwned + JsonSchema>(
    spec: &Value,
    problems: &mut Vec<Problem>,
) -> Option<S> {
    let Some(fields) = spec.as_object() else {
        problems.push(problem(&["spec"], "A spec is a JSON object."));
        return None;
    };
    let known = fields_of::<S>();
    let mut readable = Map::new();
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
        match serde_json::from_value::<S>(alone) {
            Ok(_) => {
                readable.insert(name.clone(), value.clone());
            }
            Err(error) => problems.push(problem(&["spec", name], &unread(&error))),
        }
    }
    serde_json::from_value(Value::Object(readable))
        .map_err(|error| problems.push(problem(&["spec"], &unread(&error))))
        .ok()
}

/// Returns the names of the fields of `S`, as its schema states them.
fn fields_of<S: JsonSchema>() -> Vec<String> {
    named::<S>(|_| true)
}

/// Returns the names of the fields of `T` that its schema says are read-only: the server's own, which a write may carry and which are dropped.
fn read_only<T: JsonSchema>() -> Vec<String> {
    named::<T>(|field| field.get("readOnly") == Some(&Value::Bool(true)))
}

/// Returns the names of the fields of `S` that its schema says are fixed: set when the object is made, and never changed.
fn fixed<S: JsonSchema>() -> Vec<String> {
    named::<S>(|field| field.get("x-fixed") == Some(&Value::Bool(true)))
}

/// Returns the names of the fields of `T` whose schema `chosen` takes, as the schema of `T` states them.
fn named<T: JsonSchema>(chosen: impl Fn(&Value) -> bool) -> Vec<String> {
    let schema: Schema = SchemaSettings::draft2020_12()
        .for_deserialize()
        .into_generator()
        .into_root_schema_for::<T>();
    schema
        .get("properties")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter(|(_, field)| chosen(field))
        .map(|(name, _)| name.clone())
        .collect()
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
    Problem::at(Location::value(steps), message)
}

/// Returns the refusal `invalid` of a write that says `first` and then each of `rest`.
fn invalid(first: &Problem, rest: &[Problem]) -> Box<Refusal> {
    Box::new(Problems::refusal(Code::Invalid, "write", first, rest))
}

/// Judges `write` against the object as held under its id, `held`, or none: what the write expects of it, `expect`; who writes, `writer`, a manager or none for a person; and what the write says. Returns who manages the object once the write is made: the manager that the writer hands it to, `hands_to`; else whoever managed it; else the writer, where a manager writes an object that nobody manages.
///
/// # Errors
///
/// Refuses `already_exists` a write that makes an object where one is held; `managed_elsewhere` a write by anyone but the manager of an object that one manages, with that manager in `details`; `stale` a write that replaces an object that is not held at the etag that it read, or not held at all; and `invalid`, at its pointer, each field of the spec that is fixed when the object is made and that the write does not carry as it stands.
pub fn judged<S: Serialize + JsonSchema>(
    held: Option<&Object<S>>,
    expect: &Expect,
    writer: Option<&ManagedBy>,
    hands_to: Option<&ManagedBy>,
    write: &Write<S>,
) -> Result<Option<ManagedBy>, Box<Refusal>> {
    let stale = || {
        Box::new(Refusal::new(
            Code::Stale,
            "The object is not at the etag that the write sent: it changed, or is gone, since it was read. Read it again, and write what is still wanted under its etag.",
        ))
    };
    let Some(held) = held else {
        return match expect {
            Expect::Absent => Ok(hands_to.or(writer).cloned()),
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
                .with_shape(manager),
            ));
        }
        Some(_) | None => held.managed_by.as_ref().or(writer),
    };
    if *etag != held.etag {
        return Err(stale());
    }
    match changed_fixed(held, &write.spec).split_first() {
        Some((first, rest)) => Err(invalid(first, rest)),
        None => Ok(hands_to.or(manager).cloned()),
    }
}

/// Returns the problem of each field of `spec` that is fixed when the object is made and that `spec` does not carry as `held` does: a field that `held` gives is given again with its value, and one that `held` leaves out is left out, or given with the value in force.
fn changed_fixed<S: Serialize + JsonSchema>(held: &Object<S>, spec: &S) -> Vec<Problem> {
    let value = |spec: &S, name: &str| -> Option<Value> {
        // A spec is a JSON object, which is always written; one that were not would have no field to compare.
        serde_json::to_value(spec).ok()?.get(name).cloned()
    };
    fixed::<S>()
        .iter()
        .filter(|name| {
            let (stands, written) = (value(&held.spec, name), value(spec, name));
            let in_force = held.defaults.get(*name).and_then(|taken| taken.value.clone());
            written != stands && (written.is_none() || written != in_force)
        })
        .map(|name| {
            problem(
                &["spec", name],
                "The field is set when the object is made, and never changed: a write gives it as it stands.",
            )
        })
        .collect()
}
