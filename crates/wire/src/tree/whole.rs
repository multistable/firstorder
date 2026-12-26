// SPDX-License-Identifier: Apache-2.0
//! One command, whole: what `describe` says of the command that it is given.

use schemars::JsonSchema;
use serde::Serialize;

use crate::{Effect, Level};

/// One command, whole: all that a caller reads of it before running it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CommandWhole {
    /// The words that a caller types after the program's name to run it.
    pub words: String,
    /// What running it does, in one sentence.
    pub says: String,
    /// What it takes after its words, in a phrase that goes on from them, as `and one folder`.
    pub given: String,
    /// Each word that it takes by place, in their order. Empty where it takes none.
    pub places: Vec<CommandPlace>,
    /// Each flag that it takes, once and anywhere after its words. Empty where it takes none.
    pub flags: Vec<CommandFlag>,
    /// The two of its flags of which a line gives one, and never both. Absent where it takes no such pair.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pair: Option<CommandPair>,
    /// What it does to what it reaches.
    pub effect: Effect,
    /// Whether what it does can be undone.
    pub reversible: bool,
    /// Whether it reaches outside the program's own: a system that another runs, or a person.
    pub external: bool,
    /// Who meets it first.
    pub level: Level,
    /// Lines that run it, each whole, the program's name first.
    pub examples: Vec<String>,
}

impl CommandWhole {
    /// Returns one command that takes a word by place of each sort, and a flag of each, with a pair: each part leaves out what another gives.
    pub(crate) fn sample() -> Self {
        let place = |name: &str| CommandPlace {
            name: name.to_owned(),
            required: true,
            repeated: false,
            valid: None,
            written: None,
        };
        let flag = |name: &str| CommandFlag {
            name: name.to_owned(),
            takes_value: true,
            required: false,
            valid: None,
            written: None,
        };
        Self {
            words: "card tie".to_owned(),
            says: "Tie a card to others.".to_owned(),
            given: "and a role and one or more cards, with `--to` or `--from`".to_owned(),
            places: vec![
                CommandPlace {
                    valid: Some(vec!["working".to_owned(), "done".to_owned()]),
                    ..place("role")
                },
                CommandPlace {
                    repeated: true,
                    written: Some("KEY-number".to_owned()),
                    ..place("card")
                },
            ],
            flags: vec![
                flag("--to"),
                CommandFlag {
                    written: Some("KEY-number".to_owned()),
                    ..flag("--from")
                },
                CommandFlag {
                    required: true,
                    valid: Some(vec!["pull".to_owned()]),
                    ..flag("--kind")
                },
                CommandFlag {
                    takes_value: false,
                    ..flag("--quiet")
                },
            ],
            pair: Some(CommandPair {
                name: "end".to_owned(),
                one: "--to".to_owned(),
                other: "--from".to_owned(),
            }),
            effect: Effect::Writes,
            reversible: true,
            external: false,
            level: Level::Zero,
            examples: vec!["firstorder card tie done ABC-1 --kind pull --to ABC-2".to_owned()],
        }
    }
}

/// One word that a command takes by place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CommandPlace {
    /// What the word names, as an answer prints it under `args`.
    pub name: String,
    /// Whether a line must give it.
    pub required: bool,
    /// Whether a line may give more than one word for it.
    pub repeated: bool,
    /// The only values that it takes, in their order. Absent where it takes others.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid: Option<Vec<String>>,
    /// How it must be written, as `owner/name#number`. Absent where no one way is held.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub written: Option<String>,
}

/// One flag that a command takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CommandFlag {
    /// The flag, as a caller types it, with its two dashes.
    pub name: String,
    /// Whether the word after it is its value; else it stands alone.
    pub takes_value: bool,
    /// Whether a line must give it.
    pub required: bool,
    /// The only values that it takes, in their order. Absent where it takes others, or none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid: Option<Vec<String>>,
    /// How its value must be written, as `owner/name#number`. Absent where no one way is held.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub written: Option<String>,
}

/// Two flags of a command, of which a line gives one, and never both.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CommandPair {
    /// What the two say between them, as an answer prints the one given under `args`.
    pub name: String,
    /// The first of the two, by its name.
    pub one: String,
    /// The other, by its name.
    pub other: String,
}
