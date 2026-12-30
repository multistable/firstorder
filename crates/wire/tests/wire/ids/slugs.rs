// SPDX-License-Identifier: Apache-2.0
//! The ids that are slugs, an object's, a channel's, a tag's and a role's: each is read from text and from JSON as the others are, refused in the same words and held to its published definition; and no contract publishes one that the list here lacks.

use std::collections::BTreeSet;
use std::fmt::Display;
use std::str::FromStr;

use firstorder_wire::access::RoleId;
use firstorder_wire::board::{ChannelId, TagId};
use firstorder_wire::object::Id;
use firstorder_wire::{Code, Refusal, generated};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::contracts::{BOARDS, COMMANDS, EVENTS, admits, definition, schema};

/// The texts that are a slug: the shortest, the longest of 63 characters, one word, and ones with a hyphen and a digit inside or last.
pub(crate) const SLUGS: [&str; 5] = [
    "a",
    "a12345678901234567890123456789012345678901234567890123456789012",
    "maintainer",
    "night-ops",
    "ops2",
];

/// The texts that are no slug: the empty text, one character past the longest, a digit, a hyphen or a capital first, a hyphen last, a capital, an underscore or a space later, a line feed after it, and a letter of another script.
pub(crate) const NO_SLUGS: [&str; 11] = [
    "",
    "a123456789012345678901234567890123456789012345678901234567890123",
    "1admin",
    "-admin",
    "Admin",
    "admin-",
    "adMin",
    "ad_min",
    "ad min",
    "admin\n",
    "adm\u{ed}n",
];

/// The pattern that a contract gives an id that is a slug.
const PATTERN: &str = "^[a-z]([a-z0-9-]{0,61}[a-z0-9])?$";

/// An id that is a slug: how it is published, what its refusal calls it, and what its type makes of a text and of a JSON value.
struct SlugId {
    /// The name of its definition, in every contract that holds it.
    name: &'static str,
    /// A contract that holds it.
    contract: &'static str,
    /// What its refusal says that a text is no id of.
    sort: &'static str,
    /// Reads a text as the id, and writes the id as text.
    parsed: fn(&str) -> Result<String, Box<Refusal>>,
    /// Reads a JSON value as the id, and writes the id as JSON; none where it does not read.
    read: fn(Value) -> Option<Value>,
}

/// Each id that is a slug and that a contract publishes.
const SLUG_IDS: [SlugId; 4] = [
    SlugId {
        name: "Id",
        contract: BOARDS,
        sort: "object",
        parsed: parsed::<Id>,
        read: read::<Id>,
    },
    SlugId {
        name: "ChannelId",
        contract: COMMANDS,
        sort: "channel",
        parsed: parsed::<ChannelId>,
        read: read::<ChannelId>,
    },
    SlugId {
        name: "TagId",
        contract: COMMANDS,
        sort: "tag",
        parsed: parsed::<TagId>,
        read: read::<TagId>,
    },
    SlugId {
        name: "RoleId",
        contract: EVENTS,
        sort: "role",
        parsed: parsed::<RoleId>,
        read: read::<RoleId>,
    },
];

/// Reads `text` as a `T`, and returns it as it is written.
fn parsed<T: FromStr<Err = Refusal> + Display>(text: &str) -> Result<String, Box<Refusal>> {
    text.parse::<T>().map(|id| id.to_string()).map_err(Box::new)
}

/// Reads `value` as a `T`, and returns it as JSON writes it; none where it does not read.
fn read<T: DeserializeOwned + Serialize>(value: Value) -> Option<Value> {
    serde_json::from_value::<T>(value)
        .ok()
        .map(|id| serde_json::to_value(id).unwrap())
}

/// Returns where, at or below `node` at `path`, a schema's pattern is a slug's.
fn slugs(node: &Value, path: &str) -> Vec<String> {
    let below: Vec<String> = match node {
        Value::Object(fields) => fields
            .iter()
            .flat_map(|(name, field)| slugs(field, &format!("{path}/{name}")))
            .collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .flat_map(|(at, item)| slugs(item, &format!("{path}/{at}")))
            .collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Vec::new(),
    };
    (node["pattern"] == PATTERN)
        .then(|| path.to_owned())
        .into_iter()
        .chain(below)
        .collect()
}

/// Each id that is a slug is read from the same texts, refuses the same ones in the same words, and is published as it is read.
///
/// Scenario: each of [`SLUGS`] and of [`NO_SLUGS`] is read as each of [`SLUG_IDS`], from text and from JSON, and held to the id's definition in a committed contract.
///
/// Expected behavior:
/// - each of [`SLUGS`] is read, written back as it came, as text and as JSON, and admitted;
/// - each of [`NO_SLUGS`] is refused `bad_ref` from text, by a sentence that names the text and the sort of id and says what an id is; refused from JSON; and not admitted.
#[test]
fn each_id_that_is_a_slug_is_read_refused_and_published_alike() {
    for id in SLUG_IDS {
        let published = definition(&schema(id.contract), id.name);

        for text in SLUGS {
            let case = format!("{}: {text}", id.name);
            assert_eq!((id.parsed)(text).as_deref(), Ok(text), "{case}");
            assert_eq!((id.read)(json!(text)), Some(json!(text)), "{case}");
            assert!(admits(&published, &json!(text)), "{case}");
        }
        for text in NO_SLUGS {
            let case = format!("{}: {text:?}", id.name);
            let refusal = (id.parsed)(text).unwrap_err();
            assert_eq!(refusal.code(), Code::BadRef, "{case}");
            assert_eq!(
                refusal.to_string(),
                format!(
                    "`{text}` is no {}'s id: an id is a lower-case letter, then lower-case letters, digits and hyphens, the last a letter or a digit, 63 characters at most.",
                    id.sort
                ),
                "{case}"
            );
            assert_eq!((id.read)(json!(text)), None, "{case}");
            assert!(!admits(&published, &json!(text)), "{case}");
        }
    }
}

/// Each contract that holds an id that is a slug publishes it as one, the contract of a thing as it is read among them, which a plan's is.
///
/// Scenario: each contract, as the crate writes it, is searched for a definition of each of [`SLUG_IDS`].
///
/// Expected behavior:
/// - each definition found gives the slug's pattern;
/// - a tag's is found in five contracts, those of a card's view, the commands, the events, a plan and what `policy check` answers.
#[test]
fn each_contract_that_holds_an_id_that_is_a_slug_publishes_it_as_one() {
    let mut holding_a_tag = Vec::new();

    for file in generated() {
        let root = schema(&file.text);
        for id in SLUG_IDS {
            let Some(published) = root["$defs"].get(id.name) else {
                continue;
            };
            assert_eq!(published["pattern"], PATTERN, "{}: {}", file.path, id.name);
            if id.name == "TagId" {
                holding_a_tag.push(file.path);
            }
        }
    }

    holding_a_tag.sort_unstable();
    assert_eq!(
        holding_a_tag,
        [
            "contracts/card-view.json",
            "contracts/commands.json",
            "contracts/events.json",
            "contracts/plan.json",
            "contracts/policy-check.json",
        ]
    );
}

/// The contracts publish as a slug the ids of [`SLUG_IDS`] and nothing else, so that another id that is a slug is held as they are from the change that publishes it.
///
/// Scenario: each contract, as the crate writes it, is searched for the slug's pattern; then so is a schema with two planted, an id that the list does not hold and a field that is a slug with no type of its own.
///
/// Expected behavior:
/// - the pattern stands in the definition of each of [`SLUG_IDS`], and nowhere else;
/// - each planted slug is found where it stands.
#[test]
fn the_contracts_publish_no_slug_but_the_ids_that_are_listed() {
    let found: BTreeSet<String> = generated()
        .iter()
        .flat_map(|file| slugs(&schema(&file.text), ""))
        .collect();
    let listed: BTreeSet<String> = SLUG_IDS
        .iter()
        .map(|id| format!("/$defs/{}", id.name))
        .collect();
    let mut planted = schema(COMMANDS);
    planted["$defs"] = json!({
        "WebhookId": {"type": "string", "pattern": PATTERN},
        "create": {"properties": {"webhook": {"type": "string", "pattern": PATTERN}}},
    });

    assert_eq!(found, listed);
    assert_eq!(
        slugs(&planted, ""),
        ["/$defs/WebhookId", "/$defs/create/properties/webhook"]
    );
}
