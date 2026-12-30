// SPDX-License-Identifier: Apache-2.0
//! The policy in force, told whole: its number, and the text of each file that it keeps.
//!
//! The files are the texts that were given and no other form of them, so that what is answered is the policy as it was kept, and nothing is translated on the way back. Written to a folder, `policy check` and `org create` take it where the program that reads it finds that it holds, and otherwise say each problem.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::PolicyNumber;
use crate::policy::default_policy;
use crate::sample::Sample;

/// The policy in force, whole: what an organisation runs by, as it was written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PolicyWhole {
    /// The number of the policy, by which each line of the log names the policy that judged it.
    pub number: PolicyNumber,
    /// The text of each file of the policy, under the file's name, as `board.toml`: as it was written, its comments among it. A file that was never given is absent.
    pub files: BTreeMap<String, String>,
}

impl Sample for PolicyWhole {
    /// Returns the first policy of an organisation that was given none: the default one, whose files hold comments, and which leaves out three.
    fn samples() -> Vec<Self> {
        vec![Self {
            number: PolicyNumber::new(NonZeroU32::MIN),
            files: default_policy(),
        }]
    }
}
