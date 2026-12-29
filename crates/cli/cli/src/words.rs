// SPDX-License-Identifier: Apache-2.0
//! The one reader of the words that follow a command's own: its words by place, and its flags, each once, from the command's closed list and in any order, before its places or after them. A flag takes a value or stands alone, a line may have to give it, or to give it together with another, or never beside one value of another, and a form may take one of two flags and never both. A word by place or a flag's value may be held to a declared choice, or to the way that it is written. A line that the form does not take is read as why not, with the closest flags or the valid values as data.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;

mod unread;

pub(crate) use unread::Unread;

/// How alike a guess must be to what was given, as a share from 0 to 1 of the longer of the two that its fewest edits of one character leave unchanged, to be among the closest: a guess of a flag takes the bound itself, and the search takes only what is past it.
pub(crate) const CLOSE: f64 = 0.6;

/// The most guesses that are given as the closest.
pub(crate) const MOST_CLOSE: usize = 3;

/// The one flag that no form declares and that every line takes: it asks for what the line would run to be told, and nothing runs.
const HELP: &str = "--help";

/// A closed set of values, listed by the type that owns it, so that the choice and the code that reads its value cannot disagree; or, where that type lists none, in the leaf, whose list a test holds to the type.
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
    /// Any text, which the command's leaf reads as a value of its own, as an id or a revision, and refuses where it does not read; whether it does, this says, by the leaf's own reader. One that does not is no such value, and may be a secret put in its place: the program never says it back, and [`Command::args`](crate::Command::args) leaves it out.
    Read(fn(&str) -> bool),
    /// One value of a declared choice.
    OneOf(Choice),
    /// A word written as it says, which the form holds it to and refuses any other. One that is not written so may be a secret put in its place: the program never says it back, and [`Command::args`](crate::Command::args) leaves it out.
    Written(Written),
}

impl Values {
    /// Returns whether the program never says such a value back.
    pub(crate) const fn withheld(self) -> bool {
        match self {
            Self::Withheld => true,
            Self::Any | Self::Read(_) | Self::OneOf(_) | Self::Written(_) => false,
        }
    }

    /// Returns whether the program says `word`, given as such a value, back: one that it does not withhold, and that reads where the leaf reads it or the form holds it to how it is written.
    pub(crate) fn says_back(self, word: &str) -> bool {
        match self {
            Self::Withheld => false,
            Self::Read(reads) => reads(word),
            Self::Written(written) => (written.reads)(word),
            Self::Any | Self::OneOf(_) => true,
        }
    }
}

/// One word by place: what it names, as a refusal says it, the name that it is printed under, what it may be, and how one that opens with `--` is given.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place {
    /// What it names, as a refusal says it: `folder`, `role`.
    pub(crate) what: &'static str,
    /// The name that an answer prints it under: what it names, but where a form says another.
    pub(crate) name: &'static str,
    /// What it may be.
    pub(crate) values: Values,
    /// How one that opens with `--` is given, since the reader takes it for a flag, as a fix says it; none where no such word is one that the command takes.
    pub(crate) dashed: Option<&'static str>,
}

impl Place {
    /// Returns the word by place that names `what`, of any text.
    pub(crate) const fn any(what: &'static str) -> Self {
        Self {
            what,
            name: what,
            values: Values::Any,
            dashed: None,
        }
    }

    /// Returns the word by place that names `what`, a path: any text that names a file or a folder.
    pub(crate) const fn path(what: &'static str) -> Self {
        Self {
            dashed: Some("give a path that opens with `--` as `./--…`"),
            ..Self::any(what)
        }
    }

    /// Returns the word by place that names `what`, one value of `choice`.
    pub(crate) const fn one_of(what: &'static str, choice: Choice) -> Self {
        Self {
            values: Values::OneOf(choice),
            ..Self::any(what)
        }
    }

    /// Returns the word by place that names `what`, written as `written` says.
    pub(crate) const fn written(what: &'static str, written: Written) -> Self {
        Self {
            values: Values::Written(written),
            ..Self::any(what)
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
    /// The words of one command of the program's list, or none, read each as it stands, whatever it opens with; and what says why words are no command's.
    Command(Place, fn(&[&str]) -> Result<(), Unread>),
}

impl Places {
    /// Returns how a word by place that opens with `--` is given, as the first place that says it does; none where none does.
    pub(crate) fn dashed(&self) -> Option<&'static str> {
        match self {
            Self::These(places) => places.iter().find_map(|place| place.dashed),
            Self::OneOrMore(place) | Self::Command(place, _) => place.dashed,
        }
    }
}

/// What a flag takes.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Takes {
    /// Nothing: the flag stands alone.
    Nothing,
    /// The word after it, which may be this.
    Value(Values),
}

/// A flag: a word that opens with `--`, which a command takes once, with a value or alone, before its words by place or after them. It is made by a constructor alone: a field of it is this module's own, so that no other writes one out, and leaves out how its value is written.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Flag {
    /// The flag as a caller writes it: `--policy`.
    pub(crate) name: &'static str,
    /// What it takes.
    pub(crate) takes: Takes,
    /// Whether a line must give it.
    required: bool,
    /// What the refusal of a line that leaves it out offers to run instead, as its fix says it; none where it offers nothing.
    instead: Option<&'static str>,
    /// The flag that a line gives together with it, or gives neither.
    together: Option<&'static str>,
    /// The other flag, and the value of it, with which no line gives this one.
    barred: Option<(&'static str, &'static str)>,
}

impl Flag {
    /// Returns the flag `name`, which takes a value of any text, and which a line may leave out.
    pub(crate) const fn valued(name: &'static str) -> Self {
        Self {
            name,
            takes: Takes::Value(Values::Any),
            required: false,
            instead: None,
            together: None,
            barred: None,
        }
    }

    /// Returns the flag `name`, which takes one value of `choice`, and which a line may leave out.
    pub(crate) const fn one_of(name: &'static str, choice: Choice) -> Self {
        Self {
            takes: Takes::Value(Values::OneOf(choice)),
            ..Self::valued(name)
        }
    }

    /// Returns the flag `name`, whose value is written as `written` says, and which a line may leave out.
    pub(crate) const fn written(name: &'static str, written: Written) -> Self {
        Self {
            takes: Takes::Value(Values::Written(written)),
            ..Self::valued(name)
        }
    }

    /// Returns the flag `name`, which stands alone, and which a line may leave out.
    pub(crate) const fn alone(name: &'static str) -> Self {
        Self {
            takes: Takes::Nothing,
            ..Self::valued(name)
        }
    }

    /// Returns this flag as one that a line must give.
    pub(crate) const fn required(self) -> Self {
        Self {
            required: true,
            ..self
        }
    }

    /// Returns this flag with its value withheld: any text, which the program never says back.
    pub(crate) const fn withheld(self) -> Self {
        Self {
            takes: Takes::Value(Values::Withheld),
            ..self
        }
    }

    /// Returns this flag with a value that the command's leaf reads as `reads` says, and that the program says back only where it reads.
    pub(crate) const fn read_by(self, reads: fn(&str) -> bool) -> Self {
        Self {
            takes: Takes::Value(Values::Read(reads)),
            ..self
        }
    }

    /// Returns whether a line that leaves this flag out is refused.
    pub(crate) const fn is_required(&self) -> bool {
        self.required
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
    /// The two flags of which a line gives one, where it has such flags.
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
            Places::OneOrMore(_) | Places::Command(_, _) => false,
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
    /// Returns the value that the line gave `flag`; none where it gave it none. The reader refused a line that left out a flag that its form requires, so a leaf that finds none of such a flag refuses through the one refusal of a line that its form does not take, [`Flag::left_out`]'s.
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

/// Which flag of a form's either a line gave, with its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Chosen<'a> {
    /// The first of the two.
    One(&'a str),
    /// The other.
    Other(&'a str),
}

/// Returns what `words`, those after a command's own, give as `form` reads them; or, where it does not take them, why not.
///
/// A flag is read wherever it stands, and the word after a flag that takes a value is its value, whatever it opens with. Every other word that opens with `--` is a flag that the form does not take, a flag of the form in one word with a value among them, and the rest are words by place: one that opens with `--` is given as its [`Place::dashed`] says. A form that takes a command's words takes no flag, and each word is by place. `--help` is passed over: a command's line that gives it is told before it is read, as [`asks_help`] says, and a listing's answers the listing where this refuses it.
///
/// Each flag is judged with its value as it is met; then, once the line is read, the words by place, their number and then each; and last the flags that the line must give. So a line whose flag has a value that the form does not take, and whose words by place it does not take either, is refused for the flag.
///
/// # Errors
///
/// Why `form` does not take `words`: words that are no command's where the form takes one's, a word that is no UTF-8 text, a flag that it does not take, a flag in one word with its value, a flag twice, a flag with no value, a value outside its choice or not written as it must be, a flag that it requires left out, one of two that go together given alone, one that another's value bars, neither or both of its either, or fewer or more words by place than it takes.
pub(crate) fn reading<'a>(form: &Form, words: &'a [OsString]) -> Result<Given<'a>, Unread> {
    let words: Vec<&str> = words
        .iter()
        .map(|word| word.to_str())
        .collect::<Option<_>>()
        .ok_or(Unread::NotText)?;
    if let Places::Command(_, names) = form.places {
        names(&words)?;
        return Ok(Given {
            places: words,
            ..Given::default()
        });
    }
    let mut given = Given::default();
    let mut rest = words.into_iter();
    while let Some(word) = rest.next() {
        if word == HELP {
            continue;
        }
        let Some(flag) = form.flags.iter().find(|flag| flag.name == word) else {
            if word.starts_with("--") {
                return Err(untaken(form, word));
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
        Places::These(_) | Places::OneOrMore(_) | Places::Command(_, _) => {
            return Err(Unread::Places(count));
        }
    }
    let given_at_all = |flag: &str| given.named.contains_key(flag) || given.alone.contains(flag);
    if let Some(flag) = form
        .flags
        .iter()
        .find(|flag| flag.required && !given_at_all(flag.name))
    {
        return Err(flag.left_out());
    }
    form.held_together(given_at_all)?;
    form.held_apart(&given)?;
    if let Some(either) = form.either {
        match (given_at_all(either.one), given_at_all(either.other)) {
            (false, false) => return Err(Unread::Neither(either)),
            (true, true) => return Err(Unread::Both(either)),
            (true, false) | (false, true) => {}
        }
    }
    Ok(given)
}

/// Returns whether `words`, those after a command's own, ask for help: whether `--help` is among them where `form` reads a flag. The word after a flag that takes a value is its value, `--help` too, so that no value is taken for a question.
pub(crate) fn asks_help(form: &Form, words: &[OsString]) -> bool {
    let mut rest = words.iter();
    while let Some(word) = rest.next() {
        if word == HELP {
            return true;
        }
        let flag = form.flags.iter().find(|flag| word == flag.name);
        match flag.map(|flag| flag.takes) {
            Some(Takes::Value(_)) => {
                rest.next();
            }
            Some(Takes::Nothing) | None => {}
        }
    }
    false
}

/// Returns why `form` does not take `word`, which opens with `--` and is none of its flags: a flag of the form, the longest that opens the word, in one word with what follows it, whatever parts the two; `--help`, which every form takes alone, in one word with a value; or a flag that the form lacks. A flag that is none of the form's is named up to the first character that is no lower-case letter and no `-`, as every flag of the program is written, so `--helps` is no `--help`. So no value is said back, but one that nothing, a lower-case letter or `-` joins to a flag that the form lacks, which cannot be told from the flag's name.
fn untaken(form: &Form, word: &str) -> Unread {
    let opening = form.flags.iter().filter(|flag| word.starts_with(flag.name));
    if let Some(flag) = opening.max_by_key(|flag| flag.name.len()) {
        return Unread::Joined {
            flag: flag.name,
            alone: match flag.takes {
                Takes::Nothing => true,
                Takes::Value(_) => false,
            },
        };
    }
    let ends = |letter: char| !(letter.is_ascii_lowercase() || letter == '-');
    let name = word.split_once(ends).map_or(word, |(name, _)| name);
    if name == HELP {
        return Unread::Joined {
            flag: HELP,
            alone: true,
        };
    }
    let flags = form.flags.iter().map(|flag| flag.name).chain([HELP]);
    Unread::NoSuchFlag {
        given: name.to_owned(),
        closest: closest(flags.map(|flag| (flag, name))),
    }
}

/// Holds `word`, given for `what`, to `values`.
///
/// # Errors
///
/// A value outside its choice, with each value of the choice; or one not written as it must be, with how it is.
fn held(what: &'static str, values: Values, word: &str) -> Result<(), Unread> {
    match values {
        Values::Any | Values::Withheld | Values::Read(_) => Ok(()),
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
                Err(written.unread(what))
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
