// SPDX-License-Identifier: Apache-2.0
//! Why a form does not take a line, as a value: its sentence and its facts, which a usage refusal says; the flags that a line gives together or not at all, or never beside one value of another; and the fields of a value of JSON that the program does not read.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use super::{Choice, Either, Flag, Form, Given, Takes, Values, Written};

/// Why a form does not take a line: what a usage refusal says, with its facts. None holds a value that a word gave, which may be a secret, as a database's address with its password, but in two cases: a value that nothing, a lower-case letter or `-` joins to a flag that the form lacks cannot be told from the flag's name, and is said back; and a value that the form itself names, as [`Unread::Barred`] holds one, is written as the form has it. A flag of the form is named by its name alone, whatever joins a value to it, and a value outside its choice is said to be so, never written again.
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
    /// A flag is given twice that a line gives once.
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
        /// Where a caller finds one, where the form says it.
        found: Option<&'static str>,
    },
    /// A flag that the form requires is not given.
    Missing(&'static str),
    /// A flag that the form requires is not given, and the form says what to run instead of such a line.
    NoneOf {
        /// The flag.
        flag: &'static str,
        /// Each value of the flag's choice, in its order; none where it takes no choice.
        valid: Vec<String>,
        /// What to run instead, as a fix says it after `or`.
        instead: &'static str,
    },
    /// Neither flag of the form's either is given.
    Neither(Either),
    /// Both flags of the form's either are given.
    Both(Either),
    /// The first flag is given, and the second is not, which a line gives together with it or not at all.
    Apart(&'static str, &'static str),
    /// A flag is given beside a value of another that bars it.
    Barred {
        /// The flag that is barred.
        flag: &'static str,
        /// The other flag.
        other: &'static str,
        /// The other's value, which the form names, and so no value that a line alone gave.
        value: &'static str,
    },
}

impl Flag {
    /// Returns this flag as one that a line must give, or else run `instead`, as the fix of a line that leaves it out says it after `or`.
    pub(crate) const fn required_or(self, instead: &'static str) -> Self {
        Self {
            instead: Some(instead),
            ..self.required()
        }
    }

    /// Returns why a form that requires this flag does not take a line that leaves it out.
    pub(crate) fn left_out(&self) -> Unread {
        let Some(instead) = self.instead else {
            return Unread::Missing(self.name);
        };
        let valid = match self.takes {
            Takes::Value(Values::OneOf(choice)) => (choice.valid)(),
            Takes::Nothing | Takes::Value(Values::Any | Values::Withheld | Values::Written(_)) => {
                Vec::new()
            }
        };
        Unread::NoneOf {
            flag: self.name,
            valid,
            instead,
        }
    }

    /// Returns this flag as one that a line gives together with the flag `other`, or gives neither: each of the two names the other so. Of three that go together each names the next, and the last the first, so that a line which gives any gives them all.
    pub(crate) const fn together_with(self, other: &'static str) -> Self {
        Self {
            together: Some(other),
            ..self
        }
    }

    /// Returns this flag as one that no line gives beside the flag `other` with the value `value`.
    pub(crate) const fn not_with(self, other: &'static str, value: &'static str) -> Self {
        Self {
            barred: Some((other, value)),
            ..self
        }
    }
}

impl Form {
    /// Holds a line that gave the flags that `gave` says to each flag of this form that stands together with another.
    ///
    /// # Errors
    ///
    /// The first flag given without the one that it stands together with, and that one.
    pub(super) fn held_together(&self, gave: impl Fn(&str) -> bool) -> Result<(), Unread> {
        let apart = |flag: &Flag| {
            let other = flag.together?;
            (gave(flag.name) && !gave(other)).then_some(Unread::Apart(flag.name, other))
        };
        self.flags.iter().find_map(apart).map_or(Ok(()), Err)
    }

    /// Holds a line that gave `given` to each flag of this form that a value of another bars.
    ///
    /// # Errors
    ///
    /// The first flag given beside the value that bars it, with that value and its flag.
    pub(super) fn held_apart(&self, given: &Given<'_>) -> Result<(), Unread> {
        let barred = |flag: &Flag| {
            let (other, value) = flag.barred?;
            let both = given.gave(flag.name) && given.value(other) == Some(value);
            both.then_some(Unread::Barred {
                flag: flag.name,
                other,
                value,
            })
        };
        self.flags.iter().find_map(barred).map_or(Ok(()), Err)
    }
}

impl Choice {
    /// Returns why a form does not take a word that is none of this choice's values, given for `what`: a word by place, by what it names, or a flag. It holds no part of the word. The reader of the words refuses such a word by it, and so does each leaf that finds one.
    pub(crate) fn unread(self, what: &'static str) -> Unread {
        Unread::NotOneOf {
            what,
            valid: (self.valid)(),
        }
    }
}

impl Written {
    /// Returns why a form does not take a word that is not written so, given for `what`: a word by place, by what it names, or a flag. It holds no part of the word.
    pub(crate) const fn unread(self, what: &'static str) -> Unread {
        Unread::NotWritten {
            what,
            written: self.how,
            found: self.found,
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
                format!("This line gives `{flag}` twice, and `{command}` takes it once.")
            }
            Self::NoValue(flag) => {
                format!("This line gives `{flag}` no value, and `{command}` takes one after it.")
            }
            Self::NotOneOf { what, valid: _ } => {
                format!("This line gives `{what}` a value that `{command}` does not take for it.")
            }
            Self::NotWritten {
                what,
                written,
                found: _,
            } => {
                format!("This line gives `{what}` a value that is not written `{written}`.")
            }
            Self::Missing(flag)
            | Self::NoneOf {
                flag,
                valid: _,
                instead: _,
            } => {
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
            Self::Apart(one, other) => format!(
                "This line gives `{command}` `{one}` and no `{other}`, and it takes the two together or neither."
            ),
            Self::Barred { flag, other, value } => format!(
                "This line gives `{command}` `{flag}` beside `{other} {value}`, and it takes no `{flag}` then."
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
            Self::NotOneOf { what, valid }
            | Self::NoneOf {
                flag: what,
                valid,
                instead: _,
            } => vec![
                ("argument", Value::from(*what)),
                ("valid", Value::from(valid.clone())),
            ],
            Self::NotWritten {
                what,
                written,
                found: _,
            } => vec![
                ("argument", Value::from(*what)),
                ("written", Value::from(*written)),
            ],
            Self::Neither(either) | Self::Both(either) => {
                vec![("flags", Value::from(vec![either.one, either.other]))]
            }
            Self::Apart(one, other)
            | Self::Barred {
                flag: one,
                other,
                value: _,
            } => vec![("flags", Value::from(vec![*one, *other]))],
        };
        facts
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect()
    }
}

/// Returns the path of each field that `given`, a value of JSON that a line gives, holds and `read`, the same value as the program read it and wrote it again, lacks, as `said.ran.skipped`: what the program would drop in silence. A name that is not written as the published language writes one, in lower-case letters and `_`, is left out, since it may be a card's words; and so is a field that is null, which says nothing.
pub(crate) fn fields_unread(given: &Value, read: &Value) -> BTreeSet<String> {
    let named = |name: &str| name.chars().all(|mark| matches!(mark, 'a'..='z' | '_'));
    match (given, read) {
        (Value::Object(given), Value::Object(read)) => given
            .iter()
            .flat_map(|(name, value)| match read.get(name) {
                Some(read) => fields_unread(value, read)
                    .iter()
                    .map(|under| format!("{name}.{under}"))
                    .collect(),
                None if named(name) && !value.is_null() => vec![name.clone()],
                None => Vec::new(),
            })
            .collect(),
        (Value::Array(given), Value::Array(read)) => given
            .iter()
            .zip(read)
            .flat_map(|(given, read)| fields_unread(given, read))
            .collect(),
        (_, _) => BTreeSet::new(),
    }
}
