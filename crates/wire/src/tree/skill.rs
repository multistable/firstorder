// SPDX-License-Identifier: Apache-2.0
//! What `skill show` and `skill install` answer: a skill that the program carries, whole, and where the program wrote one.

use schemars::JsonSchema;
use serde::Serialize;

use crate::Sample;

/// What `skill show` answers: a skill that the program carries, a page that teaches an agent to work by the program.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SkillShown {
    /// The skill's name, by which `skill show` is asked for it.
    pub name: String,
    /// The version of the program that carries it, as its stamp says it.
    pub version: String,
    /// The page whole, its stamp among its opening lines: byte for byte what `skill install` writes.
    pub text: String,
}

impl Sample for SkillShown {
    fn samples() -> Vec<Self> {
        vec![Self {
            name: "using-the-board".to_owned(),
            version: "1.2.3".to_owned(),
            text: "# Using the board\n".to_owned(),
        }]
    }
}

/// What `skill install` answers: the skill that it wrote, and where.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SkillInstalled {
    /// The skill's name.
    pub name: String,
    /// The file that holds it now, by its path from the folder that the command ran in.
    pub file: String,
    /// The version of the program that wrote it, as its stamp says it.
    pub version: String,
    /// The version of the program that wrote the page that stood there, which this one took the place of. Absent where no file stood there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replaced: Option<String>,
}

impl Sample for SkillInstalled {
    fn samples() -> Vec<Self> {
        let first = Self {
            name: "using-the-board".to_owned(),
            file: ".claude/skills/using-the-board/SKILL.md".to_owned(),
            version: "1.2.3".to_owned(),
            replaced: None,
        };
        let again = Self {
            replaced: Some("1.2.2".to_owned()),
            ..first.clone()
        };
        vec![first, again]
    }
}
