// SPDX-License-Identifier: Apache-2.0
//! A board as an object: the spec that a client writes of it, and the board in force, with each value that the spec leaves out and where it comes from.
//!
//! The values in force come from the default board that the caller hands over, never from a copy kept here, so that the program states its default policy once.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::Value;

use crate::board::{BoardId, CardType, Prefix};
use crate::object::{
    Condition, Etag, Generation, Holds, Id, InForce, ManagedBy, Manager, ManagerId, Object, Source,
};
use crate::policy::{Board, Boards, Column, Type};
use crate::sample::Sample;
use crate::{Open, Time};

/// What a client writes of a board: each field that it gives, and none that it leaves out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BoardSpec {
    /// The letters that open the keys of the board's cards, one or more capitals from A to Z; set when the board is made, and never changed. Absent where it is the id's letters, in capitals.
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "prefix_written"
    )]
    #[schemars(
        with = "Option<String>",
        regex(pattern = r"^[A-Z]+$"),
        extend("x-default-from" = "binary", "x-fixed" = true)
    )]
    pub prefix: Option<Prefix>,
    /// Whether the board is left out of the lists that show every board. Absent where the default board's word holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub hidden: Option<bool>,
    /// Whether the board is open to the whole organisation. A command of a person or an extension on a closed one, and a read of a card there, is answered as on a board that is not there, but to an admin, to whoever the policy lists as an owner, an engineer or a reporter, and to whoever is granted a role of a board there or, but a guest's, at the organisation; and the feed leaves its lines out for anyone else. Absent where the default board's word holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub open: Option<bool>,
    /// The board's columns, each with its name and its role (of a column). Absent where the default board's hold.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub columns: Option<Vec<Column>>,
    /// The types of card that the board takes, each with what the board says of it. Absent where the default board's hold.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub types: Option<BTreeMap<CardType, Type>>,
    /// How many whole days after its close a card may be taken back into work; a day is 24 hours. Absent where the default board's holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub reopen_within_days: Option<u32>,
}

/// Writes a prefix as its text.
#[expect(
    clippy::ref_option,
    reason = "serde hands the writer of a field the field as it is, by reference"
)]
fn prefix_written<S: Serializer>(
    prefix: &Option<Prefix>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match prefix {
        Some(prefix) => serializer.serialize_str(prefix.as_str()),
        None => serializer.serialize_none(),
    }
}

impl BoardSpec {
    /// Returns the board in force of the board `id` whose spec this is, where `default` is the default board, and each value that the spec leaves out, by its field's name, with where it comes from.
    ///
    /// A value that the spec gives is in force as it is, and is no default. The prefix, left out, is the id's letters in capitals; every other value left out is the default board's.
    #[must_use]
    pub fn in_force(&self, id: &Id, default: &Board) -> (Board, BTreeMap<String, InForce>) {
        let mut defaults = BTreeMap::new();
        let mut taken = |name: &str, value: Value| {
            defaults.insert(
                name.to_owned(),
                InForce {
                    value: Some(value),
                    from: Open::Known(Source::Binary),
                },
            );
        };
        let prefix = self.prefix.clone().unwrap_or_else(|| {
            let letters: String = id
                .as_str()
                .chars()
                .filter(char::is_ascii_lowercase)
                .map(|letter| letter.to_ascii_uppercase())
                .collect();
            taken("prefix", Value::from(letters.as_str()));
            Prefix::named(&letters)
        });
        let hidden = self.hidden.unwrap_or_else(|| {
            taken("hidden", Value::from(default.hidden));
            default.hidden
        });
        let open = self.open.unwrap_or_else(|| {
            taken("open", Value::from(default.open));
            default.open
        });
        let columns = self.columns.clone().unwrap_or_else(|| {
            taken("columns", written(&default.columns));
            default.columns.clone()
        });
        let types = self.types.clone().unwrap_or_else(|| {
            taken("types", written(&default.types));
            default.types.clone()
        });
        let reopen_within_days = self.reopen_within_days.unwrap_or_else(|| {
            taken(
                "reopen_within_days",
                Value::from(default.reopen_within_days),
            );
            default.reopen_within_days
        });
        let board = Board {
            id: BoardId::named(id.as_str()),
            prefix,
            hidden,
            open,
            columns,
            types,
            reopen_within_days,
        };
        (board, defaults)
    }
}

/// Returns `value` as JSON writes it.
fn written<T: Serialize>(value: &T) -> Value {
    // Columns and types of card are names, roles and flags, which are always written; the default is never taken.
    serde_json::to_value(value).unwrap_or_default()
}

impl Sample for Object<BoardSpec> {
    /// Returns a board made from its id alone, by hand, with each value in force from the default board; and a board that a Terraform workspace manages, whose spec gives its prefix and its reopen window, at its third generation, whose removal has begun.
    fn samples() -> Vec<Self> {
        let default = Boards::samples()
            .into_iter()
            .flat_map(|boards| boards.board)
            .next();
        let made = |id: &str, spec: BoardSpec| {
            let id = Id::named(id);
            let defaults = default
                .as_ref()
                .map_or_else(BTreeMap::new, |default| spec.in_force(&id, default).1);
            (id, spec, defaults)
        };
        let (id, spec, defaults) = made("main", BoardSpec::default());
        let alone = Object::new(
            id,
            Etag::new("b7c1f0"),
            Generation::FIRST,
            None,
            spec,
            defaults,
        );
        let (id, spec, defaults) = made(
            "core",
            BoardSpec {
                prefix: Some(Prefix::named("CORE")),
                hidden: None,
                open: None,
                columns: None,
                types: None,
                reopen_within_days: Some(7),
            },
        );
        let third = Generation::try_from(3).unwrap_or(Generation::FIRST);
        let mut managed = Object::new(
            id,
            Etag::new("9d02aa"),
            third,
            Some(ManagedBy {
                manager: Open::Known(Manager::Terraform),
                id: ManagerId::named("infra-main"),
            }),
            spec,
            defaults,
        );
        managed.status.conditions.push(Condition {
            condition_type: "Removing".to_owned(),
            holds: Holds::True,
            reason: "Requested".to_owned(),
            message: "Its removal has begun, and waits on what it made outside.".to_owned(),
            since: Time::sample(),
        });
        vec![alone, managed]
    }
}
