// SPDX-License-Identifier: Apache-2.0
//! What `/readyz` answers beside its status: which build the program is. The program writes the texts that it was built with, and a client reads texts of its own, as `Readiness<String>`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Sample;

/// Which build the program is, which `/readyz` answers whether or not the program is ready: the answer's status alone says whether it is. It holds nothing else, since anyone may ask.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(rename = "Readiness")]
pub struct Readiness<T = &'static str> {
    /// The program's version: of a merge's build, the merge's version, as `0.1.0-alpha.1.17`, under which its image is published; of any other, the version that its source states, as `0.1.0-alpha.1`.
    #[schemars(length(min = 1))]
    pub version: T,
    /// The commit that a merge's program was built from, by its id, forty lowercase hexadecimal digits; or `unreleased`, which no commit's id can be, of any other build, as one made on a person's machine.
    #[schemars(regex(pattern = r"^([0-9a-f]{40}|unreleased)$"))]
    pub build: T,
}

impl Readiness {
    /// Where the program answers it, by `GET`.
    pub const PATH: &'static str = "/readyz";

    /// What stands in the place of a commit where the program is no merge's build.
    pub const UNRELEASED: &'static str = "unreleased";
}

impl Sample for Readiness {
    /// Returns what a merge's build says, and what any other does.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                version: "0.1.0-alpha.1.17",
                build: "4f0c1d2e3b5a69788796a5b4c3d2e1f00f1e2d3c",
            },
            Self {
                version: "0.1.0-alpha.1",
                build: Self::UNRELEASED,
            },
        ]
    }
}
