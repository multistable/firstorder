// SPDX-License-Identifier: Apache-2.0
//! Why a form does not take a line, as a value: its sentence and its facts, which a usage refusal says.

use serde_json::{Map, Value};

use super::{Either, Written};

/// Why a form does not take a line: what a usage refusal says, with its facts. None holds a value that a word gave, which may be a secret, as a database's address with its password, but in one case: a value that nothing, a lower-case letter or `-` joins to a flag that the form lacks cannot be told from the flag's name, and is said back. A flag of the form is named by its name alone, whatever joins a value to it, and a value outside its choice is said to be so, never written again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Unread {
    /// A word is no UTF-8 text.
    NotText,
    /// The line gives this many words by place, and the form takes fewer or more.
    Places(usize),
    /// The words that should name a command are a group's: these, which are the program's own.
    Group(String),
    /// The words that should name a command name none: the commands closest to them, best first; none where none is close.
    NoSuchCommand(Vec<&'static str>),
    /// A word that opens with `--` is none of the form's flags, nor `--help`.
    NoSuchFlag {
        /// The word, as given, up to the first character that is no lower-case letter and no `-`: the flag's name, and never a value that such a character joins to it. A value that nothing, a lower-case letter or `-` joins to it cannot be told from the name, and is said back.
        given: String,
        /// The form's flags, and `--help`, that are closest to it, best first; none where none is close.
        closest: Vec<&'static str>,
    },
    /// A flag of the form is given a value in one word with it, whatever parts the two or nothing, where the form takes its value as the next word, or takes it alone; or `--help` is, which every form takes alone.
    Joined {
        /// The flag, by its name.
        flag: &'static str,
        /// Whether the flag stands alone, and takes no value.
        alone: bool,
    },
    /// A flag is given twice.
    Twice(&'static str),
    /// A flag that takes a value is the last word, with none after it.
    NoValue(&'static str),
    /// A value is none of its declared choice's.
    NotOneOf {
        /// What the value was given for: a word by place, by what it names, or a flag.
        what: &'static str,
        /// Each value of the choice, in its order.
        valid: Vec<String>,
    },
    /// A value is not written as the form holds it to be.
    NotWritten {
        /// What the value was given for: a word by place, by what it names, or a flag.
        what: &'static str,
        /// How such a value is written.
        written: &'static str,
    },
    /// A flag that the form requires is not given.
    Missing(&'static str),
    /// Neither flag of the form's either is given.
    Neither(Either),
    /// Both flags of the form's either are given.
    Both(Either),
}

impl Written {
    /// Returns why a form does not take a word that is not written so, given for `what`: a word by place, by what it names, or a flag. It holds no part of the word.
    pub(crate) const fn unread(self, what: &'static str) -> Unread {
        Unread::NotWritten {
            what,
            written: self.as_written,
        }
    }
}

impl Unread {
    /// Returns what went wrong with the words given to `command`, in a sentence.
    pub(crate) fn message(&self, command: &str) -> String {
        match self {
            Self::NotText => format!("This line gives `{command}` a word that is no UTF-8 text."),
            Self::Places(count) => format!(
                "This line gives `{command}` {count} words by place, a number that it does not take."
            ),
            Self::Group(group) => format!(
                "`{group}` is a group of commands, and `{command}` takes the words of one command."
            ),
            Self::NoSuchCommand(_) => {
                format!("This line gives `{command}` words that name no command.")
            }
            Self::NoSuchFlag { given, closest: _ } => {
                format!("`{command}` takes no flag `{given}`.")
            }
            Self::Joined { flag, alone: false } => format!(
                "This line gives `{flag}` its value in one word with it, and `{command}` takes it as the next word."
            ),
            Self::Joined { flag, alone: true } => format!(
                "This line gives `{flag}` a value in one word with it, and `{command}` takes it alone."
            ),
            Self::Twice(flag) => {
                format!("This line gives `{flag}` twice, and `{command}` takes each flag once.")
            }
            Self::NoValue(flag) => {
                format!("This line gives `{flag}` no value, and `{command}` takes one after it.")
            }
            Self::NotOneOf { what, valid: _ } => {
                format!("This line gives `{what}` a value that `{command}` does not take for it.")
            }
            Self::NotWritten { what, written } => {
                format!("This line gives `{what}` a value that is not written `{written}`.")
            }
            Self::Missing(flag) => {
                format!("This line gives `{command}` no `{flag}`, which it takes always.")
            }
            Self::Neither(Either {
                name: _,
                one,
                other,
            }) => format!(
                "This line gives `{command}` neither `{one}` nor `{other}`, and it takes one of them."
            ),
            Self::Both(Either {
                name: _,
                one,
                other,
            }) => format!(
                "This line gives `{command}` both `{one}` and `{other}`, and it takes one of them alone."
            ),
        }
    }

    /// Returns the facts that the message names, each under its key: `closest` and `valid` among them, as lists.
    pub(crate) fn details(&self) -> Map<String, Value> {
        let facts = match self {
            Self::NotText => Vec::new(),
            Self::Places(count) => vec![("places", Value::from(*count))],
            Self::Group(group) => vec![("group", Value::from(group.as_str()))],
            Self::NoSuchCommand(closest) => vec![("closest", Value::from(closest.clone()))],
            Self::NoSuchFlag { given, closest } => vec![
                ("flag", Value::from(given.as_str())),
                ("closest", Value::from(closest.clone())),
            ],
            Self::Joined { flag, alone: _ }
            | Self::Twice(flag)
            | Self::NoValue(flag)
            | Self::Missing(flag) => {
                vec![("flag", Value::from(*flag))]
            }
            Self::NotOneOf { what, valid } => vec![
                ("argument", Value::from(*what)),
                ("valid", Value::from(valid.clone())),
            ],
            Self::NotWritten { what, written } => vec![
                ("argument", Value::from(*what)),
                ("written", Value::from(*written)),
            ],
            Self::Neither(either) | Self::Both(either) => {
                vec![("flags", Value::from(vec![either.one, either.other]))]
            }
        };
        facts
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect()
    }
}
