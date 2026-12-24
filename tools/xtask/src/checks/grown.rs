// SPDX-License-Identifier: Apache-2.0
//! The published shapes, which only grow: a program that was written to read an answer reads the answer of a newer one.
//!
//! Each schema is compared with the one that it was where the change starts. Each field stays, with its type, and stays required where it was, so that a program that reads the older shape reads the newer one. A type that was published requires no field that it did not, so that a program that writes the older shape writes what the newer one accepts; a type that is new requires what it likes. Each known value of an open set stays, and each published permission with what is said of it, as any of either may be added. What an answer can be besides may be narrowed, and never widened. A reference is read as what it names, in the file or in another contract of the folder, on each side alike, so that a reference to an equal schema is no change; and a change that means to alter a shape says so, for each file, in a `Shape-Change` trailer of its own commits. The idea is from <https://github.com/multistable/munus> at e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb, by The munus Authors.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Map, Value};

use crate::checks::change::Change;
use crate::finding::{Failure, Finding};

/// The folder of the published schemas.
const SCHEMAS: &str = "contracts/";

/// What a change of a shape breaks: the programs that read the older shape, and those that write it.
#[derive(Default)]
struct Broken {
    /// How a value of the newer shape may be none that a reader of the older one knows.
    reads: Vec<String>,
    /// How a value that a writer of the older shape writes may be one that the newer one refuses.
    writes: Vec<String>,
    /// Where the check cannot compare the two shapes, since it would read a reference in a file that is not its own.
    uncompared: Vec<String>,
}

/// Why a reference is not followed.
enum Unfollowed {
    /// It names no schema, or names one through too many references in a row.
    Nothing(String),
    /// A keyword beside it, which the comparison reads deeper, holds a reference of its own file, which the check would read in the file that the reference names; it says which.
    Beside(String),
}

/// The keywords whose schemas the comparison reads deeper, following the references inside them.
const DEEPER: [&str; 7] = [
    "$defs",
    "additionalProperties",
    "allOf",
    "anyOf",
    "items",
    "oneOf",
    "properties",
];

/// What to do instead.
const FIX: &str = "Keep what was published, and add beside it: a new field as optional, or a new type under another name where the field must be required. Or, where the change is meant, end a commit's message with `Shape-Change: <path> <reason>`, the reason naming the release that holds the older shape, or saying that none does.";

/// What to do where the check cannot compare a shape.
const UNCOMPARED: &str = "Write the keyword inside the schema that the reference names, or name its file in each reference inside it, so that each reference is read in the file that holds it.";

/// The trailer by which a change says that it means to alter a file's shape.
const TRAILER: &str = "Shape-Change";

/// How many references in a row are followed before the chain is taken for a loop.
const HOPS: usize = 32;

/// The contracts of the folder as one side of the change holds them, by their paths below it.
type Folder = BTreeMap<String, Value>;

/// A schema, and the contract that holds it, which a reference that names no file reads in.
#[derive(Clone, Copy)]
struct Place<'a> {
    /// The schema.
    value: &'a Value,
    /// The contract's path below the folder.
    file: &'a str,
}

/// The two sides of the comparison, and what it has found.
struct Sides<'a> {
    /// The contract compared, whose own definitions are compared where they stand.
    file: &'a str,
    /// The folder where the change starts.
    was: &'a Folder,
    /// The folder that the change holds.
    is: &'a Folder,
    /// The pairs of references already compared, each with the keywords beside it but for definitions and notes, so that a shape that refers to itself is compared once.
    met: BTreeSet<(String, String)>,
    /// What it has found.
    broken: Broken,
}

/// The keywords that say something of a shape and hold nothing of it.
const NOTES: [&str; 5] = ["$comment", "$schema", "description", "examples", "title"];

/// Returns a finding for each way in which a schema no longer says what it did.
pub(crate) fn check(root: &Path) -> Result<Vec<Finding>, Failure> {
    let change = Change::of(root)?;
    let read = |text: Option<String>| serde_json::from_str::<Value>(&text?).ok();
    let (mut was, mut is) = (Folder::new(), Folder::new());
    for path in change.held(SCHEMAS)? {
        let file = path.strip_prefix(SCHEMAS).unwrap_or(&path).to_owned();
        if let Some(schema) = read(change.before(&path)?) {
            was.insert(file, schema);
        }
    }
    for path in change
        .files(&[SCHEMAS])?
        .into_iter()
        .chain(change.held(SCHEMAS)?)
    {
        let file = path.strip_prefix(SCHEMAS).unwrap_or(&path).to_owned();
        if let Some(schema) = read(std::fs::read_to_string(root.join(&path)).ok()) {
            is.insert(file, schema);
        }
    }
    let mut findings = Vec::new();
    let files: BTreeSet<&String> = was.keys().chain(is.keys()).collect();
    for file in files {
        let path = format!("{SCHEMAS}{file}");
        let mut sides = Sides {
            file,
            was: &was,
            is: &is,
            met: BTreeSet::new(),
            broken: Broken::default(),
        };
        match (was.get(file), is.get(file)) {
            (Some(old), Some(new)) => compare(
                Place { value: old, file },
                Place { value: new, file },
                "the shape",
                &mut sides,
            ),
            (Some(_), None) => sides
                .broken
                .reads
                .push("the schema is gone, or is no JSON".to_owned()),
            // A contract that the change adds has no older side, so each place in it that the check cannot follow is refused here.
            (None, Some(new)) => {
                sides
                    .broken
                    .uncompared
                    .extend(unread(new, file, "the shape", &is));
            }
            (None, None) => {}
        }
        findings.extend(reported(&path, sides.broken, &change)?);
    }
    Ok(findings)
}

/// Returns the findings of OUT-003 that `broken` holds for the contract at `path`, or none where a commit of `change` says that it means them.
fn reported(path: &str, broken: Broken, change: &Change) -> Result<Vec<Finding>, Failure> {
    let meant =
        !(broken.reads.is_empty() && broken.writes.is_empty() && broken.uncompared.is_empty())
            && change.says(TRAILER, path)?;
    if meant {
        return Ok(Vec::new());
    }
    let finding = |message: String, fix: &str| Finding {
        path: path.to_owned(),
        line: 1,
        rule: "OUT-003".to_owned(),
        message,
        fix: fix.to_owned(),
    };
    let reads = broken
        .reads
        .into_iter()
        .map(|what| format!("A program that reads the older shape cannot read this one: {what}."));
    let writes = broken.writes.into_iter().map(|what| {
        format!("A program that writes the older shape writes what this one refuses: {what}.")
    });
    let uncompared = broken.uncompared.into_iter().map(|what| {
        finding(
            format!("This check cannot compare the shape: {what}."),
            UNCOMPARED,
        )
    });
    Ok(reads
        .chain(writes)
        .map(|message| finding(message, FIX))
        .chain(uncompared)
        .collect())
}

/// Adds to what `sides` found each way in which a value of `is` may be none that a reader of `was` knows, or a value that a writer of `was` writes is one that `is` refuses, at the place `at`. Each side's reference is read as what it names, unless both make the same one, which names no file, in the contract compared, or the pair, with the same keywords beside each reference but for definitions and notes, was already compared: what it names is then compared where it stands, and what stands beside it here; one of the newer side that names nothing is a loss, and a place of the newer side that it cannot follow is refused, unless the older side held the same place, equal, and could not follow it either; one of the older side that names nothing, or that it cannot follow, is read as it is written.
fn compare(was: Place<'_>, is: Place<'_>, at: &str, sides: &mut Sides<'_>) {
    if let (Some(old), Some(new)) = (reference(was), reference(is)) {
        let own = was.file == sides.file && is.file == sides.file && old.starts_with('#');
        let same = old == new && own;
        // A pair holds each reference with the keywords beside it that say what the place admits, so that one whose keywords differ from those of a pair already compared is compared in full; definitions and notes admit nothing.
        let shaping = |place: Place<'_>| {
            let near = place.value.as_object().into_iter().flatten();
            let kept = near.filter(|(key, _)| {
                !["$ref", "$defs"].contains(&key.as_str()) && !NOTES.contains(&key.as_str())
            });
            Value::Object(
                kept.map(|(key, said)| (key.clone(), said.clone()))
                    .collect(),
            )
        };
        let pair = (
            format!("{}#{old} {}", was.file, shaping(was)),
            format!("{}#{new} {}", is.file, shaping(is)),
        );
        // What the same reference names, or a pair already compared, is compared where it stands; what stands beside the reference is compared here.
        if same || !sides.met.insert(pair) {
            if let (Value::Object(old), Value::Object(new)) = (was.value, is.value) {
                let beside = |near: &Map<String, Value>| -> Map<String, Value> {
                    let kept = near.iter().filter(|(key, _)| key.as_str() != "$ref");
                    kept.map(|(key, said)| (key.clone(), said.clone()))
                        .collect()
                };
                keywords(&beside(old), &beside(new), (was.file, is.file), at, sides);
            }
            return;
        }
    }
    let written = |place: Place<'_>| (place.value.clone(), place.file.to_owned());
    let standing = was.value == is.value && was.file == is.file;
    let ((was, was_file), (is, is_file)) = match (followed(was, sides.was), followed(is, sides.is))
    {
        // A newer place that the check cannot follow is refused, unless the older side holds the same place, equal, and could not follow it either.
        (Err(Unfollowed::Beside(_)), Err(Unfollowed::Beside(_))) if standing => return,
        (
            Ok(_) | Err(Unfollowed::Nothing(_) | Unfollowed::Beside(_)),
            Err(Unfollowed::Beside(why)),
        ) => {
            sides.broken.uncompared.push(format!("{at} {why}"));
            return;
        }
        (
            Ok(_) | Err(Unfollowed::Nothing(_) | Unfollowed::Beside(_)),
            Err(Unfollowed::Nothing(why)),
        ) => {
            sides.broken.reads.push(format!("{at} refers to {why}"));
            return;
        }
        (Err(Unfollowed::Nothing(_) | Unfollowed::Beside(_)), Ok(new)) => (written(was), new),
        (Ok(old), Ok(new)) => (old, new),
    };
    let (was, is) = match (&was, &is) {
        (Value::Object(was), Value::Object(is)) => (was, is),
        (was, is) => {
            if was != is {
                sides
                    .broken
                    .reads
                    .push(format!("{at} was `{was}`, and is `{is}`"));
            }
            return;
        }
    };
    keywords(was, is, (&was_file, &is_file), at, sides);
}

/// Compares the keywords of `was` with those of `is`, which the contracts `files` hold, as [`compare`] says.
fn keywords(
    was: &Map<String, Value>,
    is: &Map<String, Value>,
    files: (&str, &str),
    at: &str,
    sides: &mut Sides<'_>,
) {
    let (old_file, new_file) = files;
    let pair = |old, new| {
        (
            Place {
                value: old,
                file: old_file,
            },
            Place {
                value: new,
                file: new_file,
            },
        )
    };
    for (key, old) in was {
        if NOTES.contains(&key.as_str()) {
            continue;
        }
        let Some(new) = is.get(key) else {
            sides
                .broken
                .reads
                .push(format!("{at} no longer says `{key}`"));
            continue;
        };
        match (key.as_str(), old, new) {
            ("properties" | "$defs", Value::Object(old), Value::Object(new)) => {
                for (name, old) in old {
                    let at = format!("{at}, `{name}`");
                    match new.get(name) {
                        Some(new) => {
                            let (old, new) = pair(old, new);
                            compare(old, new, &at, sides);
                        }
                        None => sides.broken.reads.push(format!("{at} is gone")),
                    }
                }
            }
            ("x-known-values", Value::Object(old), Value::Object(new)) => {
                for name in old.keys().filter(|name| !new.contains_key(*name)) {
                    sides
                        .broken
                        .reads
                        .push(format!("{at} no longer knows the value `{name}`"));
                }
            }
            ("x-permissions", Value::Object(old), Value::Object(new)) => {
                permissions(at, old, new, &mut sides.broken);
            }
            ("required", Value::Array(old), Value::Array(new)) => {
                for name in old.iter().filter(|name| !new.contains(name)) {
                    sides.broken.reads.push(format!("{at} may now lack {name}"));
                }
                let added = new.iter().filter(|name| !old.contains(name));
                required(at, added, &mut sides.broken);
            }
            ("anyOf" | "oneOf" | "allOf", Value::Array(old), Value::Array(new))
                if old.len() == new.len() =>
            {
                for (old, new) in old.iter().zip(new) {
                    let (old, new) = pair(old, new);
                    compare(old, new, at, sides);
                }
            }
            ("items" | "additionalProperties", ..) => {
                let (old, new) = pair(old, new);
                compare(old, new, &format!("{at}, each of it"), sides);
            }
            _ if old != new => {
                sides
                    .broken
                    .reads
                    .push(format!("{at} said `{key}` of `{old}`, and says `{new}`"));
            }
            _ => {}
        }
    }
    // A type that required nothing says no `required`, so the loop above meets none.
    if let (None, Some(Value::Array(new))) = (was.get("required"), is.get("required")) {
        required(at, new.iter(), &mut sides.broken);
    }
    added(was, is, new_file, at, sides);
}

/// Adds to what `sides` found each place that `is` holds and `was` does not, in a keyword read deeper or as a field or a definition, which the check cannot follow, as [`unread`] finds them: a place with no older side is refused where it stands. `file` is the contract that holds `is`.
fn added(
    was: &Map<String, Value>,
    is: &Map<String, Value>,
    file: &str,
    at: &str,
    sides: &mut Sides<'_>,
) {
    for (key, new) in is {
        let found = match (key.as_str(), was.get(key), new) {
            (key, None, _) if DEEPER.contains(&key) => {
                let alone = Map::from_iter([(key.to_owned(), new.clone())]);
                unread(&Value::Object(alone), file, at, sides.is)
            }
            ("properties" | "$defs", Some(Value::Object(old)), Value::Object(new)) => new
                .iter()
                .filter(|(name, _)| !old.contains_key(*name))
                .flat_map(|(name, inner)| unread(inner, file, &format!("{at}, `{name}`"), sides.is))
                .collect(),
            _ => Vec::new(),
        };
        sides.broken.uncompared.extend(found);
    }
}

/// Adds to `broken` each permission that `was` published and `is` does not, or publishes with other facts, at the place `at`; a permission added is growth.
fn permissions(at: &str, was: &Map<String, Value>, is: &Map<String, Value>, broken: &mut Broken) {
    for (name, facts) in was {
        let lost = match is.get(name) {
            None => format!("{at} no longer publishes the permission `{name}`"),
            Some(now) if now != facts => {
                format!("{at} said of the permission `{name}` `{facts}`, and says `{now}`")
            }
            Some(_) => continue,
        };
        broken.reads.push(lost);
    }
}

/// Returns the reference that the schema at `place` makes, where it makes one.
fn reference(place: Place<'_>) -> Option<&str> {
    place.value.get("$ref")?.as_str()
}

/// Returns the schema at `place` as a reader sees it, and the contract that holds what it names: each reference followed, in the file or to another contract of `folder`, and the keywords beside a reference over those of what it names. Or it says why it is not followed: the reference names nothing, or a keyword beside it that is read deeper holds a reference of its own file, which it would read in another.
fn followed(place: Place<'_>, folder: &Folder) -> Result<(Value, String), Unfollowed> {
    let mut value = place.value.clone();
    let mut file = place.file.to_owned();
    for _ in 0..HOPS {
        let Some(named) = value.get("$ref").and_then(Value::as_str).map(str::to_owned) else {
            return Ok((value, file));
        };
        let (other, pointer) = named.split_once('#').unwrap_or((named.as_str(), ""));
        let other = other.trim_start_matches("./");
        if !other.is_empty() && other != file {
            let deeper = DEEPER
                .iter()
                .find(|key| value.get(**key).is_some_and(local));
            if let Some(key) = deeper {
                return Err(Unfollowed::Beside(format!(
                    "holds beside its reference `{named}` a `{key}` whose own references name no file, and would be read in `{other}`, not in `{file}`"
                )));
            }
            other.clone_into(&mut file);
        }
        let target = folder
            .get(&file)
            .and_then(|contract| contract.pointer(pointer));
        let target = match target {
            Some(Value::Object(target)) => target,
            Some(
                Value::Null
                | Value::Bool(_)
                | Value::Number(_)
                | Value::String(_)
                | Value::Array(_),
            )
            | None => {
                return Err(Unfollowed::Nothing(format!(
                    "`{named}`, which names no schema"
                )));
            }
        };
        let mut seen: Map<String, Value> = target.clone();
        if let Value::Object(near) = &value {
            let beside = near.iter().filter(|(key, _)| key.as_str() != "$ref");
            seen.extend(beside.map(|(key, said)| (key.clone(), said.clone())));
        }
        value = Value::Object(seen);
    }
    let first = reference(place).unwrap_or_default();
    Err(Unfollowed::Nothing(format!(
        "`{first}`, through more than {HOPS} references in a row"
    )))
}

/// Returns each place of `schema`, which the contract `file` holds, that [`followed`] cannot follow in `folder`, at any depth that the comparison reads; `at` names the place as [`compare`] does.
fn unread(schema: &Value, file: &str, at: &str, folder: &Folder) -> Vec<String> {
    let fields = match schema {
        Value::Object(fields) => fields,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => {
            return Vec::new();
        }
    };
    let here = match followed(
        Place {
            value: schema,
            file,
        },
        folder,
    ) {
        Err(Unfollowed::Beside(why)) => Some(format!("{at} {why}")),
        Ok(_) | Err(Unfollowed::Nothing(_)) => None,
    };
    let below = fields
        .iter()
        .flat_map(|(key, inner)| match (key.as_str(), inner) {
            ("properties" | "$defs", Value::Object(named)) => named
                .iter()
                .flat_map(|(name, inner)| unread(inner, file, &format!("{at}, `{name}`"), folder))
                .collect(),
            ("anyOf" | "oneOf" | "allOf", Value::Array(items)) => items
                .iter()
                .flat_map(|inner| unread(inner, file, at, folder))
                .collect(),
            ("items" | "additionalProperties", _) => {
                unread(inner, file, &format!("{at}, each of it"), folder)
            }
            _ => Vec::new(),
        });
    here.into_iter().chain(below).collect()
}

/// Returns whether `value` holds, at any depth, a reference that names no file: one that is read in the file that holds it.
fn local(value: &Value) -> bool {
    match value {
        Value::Object(fields) => {
            let own = fields
                .get("$ref")
                .and_then(Value::as_str)
                .is_some_and(|named| named.starts_with('#'));
            own || fields.values().any(local)
        }
        Value::Array(items) => items.iter().any(local),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => false,
    }
}

/// Adds to `broken` that the type at `at` now requires each of `names`, which a writer of the older shape may leave out.
fn required<'a>(at: &str, names: impl Iterator<Item = &'a Value>, broken: &mut Broken) {
    for name in names {
        let name = name
            .as_str()
            .map_or_else(|| name.to_string(), str::to_owned);
        broken.writes.push(format!("{at} now requires `{name}`"));
    }
}
