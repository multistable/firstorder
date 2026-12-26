// SPDX-License-Identifier: Apache-2.0
//! The published endpoints, compared: one may be added, an optional parameter in the query of a published one too, and what its caller relies on stays.
//!
//! A document of `OpenAPI` states them. An endpoint is known by its method and its path. Everything that the document says is held as it is written, its sentences to a reader apart: the endpoint's name, what its `security` asks, its parameters, its body and its answers. So whatever this comparison does not know is refused, and never passed over. A component that parameters refer to is compared once, where it stands, and an endpoint's own list as it refers to them. What the shape of a parameter, or of a form of a body or an answer, refers to in another contract is compared as every published shape is; a shape anywhere else, as in a header or in a parameter that a path lists for all its methods, is held as it is written, and its reference is not followed.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use super::Broken;
use super::compare::{NOTES, Sides, compare as shapes};
use super::references::{self, Folder, HOPS, Place, followed};

/// The keys of a path under which an endpoint stands.
const METHODS: [&str; 8] = [
    "get", "put", "post", "delete", "options", "head", "patch", "trace",
];

/// The fields whose text says something to a reader alone, and may change.
const SAID: [&str; 2] = ["description", "summary"];

/// What a set of named things does when a change adds one.
#[derive(Clone, Copy)]
enum Added {
    /// It grows.
    Grows,
    /// It is no longer what was published.
    Changes,
}

/// Returns whether `contract` states endpoints: whether it is a document of `OpenAPI`, and no schema.
pub(super) fn states(contract: &Value) -> bool {
    contract.get("openapi").is_some()
}

/// Adds to what `sides` found each way in which a caller of the endpoints that `was` states cannot rely on those that `is` states.
pub(super) fn compare(was: &Value, is: &Value, sides: &mut Sides<'_>) {
    let apart = ["info", "paths", "components"];
    fields(was, is, &apart, "the document", &mut sides.broken);
    let none = Value::Object(Map::new());
    let of = |document: &Value, key: &str| document.get(key).unwrap_or(&none).clone();
    let info = "the document's `info`";
    fields(
        &of(was, "info"),
        &of(is, "info"),
        &[],
        info,
        &mut sides.broken,
    );
    let (old, new) = (was.get("paths"), is.get("paths"));
    for (path, old, new) in named(old, new, Added::Grows, "the path", sides) {
        let at = format!("the path `{path}`");
        fields(old, new, &METHODS, &at, &mut sides.broken);
        for method in METHODS {
            let at = format!("`{} {path}`", method.to_uppercase());
            match (old.get(method), new.get(method)) {
                (Some(old), Some(new)) => endpoint(old, new, &at, sides),
                (Some(_), None) => sides.broken.calls.push(format!("{at} is gone")),
                (None, Some(new)) => {
                    let found = unread(new, sides.file, &at, sides.is);
                    sides.broken.uncompared.extend(found);
                }
                (None, None) => {}
            }
        }
    }
    components(&of(was, "components"), &of(is, "components"), sides);
}

/// Compares the components of the two documents: a parameter as [`parameter`] does, and any other as it is written. One may be added, but for a scheme by which a caller proves who it is.
fn components(was: &Value, is: &Value, sides: &mut Sides<'_>) {
    let kinds: BTreeSet<&String> = [was, is]
        .into_iter()
        .filter_map(Value::as_object)
        .flat_map(Map::keys)
        .collect();
    for kind in kinds {
        let at = format!("the `{kind}` component");
        let added = match kind.as_str() {
            "securitySchemes" => Added::Changes,
            _ => Added::Grows,
        };
        for (name, old, new) in named(was.get(kind), is.get(kind), added, &at, sides) {
            let at = format!("{at} `{name}`");
            match kind.as_str() {
                "parameters" => parameter(old, new, &at, sides),
                _ => fields(old, new, &[], &at, &mut sides.broken),
            }
        }
    }
}

/// Compares one endpoint, which `at` names, as the two documents state it.
fn endpoint(was: &Value, is: &Value, at: &str, sides: &mut Sides<'_>) {
    let apart = ["parameters", "requestBody", "responses"];
    fields(was, is, &apart, at, &mut sides.broken);
    parameters(was.get("parameters"), is.get("parameters"), at, sides);
    match (was.get("requestBody"), is.get("requestBody")) {
        (Some(old), Some(new)) => carried(old, new, &format!("{at}, its body"), sides),
        (Some(_), None) => sides
            .broken
            .calls
            .push(format!("{at} no longer takes a body")),
        (None, Some(_)) => sides.broken.calls.push(format!("{at} now takes a body")),
        (None, None) => {}
    }
    let at = format!("{at}, its answer");
    let (old, new) = (was.get("responses"), is.get("responses"));
    for (status, old, new) in named(old, new, Added::Changes, &at, sides) {
        carried(old, new, &format!("{at} `{status}`"), sides);
    }
}

/// Compares the parameters that the endpoint `at` lists, each as it is written, its sentences to a reader apart: a reference to another component is another parameter. One that is [`optional`] may be added, anywhere in the list, and those that were published are compared among themselves.
fn parameters(was: Option<&Value>, is: Option<&Value>, at: &str, sides: &mut Sides<'_>) {
    let listed = |value: Option<&Value>| match value {
        None => Some(Vec::new()),
        Some(value) => value.as_array().cloned(),
    };
    let (Some(old), Some(new)) = (listed(was), listed(is)) else {
        if was != is {
            let at = format!("{at}, its list of parameters");
            sides.broken.calls.push(altered(&at, was, is));
        }
        return;
    };
    let bare = |listed: &[Value]| -> Vec<Value> { listed.iter().map(held).collect() };
    let (was, is) = (bare(&old), bare(&new));
    let gone = was.iter().filter(|entry| !is.contains(entry));
    let gone = gone.map(|entry| (entry, sides.was, "no longer takes"));
    let (added, taken): (Vec<_>, Vec<_>) = is
        .iter()
        .filter(|entry| !was.contains(entry))
        .partition(|entry| optional(entry, sides.is.get(sides.file)));
    let taken = taken.into_iter();
    let taken = taken.map(|entry| (entry, sides.is, "now takes"));
    let mut found: Vec<String> = gone
        .chain(taken)
        .map(|(entry, folder, says)| {
            let name = called(entry, sides.file, folder);
            format!("{at} {says} the parameter {name}")
        })
        .collect();
    let kept = new.iter().zip(&is).filter(|(_, bare)| was.contains(bare));
    let (kept, order): (Vec<_>, Vec<_>) = kept.unzip();
    if found.is_empty() && !order.into_iter().eq(&was) {
        found.push(format!(
            "{at} lists its parameters in another order, or one of them another number of times"
        ));
    }
    if found.is_empty() {
        for (old, new) in old.iter().zip(kept) {
            let name = called(new, sides.file, sides.is);
            parameter(old, new, &format!("{at}, the parameter {name}"), sides);
        }
    }
    for entry in added {
        let at = format!(
            "{at}, the parameter {}",
            called(entry, sides.file, sides.is)
        );
        let blind = unread(entry, sides.file, &at, sides.is);
        sides.broken.uncompared.extend(blind);
    }
    sides.broken.calls.extend(found);
}

/// Returns whether a caller of the older endpoint may pass over the parameter `entry`, which `document` lists: it stands in the query, and is not required. Its reference is followed in the document. `OpenAPI` reads nothing beside a reference but a sentence, so one that says more there is not taken at its word.
fn optional(entry: &Value, document: Option<&Value>) -> bool {
    let mut read = entry;
    for _ in 0..HOPS {
        let Some(named) = read.get("$ref") else {
            let required = read.get("required");
            return read.get("in").is_some_and(|place| place == "query")
                && required.is_none_or(|required| required == false);
        };
        let pointer = named.as_str().and_then(|named| named.strip_prefix('#'));
        let target = pointer.and_then(|pointer| document?.pointer(pointer));
        let alone = held(read).as_object().is_some_and(|said| said.len() == 1);
        let Some(target) = target.filter(|_| alone) else {
            return false;
        };
        read = target;
    }
    false
}

/// Returns how a finding names the parameter `entry`, which the document `file` lists: its name and where in a request it stands, its reference followed in `folder`, or the entry as it is written where it says neither.
fn called(entry: &Value, file: &str, folder: &Folder) -> String {
    let read = followed(Place { value: entry, file }, folder).ok();
    let said = |key: &str| {
        let (value, _) = read.as_ref()?;
        Some(value.get(key)?.as_str()?.to_owned())
    };
    match (said("name"), said("in")) {
        (Some(name), Some(place)) => format!("`{name}` in `{place}`"),
        _ => format!("`{entry}`"),
    }
}

/// Compares one parameter, which `at` names, as the two documents write it.
fn parameter(was: &Value, is: &Value, at: &str, sides: &mut Sides<'_>) {
    fields(was, is, &["schema"], at, &mut sides.broken);
    shape(was.get("schema"), is.get("schema"), at, sides);
}

/// Compares a body or an answer, which `at` names: the same forms, each of the same shape.
fn carried(was: &Value, is: &Value, at: &str, sides: &mut Sides<'_>) {
    fields(was, is, &["content"], at, &mut sides.broken);
    let at = format!("{at} as");
    let (old, new) = (was.get("content"), is.get("content"));
    for (form, old, new) in named(old, new, Added::Changes, &at, sides) {
        let at = format!("{at} `{form}`");
        fields(old, new, &["schema"], &at, &mut sides.broken);
        shape(old.get("schema"), new.get("schema"), &at, sides);
    }
}

/// Compares the shape of what `at` names: it is held as it is written, its notes apart, so that it refers to what it referred to; and what it refers to in another contract may grow as every published shape may. The comparison of shapes is given each side whole, and not as [`held`] returns it: there a known value named `summary` would be taken for a sentence, and its loss would pass.
fn shape(was: Option<&Value>, is: Option<&Value>, at: &str, sides: &mut Sides<'_>) {
    let at = format!("{at}, its shape");
    let bare = |value: Option<&Value>| {
        let mut value = held(value?);
        if let Some(fields) = value.as_object_mut() {
            fields.retain(|key, _| !NOTES.contains(&key.as_str()));
        }
        Some(value)
    };
    if bare(was) != bare(is) {
        sides.broken.calls.push(altered(&at, was, is));
        return;
    }
    if let (Some(old), Some(new)) = (was, is) {
        let file = sides.file;
        let (old, new) = (Place { value: old, file }, Place { value: new, file });
        shapes(old, new, &at, sides);
    }
}

/// Returns what a finding says of a part that is not what it was, whole.
fn altered(at: &str, was: Option<&Value>, is: Option<&Value>) -> String {
    let shown =
        |value: Option<&Value>| value.map_or_else(|| "nothing".to_owned(), Value::to_string);
    format!("{at} was `{}`, and is `{}`", shown(was), shown(is))
}

/// Returns what `value` holds a caller to: all of it but the sentences to a reader, at any depth. One is text: a shape's field may be named `description`, and what stands under that name is then the field's own shape.
fn held(value: &Value) -> Value {
    let sentence = |key: &str, said: &Value| SAID.contains(&key) && said.is_string();
    match value {
        Value::Object(fields) => {
            let kept = fields.iter().filter(|(key, said)| !sentence(key, said));
            Value::Object(kept.map(|(key, said)| (key.clone(), held(said))).collect())
        }
        Value::Array(items) => Value::Array(items.iter().map(held).collect()),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => value.clone(),
    }
}

/// Adds to `broken` each field of what `at` names that is not what it was, gone and new ones among them, but for its sentences to a reader and the fields `apart`, which the caller compares.
fn fields(was: &Value, is: &Value, apart: &[&str], at: &str, broken: &mut Broken) {
    let (was, is) = (held(was), held(is));
    let (Some(old), Some(new)) = (was.as_object(), is.as_object()) else {
        if was != is {
            broken.calls.push(altered(at, Some(&was), Some(&is)));
        }
        return;
    };
    let added = new.keys().filter(|key| !old.contains_key(*key));
    for key in old.keys().chain(added) {
        if apart.contains(&key.as_str()) {
            continue;
        }
        broken.calls.push(match (old.get(key), new.get(key)) {
            (Some(old), Some(new)) if old != new => {
                format!("{at} said `{key}` of `{old}`, and says `{new}`")
            }
            (Some(_), None) => format!("{at} no longer says `{key}`"),
            (None, Some(new)) => format!("{at} now says `{key}` of `{new}`"),
            (Some(_), Some(_)) | (None, None) => continue,
        });
    }
}

/// Returns each thing that both sets hold under one name, after it adds to what `sides` found each that is gone, and each that is new where `added` says that the set may not grow. `at` names the kind of thing. One that is new and may be is refused where the check could not compare it later.
fn named<'v>(
    was: Option<&'v Value>,
    is: Option<&'v Value>,
    added: Added,
    at: &str,
    sides: &mut Sides<'_>,
) -> Vec<(&'v String, &'v Value, &'v Value)> {
    let sets = [was, is];
    if was != is && sets.into_iter().flatten().any(|set| !set.is_object()) {
        sides.broken.calls.push(altered(at, was, is));
        return Vec::new();
    }
    let [old, new] = sets.map(|set| set.and_then(Value::as_object));
    let mut both = Vec::new();
    for (name, old) in old.into_iter().flatten() {
        match new.and_then(|new| new.get(name)) {
            Some(new) => both.push((name, old, new)),
            None => sides.broken.calls.push(format!("{at} `{name}` is gone")),
        }
    }
    for (name, new) in new.into_iter().flatten() {
        if old.is_some_and(|old| old.contains_key(name)) {
            continue;
        }
        let at = format!("{at} `{name}`");
        match added {
            Added::Changes => sides.broken.calls.push(format!("{at} is new")),
            Added::Grows => {
                let found = unread(new, sides.file, &at, sides.is);
                sides.broken.uncompared.extend(found);
            }
        }
    }
    both
}

/// Returns each shape in `value`, a part of the document `file` that `at` names, that [`followed`] cannot follow in `folder`, as [`references::unread`] finds them.
pub(super) fn unread(value: &Value, file: &str, at: &str, folder: &Folder) -> Vec<String> {
    match value {
        Value::Object(fields) => {
            let each = fields.iter().flat_map(|(key, inner)| match key.as_str() {
                "schema" => {
                    references::unread(inner, file, &format!("{at}, a shape in it"), folder)
                }
                _ => unread(inner, file, at, folder),
            });
            each.collect()
        }
        Value::Array(items) => {
            let each = items.iter();
            each.flat_map(|inner| unread(inner, file, at, folder))
                .collect()
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Vec::new(),
    }
}
