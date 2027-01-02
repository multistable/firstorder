// SPDX-License-Identifier: Apache-2.0
//! The names by which landing's shapes refer to the forge's things: a repository, by its name and by its number, a pull, a branch, a card's among them, a commit, an account, a file's path, a named status, the beginning of a named status's name and a delivery's event.
//!
//! Each is a type of its own, read from text by one function, or a number by another, which refuses a malformed one, so that a branch is never passed for a login.

use std::fmt::{self, Display, Formatter, Write as _};
use std::num::{NonZeroU32, NonZeroU64};
use std::str::FromStr;

use schemars::{JsonSchema, Schema};
use serde::{Deserialize, Serialize};

use crate::board::{CardKey, GREATEST_EXACT, Prefix, name};
use crate::{Code, Refusal};

name!(
    /// A branch of a repository, by its name.
    BranchName,
    "branch's name"
);

impl BranchName {
    /// Returns the branch of the card whose key is `key`, the same in every repository: `fo/`, and the key as it is written. The form is written here alone, and whoever names a card's branch, or asks whether a branch is one, takes it from here.
    #[must_use]
    pub fn of_card(key: &CardKey) -> Self {
        Self::named(&format!("fo/{key}"))
    }

    /// Returns the branch of one card, `FO-1`, for a question of the branch of any: what a workflow names of branches lets in every card's or none, unless it names one card's alone.
    #[must_use]
    pub fn of_a_card() -> Self {
        Self::of_card(&CardKey::of(&Prefix::named("FO"), NonZeroU32::MIN))
    }
}

name!(
    /// An account of the forge, by its login.
    Login,
    "login"
);
name!(
    /// A named status, by its name: what the forge calls a check, or a commit's status.
    StatusName,
    "status's name"
);
name!(
    /// A file of a repository, by its path from the repository's root, its folders parted by `/`, as the forge writes it.
    FilePath,
    "file's path"
);
name!(
    /// The beginning of a named status's name, by which the policy names every named status that begins so: those that report a repository's apply.
    StatusBeginning,
    "beginning of a status's name"
);
name!(
    /// The name of a delivery's event, as the forge writes it, which may be of an event that the program does not know.
    EventName,
    "name of a delivery's event"
);

/// A commit, by its id: forty lowercase hexadecimal digits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String")]
pub struct Commit(#[schemars(pattern(r"^[0-9a-f]{40}$"))] String);

impl Commit {
    /// Returns the commit `text`, for the samples.
    pub(crate) fn named(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// Returns the id as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Commit {
    type Error = Refusal;

    /// Reads a commit's id, and refuses any text but forty lowercase hexadecimal digits.
    fn try_from(text: String) -> Result<Self, Refusal> {
        let id = text.len() == 40
            && text
                .chars()
                .all(|digit| digit.is_ascii_digit() || ('a'..='f').contains(&digit));
        if !id {
            return Err(Refusal::new(
                Code::BadRef,
                &format!(
                    "`{text}` is no commit's id: a commit is named by forty lowercase hexadecimal digits."
                ),
            ));
        }
        Ok(Self(text))
    }
}

impl From<Commit> for String {
    fn from(commit: Commit) -> Self {
        commit.0
    }
}

impl FromStr for Commit {
    type Err = Refusal;

    fn from_str(text: &str) -> Result<Self, Refusal> {
        Self::try_from(text.to_owned())
    }
}

impl Display for Commit {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// A repository, as `owner/name`: two parts, neither empty, with no space and no other `/`.
#[derive(
    Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String", transform = owner_and_name)]
pub struct RepositoryName(String);

/// The spaces that a repository's name never holds, one set for the type and for its published pattern: what Unicode counts as white space, and what ECMAScript's `\s`, by which a JSON Schema reads a pattern, matches beside it, U+FEFF.
const SPACES: &[char] = &[
    '\t', '\n', '\u{b}', '\u{c}', '\r', ' ', '\u{85}', '\u{a0}', '\u{1680}', '\u{2000}',
    '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}', '\u{2007}', '\u{2008}',
    '\u{2009}', '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}', '\u{feff}',
];

/// Gives the schema of a repository's name its form, what [`RepositoryName`] reads: two parts parted by `/`, neither empty, each holding no `/` and none of [`SPACES`], named in full, so that no reading of `\s` can widen or narrow it.
fn owner_and_name(schema: &mut Schema) {
    let class = SPACES.iter().fold(String::new(), |mut class, space| {
        let _ = write!(class, "\\u{:04x}", u32::from(*space));
        class
    });
    let part = format!("[^/{class}]+");
    schema.insert("pattern".to_owned(), format!("^{part}/{part}$").into());
}

impl RepositoryName {
    /// Returns the name `text`, for the samples.
    pub(crate) fn named(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// Returns the name as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the name's second part, which its owner gives the repository.
    pub(crate) fn second(&self) -> &str {
        self.0.split_once('/').map_or("", |(_, name)| name)
    }
}

impl TryFrom<String> for RepositoryName {
    type Error = Refusal;

    /// Reads `owner/name`, and refuses any other form: a space is any character that Unicode counts as white space, or U+FEFF, which the published pattern's spaces hold beside them.
    fn try_from(text: String) -> Result<Self, Refusal> {
        let whole = text
            .split_once('/')
            .is_some_and(|(owner, name)| !owner.is_empty() && !name.is_empty())
            && text.matches('/').count() == 1
            && !text.chars().any(|letter| SPACES.contains(&letter));
        if !whole {
            return Err(Refusal::new(
                Code::BadRef,
                &format!(
                    "`{text}` is no repository's name: a repository is named `owner/name`, two parts with no space."
                ),
            ));
        }
        Ok(Self(text))
    }
}

impl From<RepositoryName> for String {
    fn from(name: RepositoryName) -> Self {
        name.0
    }
}

impl FromStr for RepositoryName {
    type Err = Refusal;

    fn from_str(text: &str) -> Result<Self, Refusal> {
        Self::try_from(text.to_owned())
    }
}

impl Display for RepositoryName {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// A repository's number at the forge, which the forge gives it and by which it is still the same one under another name or another owner: from 1, at most 2^53 − 1.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(try_from = "u64")]
pub struct RepositoryNumber(
    #[schemars(range(min = 1, max = 9_007_199_254_740_991_u64))] NonZeroU64,
);

impl TryFrom<u64> for RepositoryNumber {
    type Error = Refusal;

    /// Reads a repository's number, and refuses 0 and any number past 2^53 − 1.
    fn try_from(n: u64) -> Result<Self, Refusal> {
        NonZeroU64::new(n)
            .filter(|n| n.get() <= GREATEST_EXACT)
            .map(Self)
            .ok_or_else(|| {
                Refusal::new(
                    Code::BadRef,
                    "A repository's number at the forge is a whole number from 1 to 9007199254740991.",
                )
            })
    }
}

impl Display for RepositoryNumber {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, formatter)
    }
}

/// A pull's number in its repository, from 1.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct PullNumber(NonZeroU32);

impl PullNumber {
    /// Returns the number `n`, for the samples; 1 where `n` is 0.
    pub(crate) const fn numbered(n: u32) -> Self {
        match NonZeroU32::new(n) {
            Some(number) => Self(number),
            None => Self(NonZeroU32::MIN),
        }
    }

    /// Returns the number.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0.get()
    }
}

impl Display for PullNumber {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, formatter)
    }
}

/// A pull, by its repository and its number there.
#[derive(
    Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(deny_unknown_fields)]
pub struct PullRef {
    /// Its repository.
    pub repository: RepositoryName,
    /// Its number in that repository.
    pub number: PullNumber,
}

impl Display for PullRef {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}#{}", self.repository, self.number)
    }
}

impl FromStr for PullRef {
    type Err = Refusal;

    /// Reads a pull as it is displayed, `owner/name#number`, its number from 1, and refuses any other form.
    fn from_str(text: &str) -> Result<Self, Refusal> {
        let refused = || {
            Refusal::new(
                Code::BadRef,
                &format!(
                    "`{text}` is no pull: a pull is written `owner/name#number`, its number from 1, as `multistable/firstorder#12`."
                ),
            )
        };
        let (repository, number) = text.rsplit_once('#').ok_or_else(refused)?;
        let number = number
            .parse::<NonZeroU32>()
            .ok()
            .filter(|_| number.bytes().all(|digit| digit.is_ascii_digit()))
            .ok_or_else(refused)?;
        Ok(Self {
            repository: repository.parse().map_err(|_| refused())?,
            number: PullNumber(number),
        })
    }
}
