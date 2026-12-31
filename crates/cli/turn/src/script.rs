// SPDX-License-Identifier: Apache-2.0
//! What a scripted turn plays: a script, its steps, and the one that the program carries; and the sentence that every scripted turn says.

use serde::Deserialize;
use wire::board::Seconds;
use wire::flow::Doing;

/// What every scripted turn says of itself, whatever its script is, in its output and in its first report, so that nobody takes it for an agent's work.
pub const SENTENCE: &str =
    "No agent runs here: a script stands in for one, does no work and spends nothing.";

/// The steps that a scripted turn plays, in order, before it ends. The one that the program carries is its default.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Script {
    /// The steps.
    pub steps: Vec<Step>,
}

/// One step of a script, a closed set: in the script's file, an object that names it in the field `step`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "step", rename_all = "snake_case", deny_unknown_fields)]
pub enum Step {
    /// Reports what the turn does now.
    Report {
        /// What it does.
        doing: Doing,
    },
    /// Waits, and reports meanwhile that the turn runs.
    Wait {
        /// How long.
        seconds: Seconds,
    },
}

impl Script {
    /// Reads the script that `text`, a script's file, holds, whole, so that a step that this program does not know is found before any is played.
    ///
    /// # Errors
    ///
    /// Returns why it is none, which names a step that is not known.
    pub fn read(text: &[u8]) -> Result<Self, serde_json::Error> {
        serde_json::from_slice(text)
    }
}

impl Default for Script {
    /// Returns the script that the program carries: two reports that a script plays, which claim no work, and no wait.
    fn default() -> Self {
        let steps = [1, 2]
            .map(|n| format!("A script plays this, step {n} of 2."))
            .into_iter()
            .filter_map(|doing| Doing::try_from(doing).ok())
            .map(|doing| Step::Report { doing })
            .collect();
        Self { steps }
    }
}
