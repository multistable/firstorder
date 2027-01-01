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
    /// Each flag that it takes, anywhere after its words: once, or, where it is `repeated`, once for each value. `--help`, which every command takes, is not among them. Empty where it takes no other.
    pub flags: Vec<CommandFlag>,
    /// The two of its flags of which a line gives one, and never both. Absent where it has no such flags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub either: Option<CommandEither>,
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
    /// Returns one command that takes a word by place, one of two flags and one flag again and again, whose parts each leave out what another gives.
    pub(crate) fn sample() -> Self {
        let flag = |name: &str, written: Option<&str>| CommandFlag {
            name: name.to_owned(),
            takes_value: true,
            required: false,
            repeated: false,
            valid: None,
            written: written.map(str::to_owned),
        };
        Self {
            words: "card tie".to_owned(),
            says: "Tie a card to another.".to_owned(),
            given: "and a kind, with `--card` or `--pull`, and `--reason` once for each reason"
                .to_owned(),
            places: vec![CommandPlace {
                name: "kind".to_owned(),
                what: None,
                required: true,
                repeated: false,
                valid: Some(vec!["duplicate".to_owned()]),
                written: None,
            }],
            flags: vec![
                flag("--card", None),
                flag("--pull", Some("owner/name#number")),
                CommandFlag {
                    repeated: true,
                    ..flag("--reason", None)
                },
            ],
            either: Some(CommandEither {
                name: "target".to_owned(),
                one: "--card".to_owned(),
                other: "--pull".to_owned(),
            }),
            effect: Effect::Writes,
            reversible: true,
            external: false,
            level: Level::Zero,
            examples: vec!["firstorder card tie duplicate --card ABC-1".to_owned()],
        }
    }
}

/// One word that a command takes by place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CommandPlace {
    /// The name under which an answer gives the word among its arguments, as `card`; words that it gives as a list stand under that name in the plural, as `pulls` for `pull`. A refusal names the place by what the word names, which may be another word, as `role` for `to`.
    pub name: String,
    /// What the word names, by which a refusal names the place, as `role` for `to`. Absent where it is the `name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub what: Option<String>,
    /// Whether a line must give it.
    pub required: bool,
    /// Whether a line may give more than one word for it.
    pub repeated: bool,
    /// The only values that it takes, in their order. Absent where it takes others.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid: Option<Vec<String>>,
    /// How it must be written, as `owner/name#number`. Absent where the command's form declares none: the command may still refuse a value that does not read.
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
    /// Whether a line may give it again, each time with one more value. Absent where a line gives it once.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub repeated: bool,
    /// The only values that it takes, in their order. Absent where it takes others, or none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid: Option<Vec<String>>,
    /// How its value must be written, as `owner/name#number`. Absent where the command's form declares none: the command may still refuse a value that does not read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub written: Option<String>,
}

/// Two flags of a command, of which a line gives one, and never both.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CommandEither {
    /// What the two say between them, as an answer prints the one given under `args`.
    pub name: String,
    /// The first of the two, by its name.
    pub one: String,
    /// The other, by its name.
    pub other: String,
}
