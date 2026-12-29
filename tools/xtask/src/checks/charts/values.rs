// SPDX-License-Identifier: Apache-2.0
//! A chart's values, held to its schema: the schema closes every object (CHART-001), each file of its values passes it (CHART-001), and each file under `ci/refused/` is refused with the words that it gives (CHART-002).
//!
//! A file of values that helm refuses with the schema held, and renders with it passed, breaks the schema. One that helm refuses either way is a finding of CHART-004, at that file, which `rendered` names.

use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::path::Path;

use serde_json::{Map, Value};

use super::{Chart, Helm, Schema, misnamed, yaml};
use crate::finding::{Failure, Finding, sentence};
use crate::registry;
use crate::tool::unreadable;

/// The keywords of a schema whose value is a schema, or a list of them.
const ONE: [&str; 11] = [
    "additionalItems",
    "additionalProperties",
    "contains",
    "else",
    "if",
    "items",
    "not",
    "propertyNames",
    "then",
    "unevaluatedItems",
    "unevaluatedProperties",
];

/// The keywords of a schema whose value names a schema for each of its keys.
const NAMED: [&str; 5] = [
    "$defs",
    "definitions",
    "dependentSchemas",
    "patternProperties",
    "properties",
];

/// The keywords of a schema whose value is a list of schemas.
const LISTED: [&str; 4] = ["allOf", "anyOf", "oneOf", "prefixItems"];

/// The keywords of a schema whose schemas apply in the place of the object that holds them, so that the keys that they name are its evaluated keys, which its `unevaluatedProperties` closes beside its own.
const IN_PLACE: [&str; 7] = [
    "allOf",
    "anyOf",
    "dependentSchemas",
    "else",
    "if",
    "oneOf",
    "then",
];

/// The keywords of a schema whose value names a definition for each of its keys, which applies where a `$ref` names it, in the place of the object that holds the `$ref`.
const DEFINITIONS: [&str; 2] = ["$defs", "definitions"];

/// The keywords of a schema whose value names a schema by a reference, which the walk follows only in the form that [`followed`] reads.
const REFERENCES: [&str; 3] = ["$dynamicRef", "$recursiveRef", "$ref"];

/// What opens the line of a file of refused values that gives the words that helm refuses it with.
const SAYS: &str = "# Helm says: ";

/// Returns a finding for each fault of a chart's schema, and of its values beside it.
pub(super) fn check(root: &Path, helm: &Helm, charts: &[Chart]) -> Result<Vec<Finding>, Failure> {
    let [taken, refused] = ["CHART-001", "CHART-002"];
    let finding = |path: String, line: u32, message: String, rule: &str| {
        Ok::<_, Failure>(Finding {
            path,
            line,
            rule: rule.to_owned(),
            message: sentence(&message),
            fix: registry::fix(rule)?,
        })
    };
    let mut found = Vec::new();
    for chart in charts {
        let schema = format!("{}/values.schema.json", chart.folder);
        for (line, what) in closed(root, &schema)? {
            found.push(finding(schema.clone(), line, what, taken)?);
        }
        for values in chart.values(root)? {
            let over: Vec<&str> = values.over.iter().map(String::as_str).collect();
            let strict = helm.render(root, (chart, &over), Schema::Held)?;
            let loose = helm.render(root, (chart, &over), Schema::Passed)?;
            if let (Err(said), Ok(_)) = (strict, loose) {
                let what = format!("its schema does not take it: {said}");
                found.push(finding(values.file(chart), 1, what, taken)?);
            }
        }
        let folder = format!("{}/ci/refused", chart.folder);
        for (path, what) in misnamed(root, &folder)? {
            found.push(finding(path, 1, what, refused)?);
        }
        let files = yaml(root, &folder)?;
        if files.is_empty() {
            let what = format!("`{folder}` holds no file of values that the chart must refuse");
            found.push(finding(folder.clone(), 1, what, refused)?);
        }
        for name in files {
            let file = format!("{folder}/{name}");
            if let Some((line, what)) = unrefused(root, helm, chart, &file)? {
                found.push(finding(file, line, what, refused)?);
            }
        }
    }
    Ok(found)
}

/// Returns what is wrong with the file of refused values `file`, at its line: that it gives no words, that the chart takes it, or that it is refused with other words.
fn unrefused(
    root: &Path,
    helm: &Helm,
    chart: &Chart,
    file: &str,
) -> Result<Option<(u32, String)>, Failure> {
    let text =
        std::fs::read_to_string(root.join(file)).map_err(|error| unreadable(file, &error))?;
    let says = text
        .lines()
        .zip(1..)
        .find_map(|(line, number)| Some((number, line.strip_prefix(SAYS)?.trim())));
    let Some((line, words)) = says.filter(|(_, words)| !words.is_empty()) else {
        let what = format!("it gives no line `{SAYS}<words>`, the words that helm refuses it with");
        return Ok(Some((1, what)));
    };
    Ok(match helm.render(root, (chart, &[file]), Schema::Held)? {
        Ok(_) => Some((line, "the chart takes it".to_owned())),
        Err(said) if said.contains(words) => None,
        Err(said) => Some((
            line,
            format!("it is refused, and not with `{words}`: {said}"),
        )),
    })
}

/// Returns each fault of the schema `file`, at its line: that it is not there or is no JSON, or each object of it, by its pointer, that takes keys it does not name.
fn closed(root: &Path, file: &str) -> Result<Vec<(u32, String)>, Failure> {
    let text = match std::fs::read_to_string(root.join(file)) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            let what = format!("the chart has no schema of its values: {error}");
            return Ok(vec![(1, what)]);
        }
        Err(error) => return Err(unreadable(file, &error)),
    };
    let schema: Value = match serde_json::from_str(&text) {
        Ok(schema) => schema,
        Err(error) => {
            let line = u32::try_from(error.line()).unwrap_or(1).max(1);
            return Ok(vec![(line, format!("the schema is no JSON: {error}"))]);
        }
    };
    let mut open = Vec::new();
    opened(&schema, "", &mut open);
    let open = open.into_iter().map(|(at, opening)| {
        let what = match opening {
            Opening::Unclosed => format!("the object at `{at}` of the schema takes keys that it does not name, as it gives no `additionalProperties` of `false` or a schema"),
            Opening::EveryKey => format!("the object at `{at}` of the schema takes every key, as its `additionalProperties` of `true` counts each as evaluated where `unevaluatedProperties` closes it: take the `true` away, since a `false` would refuse the keys that are named beside it"),
        };
        (1, what)
    });
    Ok(open.collect())
}

/// Why an object of a schema takes keys that it does not name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Opening {
    /// It gives no `additionalProperties` or `unevaluatedProperties` that closes it, and stands in the place of no object that `unevaluatedProperties` closes: a `false` or a schema of its other values closes it.
    Unclosed,
    /// It gives an `additionalProperties` of `true` where `unevaluatedProperties` closes it, its own or that of the object that it stands in the place of: taking the `true` away closes it, where a `false` would also refuse the keys that are named beside it.
    EveryKey,
}

/// Whether a part of a schema stands in the place of an object that `unevaluatedProperties` closes, which then closes the keys that the part names as well.
#[derive(Clone, Copy)]
enum Evaluated {
    /// It does: an object that the part names is closed by the object that it stands in the place of.
    Closed,
    /// It does not.
    Open,
}

impl Evaluated {
    /// Whether the part stands in the place of an object that `unevaluatedProperties` closes.
    fn is_closed(self) -> bool {
        match self {
            Self::Closed => true,
            Self::Open => false,
        }
    }
}

/// What a `$ref` does with the keywords beside it, by the draft of JSON Schema that the schema names in its `$schema`.
#[derive(Clone, Copy)]
enum Siblings {
    /// It applies beside them, as from the draft 2019-09 on, which helm reads a schema as where it names none: the schema that it names stands in the place of the object that holds it.
    Kept,
    /// It replaces them, as in the drafts before it: the schema that it names stands where nothing of that object closes it.
    Replaced,
}

/// The drafts of JSON Schema under which a `$ref` applies beside the keywords beside it, by their address after its scheme and with no `#`.
const KEPT: [&str; 2] = [
    "json-schema.org/draft/2019-09/schema",
    "json-schema.org/draft/2020-12/schema",
];

impl Siblings {
    /// Returns what a `$ref` does beside the keywords of `schema`, by the draft that its `$schema` names; under one that is not known, it replaces them, so that no `unevaluatedProperties` that the draft does not read judges a definition closed.
    fn of(schema: &Value) -> Self {
        let Some(draft) = schema.get("$schema") else {
            return Self::Kept;
        };
        let draft = draft.as_str().unwrap_or_default();
        let draft = draft
            .strip_prefix("https://")
            .or_else(|| draft.strip_prefix("http://"))
            .unwrap_or(draft);
        let draft = draft.strip_suffix('#').unwrap_or(draft);
        if KEPT.contains(&draft) {
            Self::Kept
        } else {
            Self::Replaced
        }
    }
}

/// A walk over a schema, with the definitions that it judges to stand in the place of a closed object.
struct Walk<'a> {
    /// The pointer of each definition that is judged to stand in the place of an object that `unevaluatedProperties` closes.
    closed: &'a BTreeSet<String>,
    /// What a `$ref` does with the keywords beside it.
    siblings: Siblings,
    /// Each pointer that a `$ref` that the walk follows names in the schema's own document, or names a part of, with whether each such `$ref` stands in the place of an object that `unevaluatedProperties` closes.
    named: BTreeMap<String, Vec<Evaluated>>,
    /// How many references the walk does not follow, a part below the root that gives its own `$id` among them.
    unread: usize,
    /// The pointer of each object that takes keys it does not name, with why.
    open: Vec<(String, Opening)>,
}

/// Puts in `open` the pointer, with why, of each object of `schema`, which stands at `at` of the document that its `$ref`s name, that gives no `additionalProperties` or `unevaluatedProperties` that closes it, `false` or a schema of each value that it takes, and does not stand in the place of an object that `unevaluatedProperties` closes (`evaluated`). One that gives an `additionalProperties` of `true` is open where it stands in that place, or gives `unevaluatedProperties` itself, whatever its `type`: it counts every key as evaluated, so it opens the object that `unevaluatedProperties` closes.
///
/// A definition, under `$defs` or `definitions`, applies where a `$ref` names it, in the place of the object that holds the `$ref`. So it is judged closed where every `$ref` that names it, or a part of it, stands in the place of an object that `unevaluatedProperties` closes, and on its own where one does not, or none names it. A reference that the walk does not follow may name any definition from any place, and so may a pointer inside a part of the schema that gives its own `$id`, which resolves against that part, so where the schema holds either, every definition is judged on its own. Under a draft before 2019-09, a `$ref` replaces the keywords beside it, so the definition that it names stands where nothing closes it.
fn opened(schema: &Value, at: &str, open: &mut Vec<(String, Opening)>) {
    let siblings = Siblings::of(schema);
    let walked = |closed: &BTreeSet<String>| {
        let mut walk = Walk {
            closed,
            siblings,
            named: BTreeMap::new(),
            unread: 0,
            open: Vec::new(),
        };
        judged(schema, (at, Evaluated::Open), &mut walk);
        (walk.named, walk.unread, walk.open)
    };
    let (named, unread, found) = walked(&BTreeSet::new());
    if unread > 0 {
        open.extend(found);
        return;
    }
    // Each definition that a `$ref` names is judged closed at first, and on its own once a `$ref` that names it stands where nothing closes it, until none changes; a definition so judged can only make more `$ref`s stand where nothing closes them.
    let mut closed: BTreeSet<String> = named.into_keys().collect();
    loop {
        let (named, _, found) = walked(&closed);
        let still: BTreeSet<String> = closed
            .iter()
            .filter(|at| {
                named
                    .get(*at)
                    .is_some_and(|all| all.iter().all(|one| one.is_closed()))
            })
            .cloned()
            .collect();
        if still == closed {
            open.extend(found);
            return;
        }
        closed = still;
    }
}

/// Puts in the walk's `open` what [`opened`] does, of `schema`, which stands at `at`, `evaluated` as an object that it stands in the place of closes it; in its `named` each `$ref` of it that it follows; and counts in its `unread` each reference of it that it does not.
fn judged(schema: &Value, (at, evaluated): (&str, Evaluated), walk: &mut Walk<'_>) {
    let Some(keys) = schema.as_object() else {
        return;
    };
    let object = |of: &Value| {
        of == "object"
            || of
                .as_array()
                .is_some_and(|all| all.iter().any(|one| one == "object"))
    };
    let is_object = keys.get("type").is_some_and(object) || keys.contains_key("properties");
    let closes = |key: &str| keys.get(key).is_some_and(|more| more != &Value::Bool(true));
    let in_place = match (evaluated, closes("unevaluatedProperties")) {
        (Evaluated::Closed, _) | (Evaluated::Open, true) => Evaluated::Closed,
        (Evaluated::Open, false) => Evaluated::Open,
    };
    // It counts every key as evaluated, so `unevaluatedProperties` closes none: neither its own nor that of an object that it stands in the place of, whatever its `type`.
    let takes_every_key = keys.get("additionalProperties") == Some(&Value::Bool(true));
    let unclosed = is_object && !closes("additionalProperties") && !closes("unevaluatedProperties");
    let opening = match evaluated {
        Evaluated::Closed => takes_every_key.then_some(Opening::EveryKey),
        Evaluated::Open if takes_every_key && closes("unevaluatedProperties") => {
            Some(Opening::EveryKey)
        }
        Evaluated::Open => unclosed.then_some(Opening::Unclosed),
    };
    if let Some(opening) = opening {
        let at = if at.is_empty() { "/" } else { at };
        walk.open.push((at.to_owned(), opening));
    }
    referred(keys, in_place, walk);
    let part = |one: &Value, at: &str, key: &str, walk: &mut Walk<'_>| {
        // A part that gives its own `$id` is a document of its own, against which a pointer inside it resolves, where the walk reads each against the root's: it is a reference that the walk does not follow.
        walk.unread += usize::from(one.get("$id").is_some());
        let below = if IN_PLACE.contains(&key) {
            in_place
        } else if DEFINITIONS.contains(&key) && walk.closed.contains(at) {
            Evaluated::Closed
        } else {
            Evaluated::Open
        };
        judged(one, (at, below), walk);
    };
    for key in ONE {
        let Some(below) = keys.get(key) else { continue };
        let list = below
            .as_array()
            .map_or_else(|| vec![below], |all| all.iter().collect());
        for (place, one) in list.into_iter().enumerate() {
            let at = if below.is_array() {
                format!("{at}/{key}/{place}")
            } else {
                format!("{at}/{key}")
            };
            part(one, &at, key, walk);
        }
    }
    for key in NAMED {
        let named = keys
            .get(key)
            .and_then(Value::as_object)
            .into_iter()
            .flatten();
        for (name, one) in named {
            let name = name.replace('~', "~0").replace('/', "~1");
            part(one, &format!("{at}/{key}/{name}"), key, walk);
        }
    }
    for key in LISTED {
        let listed = keys
            .get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten();
        for (place, one) in listed.enumerate() {
            part(one, &format!("{at}/{key}/{place}"), key, walk);
        }
    }
}

/// Puts in the walk's `named` each pointer that a `$ref` of the schema whose keys are `keys` names, or names a part of, as it follows them, with whether the `$ref` stands in the place of an object that `unevaluatedProperties` closes: as the schema does (`in_place`), where the `$ref` keeps the keywords beside it; and counts in its `unread` each reference of it that it does not follow.
fn referred(keys: &Map<String, Value>, in_place: Evaluated, walk: &mut Walk<'_>) {
    for key in REFERENCES {
        let Some(reference) = keys.get(key) else {
            continue;
        };
        let Some(pointer) = followed(key, reference) else {
            walk.unread += 1;
            continue;
        };
        let stands = match walk.siblings {
            Siblings::Kept => in_place,
            Siblings::Replaced => Evaluated::Open,
        };
        // A `$ref` that names a part of a definition applies that part where it stands, so it names each schema above that part as well.
        let mut named = String::new();
        for token in pointer.split('/').skip(1) {
            named.push('/');
            named.push_str(token);
            walk.named.entry(named.clone()).or_default().push(stands);
        }
    }
}

/// Returns the pointer that `reference`, the value of the keyword `key`, names in the schema's own document, where the walk follows it: a `$ref` of `#`, or of `#/` and a pointer that holds no `%`. A reference by an anchor, by the root's `$id` or to another document, a pointer that is percent-encoded, and every `$dynamicRef` and `$recursiveRef`, it does not follow.
fn followed<'a>(key: &str, reference: &'a Value) -> Option<&'a str> {
    let pointer = reference.as_str()?.strip_prefix('#')?;
    let read =
        key == "$ref" && (pointer.is_empty() || pointer.starts_with('/')) && !pointer.contains('%');
    read.then_some(pointer)
}

#[cfg(test)]
mod tests;
