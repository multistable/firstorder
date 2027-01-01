// SPDX-License-Identifier: Apache-2.0
//! The YAML of a workflow's file, read within its bounds into values of which no map gives a key twice.
//!
//! GitHub takes a key for its text, whatever the case of its letters, and refuses a file that gives one twice. The reader of YAML refuses the same key twice too, but to YAML the number `7` and the text `'7'` are two keys, and `KEY` and `key` are. So each key is judged here as its map is read, before one of the two could take the other's place and hide what it said.
//!
//! Version 1.1 of YAML ends a line at three letters at which version 1.2 does not, and GitHub ends a line as the first does, where the reader here does as the second. So a file that holds such a letter is refused before its YAML is read: what follows the letter in a remark would be YAML to one of the two, and nothing to the other.

use std::collections::BTreeSet;
use std::fmt::{self, Formatter};
use std::ops::Range;

use serde::Deserialize;
use serde::de::{Deserializer, Error, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};
use serde_saphyr::options::{MergeKeyPolicy, Options};

use super::{DEEPEST, MOST_KEPT, MOST_TEXT, MOST_VALUES, Unreadable};

/// The letters that end a line in version 1.1 of YAML and not in version 1.2. Each is one only where it stands in the file as it is: an escape of it, such as `"\L"`, ends no line in either.
const ENDS: [char; 3] = ['\u{85}', '\u{2028}', '\u{2029}'];

/// The byte-order mark, which may stand at the head of a file and is then no part of its text.
const MARK: char = '\u{feff}';

/// The numbers that a file may hold: from the least whole number of 64 bits up to the greatest, whatever a number's own form.
const NUMBERS: Range<f64> = -9_223_372_036_854_775_808.0..18_446_744_073_709_551_616.0;

/// What a file says at one place.
struct Said(Value);

impl<'de> Deserialize<'de> for Said {
    fn deserialize<D: Deserializer<'de>>(given: D) -> Result<Self, D::Error> {
        given.deserialize_any(Reader).map(Self)
    }
}

/// Makes a value of whatever the reader of YAML finds at one place. A form that is not named here is refused, a whole number that 64 bits do not hold among them. So is a key that is nothing, a list or a map. The reader of YAML gives one thing as its text that is written as a number: a whole number in another base than ten that 128 bits do not hold.
struct Reader;

impl<'de> Visitor<'de> for Reader {
    type Value = Value;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("a value of a workflow's file")
    }

    fn visit_unit<E: Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_bool<E: Error>(self, truth: bool) -> Result<Value, E> {
        Ok(Value::from(truth))
    }

    fn visit_i64<E: Error>(self, number: i64) -> Result<Value, E> {
        Ok(Value::from(number))
    }

    fn visit_u64<E: Error>(self, number: u64) -> Result<Value, E> {
        Ok(Value::from(number))
    }

    fn visit_f64<E: Error>(self, number: f64) -> Result<Value, E> {
        // One that is not finite lies in no range, and a whole number of very many digits comes here too.
        if NUMBERS.contains(&number) {
            Ok(Value::from(number))
        } else {
            Err(E::custom("a number is past what 64 bits hold"))
        }
    }

    fn visit_str<E: Error>(self, text: &str) -> Result<Value, E> {
        Ok(Value::from(text))
    }

    fn visit_string<E: Error>(self, text: String) -> Result<Value, E> {
        Ok(Value::from(text))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut given: A) -> Result<Value, A::Error> {
        let mut several = Vec::new();
        while let Some(Said(one)) = given.next_element()? {
            several.push(one);
        }
        Ok(Value::from(several))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut given: A) -> Result<Value, A::Error> {
        let mut fields = Map::new();
        let mut keys = BTreeSet::new();
        while let Some(key) = given.next_key::<String>()? {
            if !keys.insert(key.to_lowercase()) {
                return Err(A::Error::custom("a map gives a key twice"));
            }
            let Said(one) = given.next_value()?;
            fields.insert(key, one);
        }
        Ok(Value::Object(fields))
    }
}

/// Returns the one map that `text` is.
///
/// # Errors
///
/// [`Unreadable::NoMap`] where it is none, passes a bound, or holds a letter that [`plain`] refuses.
pub(super) fn read(text: &[u8]) -> Result<Map<String, Value>, Unreadable> {
    let text = plain(text).ok_or(Unreadable::NoMap)?;
    let Said(said) =
        serde_saphyr::from_str_with_options(text, options()).map_err(|_| Unreadable::NoMap)?;
    match said {
        Value::Object(fields) => Ok(fields),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => {
            Err(Unreadable::NoMap)
        }
    }
}

/// Returns the text of the file `text` without the mark at its head, or none where it is no text, or where it holds one of [`ENDS`], or [`MARK`] anywhere else.
fn plain(text: &[u8]) -> Option<&str> {
    let text = std::str::from_utf8(text).ok()?;
    let text = text.strip_prefix(MARK).unwrap_or(text);
    (!text.contains(ENDS) && !text.contains(MARK)).then_some(text)
}

/// Returns how the YAML is read: within the bounds of a file, with no map merged into another, no tag but YAML's own, and no word such as `on` or `yes` taken for a truth value. Its errors, which nothing passes on, quote no text either.
///
/// A file within [`MOST_VALUES`] has no more aliases and anchors than values, and at most three events for each: its beginning, its end and an alias that names it. So the bounds that a file meets are the named ones, [`MOST_TEXT`] for what is copied for an alias among them. The reader's own guess at too many aliases for each anchor is off, since what they repeat is counted.
fn options() -> Options {
    let most_events = 3 * MOST_VALUES + 4;
    serde_saphyr::options! {
        budget: serde_saphyr::budget! {
            max_nodes: MOST_VALUES,
            max_total_scalar_bytes: MOST_TEXT,
            max_depth: DEEPEST,
            max_recorded_anchor_events: MOST_KEPT,
            max_recorded_anchor_bytes: MOST_TEXT,
            max_events: most_events,
            max_aliases: MOST_VALUES,
            max_anchors: MOST_VALUES,
            enforce_alias_anchor_ratio: false,
        },
        alias_limits: serde_saphyr::alias_limits! {
            max_total_replayed_events: most_events,
        },
        merge_keys: MergeKeyPolicy::Error,
        strict_booleans: true,
        reject_unsupported_tags: true,
        with_snippet: false,
    }
}
