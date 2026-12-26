// SPDX-License-Identifier: Apache-2.0
//! The one reader of the words that follow a command's own: its words by place, and its flags, each once, from the command's closed list and in any order, before its places or after them. A flag takes a value or stands alone, a line may have to give it, and a form may take one of two flags and never both. A word by place or a flag's value may be held to a declared choice, or to the way that it is written. A line that the form does not take is read as why not, with the closest flags or the valid values as data.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;

use serde_json::{Map, Value};

/// How alike a guess must be to what was given, as a share from 0 to 1 of the longer of the two that its fewest edits of one character leave unchanged, to be among the closest.
const CLOSE: f64 = 0.6;

/// The most guesses that are given as the closest.
const MOST_CLOSE: usize = 3;

/// A closed set of values, which the type that owns the set gives, so that the choice and the code that reads its value cannot disagree.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Choice {
    /// Each value of the set, as a caller writes it, in the set's order.
    pub(crate) valid: fn() -> Vec<String>,
}

/// The way that a word is written, which the type that reads such a word gives, so that what the form holds a word to and what the leaf reads cannot disagree.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Written {
    /// How such a word is written, as a refusal says it: `owner/name#number`.
    pub(crate) as_written: &'static str,
    /// Whether a word is written so.
    pub(crate) reads: fn(&str) -> bool,
}

/// What a word by place, or a flag's value, may be.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Values {
    /// Any text, which the command's leaf reads.
    Any,
    /// Any text, which the command's leaf reads and the program never says back, as a card's words and a database's address: [`Command::args`](crate::Command::args) leaves it out, and [`Command::again`](crate::Command::again) writes a placeholder for it.
    Withheld,
    /// A path, any text that names a file or a folder, which the command's leaf reads. One that opens with `--` is given as `./--…`, since the reader takes it for a flag.
    Path,
    /// One value of a declared choice.
    OneOf(Choice),
    /// A word written as it says.
    Written(Written),
}

impl Values {
    /// Returns whether the program never says such a value back.
    pub(crate) const fn withheld(self) -> bool {
        match self {
            Self::Withheld => true,
            Self::Any | Self::Path | Self::OneOf(_) | Self::Written(_) => false,
        }
    }
}

/// One word by place: what it names, as a refusal says it, the name that it is printed under, and what it may be.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place {
    /// What it names, as a refusal says it: `folder`, `role`.
    pub(crate) what: &'static str,
    /// The name that an answer prints it under: what it names, but where a form says another.
    pub(crate) name: &'static str,
    /// What it may be.
    pub(crate) values: Values,
}

impl Place {
    /// Returns the word by place that names `what`, of any text.
    pub(crate) const fn any(what: &'static str) -> Self {
        Self {
            what,
            name: what,
            values: Values::Any,
        }
    }

    /// Returns the word by place that names `what`, a path.
    pub(crate) const fn path(what: &'static str) -> Self {
        Self {
            what,
            name: what,
            values: Values::Path,
        }
    }

    /// Returns the word by place that names `what`, one value of `choice`.
    pub(crate) const fn one_of(what: &'static str, choice: Choice) -> Self {
        Self {
            what,
            name: what,
            values: Values::OneOf(choice),
        }
    }

    /// Returns the word by place that names `what`, written as `written` says.
    pub(crate) const fn written(what: &'static str, written: Written) -> Self {
        Self {
            what,
            name: what,
            values: Values::Written(written),
        }
    }
}

/// The words that a command takes by place.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Places {
    /// These, in their order.
    These(&'static [Place]),
    /// One or more of this one.
    OneOrMore(Place),
}

impl Places {
    /// Whether a word by place is a path, which a refusal then says how to give where it opens with `--`.
    pub(crate) fn take_a_path(&self) -> bool {
        let path = |place: &Place| match place.values {
            Values::Path => true,
            Values::Any | Values::Withheld | Values::OneOf(_) | Values::Written(_) => false,
        };
        match self {
            Self::These(places) => places.iter().any(path),
            Self::OneOrMore(place) => path(place),
        }
    }
}

/// What a flag takes.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Takes {
    /// Nothing: the flag stands alone.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "the reader takes a flag that stands alone ahead of the first command that declares one, so that no such command changes the reader"
        )
    )]
    Nothing,
    /// The word after it, which may be this.
    Value(Values),
}

/// Whether a line must give a flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Need {
    /// A line may leave it out.
    Optional,
    /// A line that leaves it out is refused.
    Required,
}

/// A flag: a word that opens with `--`, which a command takes once, with a value or alone, before its words by place or after them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Flag {
    /// The flag as a caller writes it: `--policy`.
    pub(crate) name: &'static str,
    /// What it takes.
    pub(crate) takes: Takes,
    /// Whether a line must give it.
    pub(crate) need: Need,
}

impl Flag {
    /// Returns the flag `name`, which takes a value of any text, and which a line may leave out.
    pub(crate) const fn valued(name: &'static str) -> Self {
        Self {
            name,
            takes: Takes::Value(Values::Any),
            need: Need::Optional,
        }
    }

    /// Returns the flag `name`, which takes one value of `choice`, and which a line may leave out.
    pub(crate) const fn one_of(name: &'static str, choice: Choice) -> Self {
        Self {
            name,
            takes: Takes::Value(Values::OneOf(choice)),
            need: Need::Optional,
        }
    }

    /// Returns the flag `name`, which takes a value of any text, and which a line must give.
    pub(crate) const fn required(name: &'static str) -> Self {
        Self {
            need: Need::Required,
            ..Self::valued(name)
        }
    }

    /// Returns this flag with its value withheld: any text, which the program never says back.
    pub(crate) const fn withheld(self) -> Self {
        Self {
            takes: Takes::Value(Values::Withheld),
            ..self
        }
    }

    /// Returns the name that an answer prints it under, and that a placeholder of its value has: the flag with no dashes before it, and `_` for each inside: `first_token`.
    pub(crate) fn printed(&self) -> String {
        self.name.trim_start_matches('-').replace('-', "_")
    }
}

/// Two flags of a form, by their names, of which a line gives one, and never both, and the name that an answer prints the one given under. Each is a flag of the form that a line may leave out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Either {
    /// The name that an answer prints the one given under: what the two say between them, as `target`.
    pub(crate) name: &'static str,
    /// The first, as a refusal names it first.
    pub(crate) one: &'static str,
    /// The other.
    pub(crate) other: &'static str,
}

/// What a command takes after its own words: its words by place, the flags that it takes, each once, and the two of them of which it takes one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Form {
    /// The words that it takes by place.
    pub(crate) places: Places,
    /// Each flag that it takes; any other word that opens with `--` is refused.
    pub(crate) flags: &'static [Flag],
    /// The two flags of which a line gives one, where it takes such a pair.
    pub(crate) either: Option<Either>,
}

impl Form {
    /// The form of a command that takes nothing after its own words.
    pub(crate) const NOTHING: Self = Self {
        places: Places::These(&[]),
        flags: &[],
        either: None,
    };

    /// Returns whether a command of this form takes nothing after its own words.
    pub(crate) const fn takes_nothing(&self) -> bool {
        let none_by_place = match self.places {
            Places::These(places) => places.is_empty(),
            Places::OneOrMore(_) => false,
        };
        none_by_place && self.flags.is_empty()
    }
}

/// What a line gives after a command's own words, as its form reads them: its words by place, in their order, each flag given with its value, and each flag given alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Given<'a> {
    /// The words by place, in their order.
    pub(crate) places: Vec<&'a str>,
    /// Each flag given with its value.
    pub(crate) named: BTreeMap<&'a str, &'a str>,
    /// Each flag given that takes no value.
    pub(crate) alone: BTreeSet<&'a str>,
}

impl<'a> Given<'a> {
    /// Returns the value that the line gave `flag`; none where it gave it none. The reader refused a line that left out a flag that its form requires, so a leaf that finds none of such a flag refuses through the one refusal of a line that its form does not take, [`Unread::Missing`].
    pub(crate) fn value(&self, flag: &str) -> Option<&'a str> {
        self.named.get(flag).copied()
    }

    /// Returns which flag of `either` the line gave, with its value; none where it gave neither, which the reader refused, as it refused a line that gave both.
    pub(crate) fn either(&self, either: Either) -> Option<Chosen<'a>> {
        self.value(either.one)
            .map(Chosen::One)
            .or_else(|| self.value(either.other).map(Chosen::Other))
    }

    /// Returns what the line gave with `value` given to `flag` too, in the place of any that it gave it.
    pub(crate) fn with(mut self, flag: &'a str, value: &'a str) -> Self {
        self.named.insert(flag, value);
        self
    }
}

/// Which flag of a form's pair a line gave, with its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Chosen<'a> {
    /// The first of the pair.
    One(&'a str),
    /// The other.
    Other(&'a str),
}

/// Why a form does not take a line: what a usage refusal says, with its facts. None holds a value that a word gave, which may be a secret, as a database's address with its password: a flag is named by what comes before its `=`, and a value outside its choice is said to be so, never written again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Unread {
    /// A word is no UTF-8 text.
    NotText,
    /// The line gives this many words by place, and the form takes fewer or more.
    Places(usize),
    /// A word that opens with `--` is none of the form's flags.
    NoSuchFlag {
        /// The word, as given, up to its first `=`: the flag's name, and never the value that it joins.
        given: String,
        /// The form's flags that are closest to it, best first; none where none is close.
        closest: Vec<&'static str>,
    },
    /// A flag of the form is given a value after `=`, in one word, where the form takes its value as the next word, or takes it alone.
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
    /// Neither flag of the form's pair is given.
    Neither(Either),
    /// Both flags of the form's pair are given.
    Both(Either),
}

impl Unread {
    /// Returns what went wrong with the words given to `command`, in a sentence.
    pub(crate) fn message(&self, command: &str) -> String {
        match self {
            Self::NotText => format!("This line gives `{command}` a word that is no UTF-8 text."),
            Self::Places(count) => format!(
                "This line gives `{command}` {count} words by place, a number that it does not take."
            ),
            Self::NoSuchFlag { given, closest: _ } => {
                format!("`{command}` takes no flag `{given}`.")
            }
            Self::Joined { flag, alone: false } => format!(
                "This line gives `{flag}` its value after `=`, and `{command}` takes it as the next word."
            ),
            Self::Joined { flag, alone: true } => format!(
                "This line gives `{flag}` a value after `=`, and `{command}` takes it alone."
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

/// Returns what `words`, those after a command's own, give as `form` reads them; or, where it does not take them, why not.
///
/// A flag is read wherever it stands, and the word after a flag that takes a value is its value, whatever it opens with. Every other word that opens with `--` is a flag that the form does not take, a flag of the form joined to a value by `=` among them, and the rest are words by place: a path that opens with `--` is given as `./--…`.
///
/// # Errors
///
/// Why `form` does not take `words`: a word that is no UTF-8 text, a flag that it does not take, a flag joined to its value by `=`, a flag twice, a flag with no value, a value outside its choice or not written as it must be, a flag that it requires left out, neither or both of its pair, or fewer or more words by place than it takes.
pub(crate) fn reading<'a>(form: &Form, words: &'a [OsString]) -> Result<Given<'a>, Unread> {
    let words: Vec<&str> = words
        .iter()
        .map(|word| word.to_str())
        .collect::<Option<_>>()
        .ok_or(Unread::NotText)?;
    let mut given = Given::default();
    let mut rest = words.into_iter();
    while let Some(word) = rest.next() {
        let Some(flag) = form.flags.iter().find(|flag| flag.name == word) else {
            if word.starts_with("--") {
                let name = word.split_once('=').map_or(word, |(name, _)| name);
                if let Some(flag) = form.flags.iter().find(|flag| flag.name == name) {
                    return Err(Unread::Joined {
                        flag: flag.name,
                        alone: match flag.takes {
                            Takes::Nothing => true,
                            Takes::Value(_) => false,
                        },
                    });
                }
                let flags = form.flags.iter().map(|flag| (flag.name, name));
                return Err(Unread::NoSuchFlag {
                    given: name.to_owned(),
                    closest: closest(flags),
                });
            }
            given.places.push(word);
            continue;
        };
        if given.named.contains_key(flag.name) || given.alone.contains(flag.name) {
            return Err(Unread::Twice(flag.name));
        }
        match flag.takes {
            Takes::Nothing => {
                given.alone.insert(flag.name);
            }
            Takes::Value(values) => {
                let value = rest.next().ok_or(Unread::NoValue(flag.name))?;
                held(flag.name, values, value)?;
                given.named.insert(flag.name, value);
            }
        }
    }
    let count = given.places.len();
    match form.places {
        Places::These(places) if places.len() == count => {
            for (place, word) in places.iter().zip(&given.places) {
                held(place.what, place.values, word)?;
            }
        }
        Places::OneOrMore(place) if count > 0 => {
            for word in &given.places {
                held(place.what, place.values, word)?;
            }
        }
        Places::These(_) | Places::OneOrMore(_) => return Err(Unread::Places(count)),
    }
    let given_at_all = |flag: &str| given.named.contains_key(flag) || given.alone.contains(flag);
    if let Some(flag) = form
        .flags
        .iter()
        .find(|flag| flag.need == Need::Required && !given_at_all(flag.name))
    {
        return Err(Unread::Missing(flag.name));
    }
    if let Some(either) = form.either {
        match (given_at_all(either.one), given_at_all(either.other)) {
            (false, false) => return Err(Unread::Neither(either)),
            (true, true) => return Err(Unread::Both(either)),
            (true, false) | (false, true) => {}
        }
    }
    Ok(given)
}

/// Holds `word`, given for `what`, to `values`.
///
/// # Errors
///
/// A value outside its choice, with each value of the choice; or one not written as it must be, with how it is.
fn held(what: &'static str, values: Values, word: &str) -> Result<(), Unread> {
    match values {
        Values::Any | Values::Withheld | Values::Path => Ok(()),
        Values::OneOf(choice) => {
            let valid = (choice.valid)();
            if valid.iter().any(|value| value == word) {
                Ok(())
            } else {
                Err(Unread::NotOneOf { what, valid })
            }
        }
        Values::Written(written) => {
            if (written.reads)(word) {
                Ok(())
            } else {
                Err(Unread::NotWritten {
                    what,
                    written: written.as_written,
                })
            }
        }
    }
}

/// Returns the guesses of `pairs`, each paired with what was given in its place, that are close to what was given: the closest first, and at most three; guesses as close as one another keep their order.
///
/// A guess is as close as the share of the longer of the two that its fewest edits of one character, a swap of two side by side among them, leave unchanged: 1 for the same text. It is given where that share is 0.6 at least.
pub(crate) fn closest<'c, 'g>(pairs: impl IntoIterator<Item = (&'c str, &'g str)>) -> Vec<&'c str> {
    let mut close: Vec<(&str, f64)> = pairs
        .into_iter()
        .map(|(guess, given)| (guess, strsim::normalized_damerau_levenshtein(guess, given)))
        .filter(|(_, alike)| *alike >= CLOSE)
        .collect();
    close.sort_by(|one, other| other.1.total_cmp(&one.1));
    close
        .into_iter()
        .take(MOST_CLOSE)
        .map(|(guess, _)| guess)
        .collect()
}

#[cfg(test)]
mod tests;
