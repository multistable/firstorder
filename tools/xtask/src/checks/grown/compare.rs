// SPDX-License-Identifier: Apache-2.0
//! Two sides of a published schema, compared keyword by keyword: what the newer one takes away, retypes or newly requires.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use super::Broken;
use super::references::{DEEPER, Folder, Place, Unfollowed, followed, reference, unread};

/// The two sides of the comparison, and what it has found.
pub(super) struct Sides<'a> {
    /// The contract compared, whose own definitions are compared where they stand.
    pub(super) file: &'a str,
    /// The folder where the change starts.
    pub(super) was: &'a Folder,
    /// The folder that the change holds.
    pub(super) is: &'a Folder,
    /// The pairs of references already compared, each with the keywords beside it but for definitions and notes, so that a shape that refers to itself is compared once.
    pub(super) met: BTreeSet<(String, String)>,
    /// What it has found.
    pub(super) broken: Broken,
}

/// The keywords that say something of a shape and hold nothing of it.
pub(super) const NOTES: [&str; 5] = ["$comment", "$schema", "description", "examples", "title"];

/// Adds to what `sides` found each way in which a value of `is` may be none that a reader of `was` knows, or a value that a writer of `was` writes is one that `is` refuses, at the place `at`. Each side's reference is read as what it names, unless both make the same one, which names no file, in the contract compared, or the pair, with the same keywords beside each reference but for definitions and notes, was already compared: what it names is then compared where it stands, and what stands beside it here; one of the newer side that names nothing is a loss, and a place of the newer side that it cannot follow is refused, unless the older side held the same place, equal, and could not follow it either; one of the older side that names nothing, or that it cannot follow, is read as it is written.
pub(super) fn compare(was: Place<'_>, is: Place<'_>, at: &str, sides: &mut Sides<'_>) {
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

/// Adds to `broken` that the type at `at` now requires each of `names`, which a writer of the older shape may leave out.
fn required<'a>(at: &str, names: impl Iterator<Item = &'a Value>, broken: &mut Broken) {
    for name in names {
        let name = name
            .as_str()
            .map_or_else(|| name.to_string(), str::to_owned);
        broken.writes.push(format!("{at} now requires `{name}`"));
    }
}
