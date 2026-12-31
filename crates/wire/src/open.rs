// SPDX-License-Identifier: Apache-2.0
//! How a set that may grow is published, and read: a set of texts, and a sum of shapes.
//!
//! In the code such a set is an enum, so that every `match` on it is whole. Outside, a reader must take a value that a newer program wrote. So the schema says no more than that the value is a text, and tells the known values three ways, none of which constrains: as the standard `examples`, which every tool reads; each with its sentence in the `description`, for a person or an agent; and under `x-known-values`, which the growth check holds, so that no known value is taken away.
//!
//! A reader keeps a value that it does not know: [`Open`] holds a case that the program knows, or one that a newer program wrote, as it came, so that a newer value never makes a line of the log unreadable. A command, which the program judges, takes the set's own type, so that a value that it does not know is refused.
//!
//! A sum whose cases carry shapes, tagged by one field with the shape under another, is published the same way, since a union that gains a case has widened what a reader must take. Its tag is any text, with the known values, and its shape any object; each known case's shape is the definition named for the case. Adding a case then adds a known value and a definition, and changes nothing that a reader already has. A sum written as one field named for its case is published as one object of one field, whose name is any text, with the known cases as its fields; and where a case is written as a word alone, as that object or any text, with the known words. Adding a case then adds a field or a known value.

use std::borrow::Cow;
use std::fmt::{self, Display, Formatter};

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value, json};

use crate::sample::Sample;

/// A value of a set that may grow, as a reader keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Open<T> {
    /// A case that this program knows.
    Known(T),
    /// A case that a newer program wrote, kept as it came, and written back the same.
    Unknown(Value),
}

/// A set that may grow, read into [`Open`].
pub trait Grows {
    /// Whether `value`, which this program could not read as a case that it knows, is written in the set's form, as a case that it does not know, rather than malformed. A set of texts takes any text.
    #[must_use]
    fn another(value: &Value) -> bool {
        value.is_string()
    }
}

/// Whether `value` is one field, whose name is not `known`, a name that this program knows: what [`Grows::another`] says of a sum whose cases are each written as one field, asked of each such name.
pub(crate) fn another_field(value: &Value, known: &str) -> bool {
    value
        .as_object()
        .is_some_and(|fields| fields.len() == 1 && !fields.contains_key(known))
}

impl<T> From<T> for Open<T> {
    fn from(known: T) -> Self {
        Self::Known(known)
    }
}

impl<T: Sample> Sample for Open<T> {
    /// Returns each sample of `T`, each a case that the program knows.
    fn samples() -> Vec<Self> {
        T::samples().into_iter().map(Self::Known).collect()
    }
}

impl<T: Serialize> Serialize for Open<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Known(known) => known.serialize(serializer),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

/// Writes a value of a set of texts as it is published, one of a newer program among them, from the one place that names it, its serialized form. One that is no text is not written, and fails.
impl<T: Serialize> Display for Open<T> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.serialize(formatter)
    }
}

impl<'de, T: DeserializeOwned + Grows> Deserialize<'de> for Open<T> {
    /// Reads a case that the program knows, keeps one in the set's form that it does not, and refuses a malformed value.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        match T::deserialize(&value) {
            Ok(known) => Ok(Self::Known(known)),
            Err(_) if T::another(&value) => Ok(Self::Unknown(value)),
            Err(error) => Err(D::Error::custom(error)),
        }
    }
}

/// An open value is published as its set is, which says that any value in the set's form may come.
impl<T: JsonSchema> JsonSchema for Open<T> {
    fn inline_schema() -> bool {
        T::inline_schema()
    }

    fn schema_name() -> Cow<'static, str> {
        T::schema_name()
    }

    fn schema_id() -> Cow<'static, str> {
        T::schema_id()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        T::json_schema(generator)
    }
}

/// Turns the schema of an enum whose cases are texts into one that takes any text, and tells the cases.
pub(crate) fn open(schema: &mut Schema) {
    let Some(serde_json::Value::Array(cases)) = schema.remove("oneOf") else {
        return;
    };
    let known: Map<String, Value> = cases
        .iter()
        .filter_map(|case| {
            let value = case.get("const")?.as_str()?;
            Some((value.to_owned(), case.get("description")?.clone()))
        })
        .collect();
    schema.insert("type".to_owned(), "string".into());
    if let Some(object) = schema.as_object_mut() {
        tell(object, known);
    }
}

/// What a reader of what the program writes does with a sum written as one field that it does not know.
pub(crate) const FIELD_KEPT: &str = "A reader that meets a field that it does not know keeps the object as it came, and decides nothing on it until a newer release knows it.";

/// Turns the schema of an enum whose cases are written as one field named for the case, as `{"member": …}`, into one object of one field of any name, whose known fields are the known cases, each with its shape and its sentence. Where some cases are written as a word alone, the schema takes that object or any text, and the text tells those words. A case that a newer program adds is then one field more, or one known value more.
pub(crate) fn open_keyed(schema: &mut Schema) {
    let Some(serde_json::Value::Array(cases)) = schema.remove("oneOf") else {
        return;
    };
    let mut words = Map::new();
    let mut fields = Map::new();
    for case in &cases {
        let sentence = case.get("description").cloned().unwrap_or_default();
        if let Some(word) = case.get("const").and_then(Value::as_str) {
            words.insert(word.to_owned(), sentence.clone());
        }
        let own = case.get("properties").and_then(Value::as_object);
        for (name, shape) in own.into_iter().flatten() {
            let mut field = shape.clone();
            if let Some(field) = field.as_object_mut() {
                field.insert("description".to_owned(), sentence.clone());
            }
            fields.insert(name.clone(), field);
        }
    }
    let mut keyed = Map::new();
    keyed.insert("type".to_owned(), "object".into());
    keyed.insert("properties".to_owned(), fields.into());
    keyed.insert("minProperties".to_owned(), 1.into());
    keyed.insert("maxProperties".to_owned(), 1.into());
    let Some(sum) = schema.as_object_mut() else {
        return;
    };
    if words.is_empty() {
        let own = sum.get("description").and_then(Value::as_str);
        let description = own.map_or_else(
            || FIELD_KEPT.to_owned(),
            |own| format!("{own} {FIELD_KEPT}"),
        );
        sum.insert("description".to_owned(), description.into());
        sum.append(&mut keyed);
        return;
    }
    let mut word = Map::new();
    word.insert("type".to_owned(), "string".into());
    word.insert(
        "description".to_owned(),
        "A case written as a word alone, from a set that may grow.".into(),
    );
    tell(&mut word, words);
    keyed.insert(
        "description".to_owned(),
        format!("A case written as one field named for it, which holds the case's own value, from a set that may grow. {FIELD_KEPT}").into(),
    );
    sum.insert("anyOf".to_owned(), json!([word, keyed]));
}

/// Tells the schema of a set of names, which takes any name, the names that the program knows, `named`, each with its sentence.
pub(crate) fn known(schema: &mut Schema, named: &[(&str, &str)]) {
    let named: Map<String, Value> = named
        .iter()
        .map(|(value, sentence)| ((*value).to_owned(), Value::from(*sentence)))
        .collect();
    if let Some(object) = schema.as_object_mut() {
        tell(object, named);
    }
}

/// What comes before the known values in a set's description.
pub(crate) const KNOWN: &str = "Known values: ";

/// Tells the set that may grow `schema` its known values, `known`, each with its sentence: as `examples`, in its `description`, and as `x-known-values`.
fn tell(schema: &mut Map<String, Value>, known: Map<String, Value>) {
    let listed: Vec<String> = known
        .iter()
        .map(|(value, sentence)| format!("`{value}`: {}", sentence.as_str().unwrap_or_default()))
        .collect();
    let listed = format!("{KNOWN}{}", listed.join(" "));
    let description = match schema.get("description").and_then(Value::as_str) {
        Some(own) => format!("{own} {listed}"),
        None => listed,
    };
    schema.insert("description".to_owned(), description.into());
    let examples: Vec<Value> = known.keys().cloned().map(Value::from).collect();
    schema.insert("examples".to_owned(), examples.into());
    schema.insert("x-known-values".to_owned(), known.into());
}

/// Turns the union at the top of `root`, a sum tagged by the field `tag` with each case's shape under `content`, into one object whose `tag` is any text and whose `content` is any object, and tells the cases.
pub(crate) fn open_tagged(root: &mut Map<String, Value>, tag: &str, content: &str) {
    let known = by_case(root, tag, content);
    let property = |text: String| {
        let mut schema = Map::new();
        schema.insert("type".to_owned(), text.into());
        schema
    };
    let mut tagged = property("string".to_owned());
    tagged.insert(
        "description".to_owned(),
        format!("Which case this is, from a set that may grow. The definition named for it is what `{content}` holds.").into(),
    );
    tell(&mut tagged, known);
    let mut shape = property("object".to_owned());
    shape.insert(
        "description".to_owned(),
        format!("The case's own fields, as the definition named for its `{tag}` says.").into(),
    );
    if let Some(Value::Object(properties)) = root.get_mut("properties") {
        properties.insert(tag.to_owned(), tagged.into());
        properties.insert(content.to_owned(), shape.into());
    }
    if let Some(Value::Array(required)) = root.get_mut("required") {
        required.extend([Value::from(tag), Value::from(content)]);
    }
}

/// Turns the definition `name` of `root`, a sum tagged by the field `tag` with each case's value under `content`, into one object whose `tag` is any text and whose `content` may be any value, and tells the cases. Each case's value gets a definition named for the sum and the case, as `Target.card`.
///
/// A case's value is copied, not moved, since a definition that it refers to may be another shape's too.
pub(crate) fn open_within(root: &mut Map<String, Value>, name: &str, tag: &str, content: &str) {
    let Some(definitions) = root.get_mut("$defs").and_then(Value::as_object_mut) else {
        return;
    };
    let Some(mut sum) = definitions.get(name).and_then(Value::as_object).cloned() else {
        return;
    };
    let Some(serde_json::Value::Array(cases)) = sum.shift_remove("oneOf") else {
        return;
    };
    let mut known = Map::new();
    for case in cases {
        let Some(form) = case
            .pointer(&format!("/properties/{tag}/const"))
            .and_then(Value::as_str)
        else {
            continue;
        };
        known.insert(
            form.to_owned(),
            case.get("description").cloned().unwrap_or_default(),
        );
        let value = case
            .pointer(&format!("/properties/{content}"))
            .cloned()
            .unwrap_or_default();
        definitions.insert(format!("{name}.{form}"), value);
    }
    let mut tagged = Map::new();
    tagged.insert("type".to_owned(), "string".into());
    tagged.insert(
        "description".to_owned(),
        format!("Which case this is, from a set that may grow. The definition named `{name}.` and the case is what `{content}` holds.").into(),
    );
    tell(&mut tagged, known);
    let mut properties = Map::new();
    properties.insert(tag.to_owned(), tagged.into());
    properties.insert(
        content.to_owned(),
        json!({ "description": format!("The case's own value, as the definition named for the sum and its `{tag}` says.") }),
    );
    sum.insert("type".to_owned(), "object".into());
    sum.insert("properties".to_owned(), properties.into());
    sum.insert("required".to_owned(), json!([tag, content]));
    definitions.insert(name.to_owned(), sum.into());
}

/// Turns the definition `name` of `root`, a sum tagged by its field `tag` beside the case's other fields, into one object whose `tag` is any text, and tells the cases. Each case's other fields get a definition named for the sum and the case, as `Holder.person`.
pub(crate) fn open_inside(root: &mut Map<String, Value>, name: &str, tag: &str) {
    let Some(definitions) = root.get_mut("$defs").and_then(Value::as_object_mut) else {
        return;
    };
    let Some(mut sum) = definitions.get(name).and_then(Value::as_object).cloned() else {
        return;
    };
    let Some(serde_json::Value::Array(cases)) = sum.shift_remove("oneOf") else {
        return;
    };
    let mut known = Map::new();
    for mut case in cases {
        let Some(value) = case
            .pointer(&format!("/properties/{tag}/const"))
            .and_then(Value::as_str)
            .map(str::to_owned)
        else {
            continue;
        };
        known.insert(
            value.clone(),
            case.get("description").cloned().unwrap_or_default(),
        );
        let Some(shape) = case.as_object_mut() else {
            continue;
        };
        shape.shift_remove("description");
        if let Some(Value::Object(fields)) = shape.get_mut("properties") {
            fields.shift_remove(tag);
            if fields.is_empty() {
                shape.shift_remove("properties");
            }
        }
        if let Some(Value::Array(required)) = shape.get_mut("required") {
            required.retain(|field| field != tag);
            if required.is_empty() {
                shape.shift_remove("required");
            }
        }
        definitions.insert(format!("{name}.{value}"), case);
    }
    let mut tagged = Map::new();
    tagged.insert("type".to_owned(), "string".into());
    tagged.insert(
        "description".to_owned(),
        format!("Which case this is, from a set that may grow. The definition named `{name}.` and the case states the case's other fields.").into(),
    );
    tell(&mut tagged, known);
    let mut properties = Map::new();
    properties.insert(tag.to_owned(), tagged.into());
    sum.insert("type".to_owned(), "object".into());
    sum.insert("properties".to_owned(), properties.into());
    sum.insert("required".to_owned(), json!([tag]));
    definitions.insert(name.to_owned(), sum.into());
}

/// Takes the union at the top of `root` away, gives the shape of each of its cases a definition named for the case, and returns the cases, each with its sentence.
///
/// A case's shape that is a definition already is moved to its new name. Nothing else refers to it, since it is the shape of that case alone.
pub(crate) fn by_case(
    root: &mut Map<String, Value>,
    tag: &str,
    content: &str,
) -> Map<String, Value> {
    let mut known = Map::new();
    let Some(serde_json::Value::Array(cases)) = root.shift_remove("oneOf") else {
        return known;
    };
    for case in cases {
        let Some(name) = case
            .pointer(&format!("/properties/{tag}/const"))
            .and_then(Value::as_str)
        else {
            continue;
        };
        let shape = case
            .pointer(&format!("/properties/{content}"))
            .cloned()
            .unwrap_or_default();
        known.insert(
            name.to_owned(),
            case.get("description").cloned().unwrap_or_default(),
        );
        let Some(definitions) = root.get_mut("$defs").and_then(Value::as_object_mut) else {
            continue;
        };
        let defined = shape
            .get("$ref")
            .and_then(Value::as_str)
            .and_then(|reference| reference.strip_prefix("#/$defs/"))
            .map(str::to_owned);
        let definition = defined
            .and_then(|old| definitions.shift_remove(&old))
            .unwrap_or(shape);
        definitions.insert(name.to_owned(), definition);
    }
    known
}
