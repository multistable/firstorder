// SPDX-License-Identifier: Apache-2.0
//! How a plan is read: from TOML, as a person writes one, and from JSON, in the shape that `contracts/plan.json` publishes.
//!
//! The reading refuses what the shape alone shows to be wrong, as `plan_shape`, at the line and the column where it stopped: a key that a plan does not hold, a card's headline or acceptance block among them, a value of the wrong form, and a shape of a brief other than the second. What the values mean is the board's to judge.

use std::num::NonZeroU32;

use serde_json::{Map, Value};

use crate::board::plan::Plan;
use crate::policy::Location;
use crate::{Code, Refusal};

impl Plan {
    /// Reads the plan that `text` writes in TOML.
    ///
    /// # Errors
    ///
    /// Refuses the text `plan_shape`, at the line and the column where the reading stopped, where it is no TOML of a plan's shape.
    pub fn from_toml(text: &str) -> Result<Self, Box<Refusal>> {
        toml::from_str(text).map_err(|error| {
            let location = error
                .span()
                .and_then(|span| Location::in_text(text, span.start))
                .unwrap_or(Location::Whole);
            Box::new(shape(error.message(), &location))
        })
    }

    /// Reads the plan that `text` writes in JSON.
    ///
    /// # Errors
    ///
    /// Refuses the text `plan_shape`, at the line and the column where the reading stopped, where it is no JSON of a plan's shape.
    pub fn from_json(text: &str) -> Result<Self, Box<Refusal>> {
        serde_json::from_str(text).map_err(|error| {
            let at = |n: usize| u32::try_from(n).ok().and_then(NonZeroU32::new);
            let location = match (at(error.line()), at(error.column())) {
                (Some(line), Some(column)) => Location::Text { line, column },
                (None, _) | (_, None) => Location::Whole,
            };
            // The reader's words end with where it stopped, which the details say.
            let said = error.to_string();
            let said = said
                .rsplit_once(" at line ")
                .map_or(said.as_str(), |(said, _)| said);
            Box::new(shape(said, &location))
        })
    }
}

/// Returns the refusal `plan_shape` of a text whose reading stopped at `location`, saying `said`, the reader's words.
fn shape(said: &str, location: &Location) -> Refusal {
    let said = said.trim().trim_end_matches('.');
    problem(
        Code::PlanShape,
        &format!("The text does not read as a plan: {said}."),
        location,
    )
}

/// Returns the refusal of `code` that `message` words, of a plan at `location`, which its details say: where its text stopped reading, or the value that is refused, by its JSON pointer.
#[must_use]
pub fn problem(code: Code, message: &str, location: &Location) -> Refusal {
    let details = match serde_json::to_value(location) {
        Ok(Value::Object(details)) => details,
        Ok(
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_),
        )
        | Err(_) => Map::new(),
    };
    Refusal::new(code, message).with_details(details)
}
