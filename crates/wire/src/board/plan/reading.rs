// SPDX-License-Identifier: Apache-2.0
//! How a plan is read: from TOML, as a person writes one, and from JSON, in the shape that `contracts/plan.json` publishes.
//!
//! The reading refuses what the shape alone shows to be wrong, as `plan_shape`, with its one problem at the line and the column where it stopped: a key that a plan does not hold, a card's headline or acceptance block among them, a value of the wrong form, and a shape of a brief other than the second. What the values mean is the board's to judge.

use crate::board::plan::Plan;
use crate::{Code, Problem, Problems, Refusal};

impl Plan {
    /// Reads the plan that `text` writes in TOML.
    ///
    /// # Errors
    ///
    /// Refuses the text `plan_shape`, with its one problem at the line and the column where the reading stopped, where it is no TOML of a plan's shape.
    pub fn from_toml(text: &str) -> Result<Self, Box<Refusal>> {
        toml::from_str(text).map_err(|error| shape(Problem::of_toml(text, &error)))
    }

    /// Reads the plan that `text` writes in JSON.
    ///
    /// # Errors
    ///
    /// Refuses the text `plan_shape`, with its one problem at the line and the column where the reading stopped, where it is no JSON of a plan's shape.
    pub fn from_json(text: &str) -> Result<Self, Box<Refusal>> {
        serde_json::from_str(text).map_err(|error| shape(Problem::of_json(&error)))
    }
}

/// Returns the refusal `plan_shape` of a text that does not read as a plan, which says `problem`, its one problem, of that code.
fn shape(problem: Problem) -> Box<Refusal> {
    let problem = problem.coded(Code::PlanShape);
    Box::new(Problems::refusal(Code::PlanShape, "plan", &problem, &[]))
}
