// SPDX-License-Identifier: Apache-2.0
//! The committed files that are written from the types of this crate.
//!
//! Other languages read these files and never the Rust source, so a committed file that differs from its type would tell them something false. Writing and checking share one answer, [`Generated::stale`]: the example `schemas` writes the files, and the tests ask whether one is stale.

use schemars::JsonSchema;
use schemars::generate::SchemaSettings;

use crate::{CaseAnswers, Description, Envelope};

/// A file that is written from a type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Generated {
    /// Where the file stands, from the repository's root.
    pub path: &'static str,
    /// What it holds, as the type stands now.
    pub text: String,
}

impl Generated {
    /// Returns whether the `committed` text, or none where the file does not exist, is not what the type says now.
    #[must_use]
    pub fn stale(&self, committed: Option<&str>) -> bool {
        committed != Some(self.text.as_str())
    }
}

/// Returns every file that is written from the types of this crate.
#[must_use]
pub fn generated() -> Vec<Generated> {
    vec![
        Generated {
            path: "contracts/describe.json",
            text: schema::<Envelope<Description>>(),
        },
        Generated {
            path: "contracts/dev-cases.json",
            text: schema::<Envelope<CaseAnswers>>(),
        },
    ]
}

/// Returns the JSON Schema of `T` as it is written, of the 2020-12 draft, as a file holds it.
fn schema<T: JsonSchema>() -> String {
    let schema = SchemaSettings::draft2020_12()
        .for_serialize()
        .into_generator()
        .into_root_schema_for::<T>();
    format!("{:#}\n", schema.to_value())
}
