// SPDX-License-Identifier: Apache-2.0
//! A card's key, the text that names a card among the install's: its board's prefix, `-` and its number (of a card), as `FO-12`; and the prefix that opens it.
//!
//! Each is read from text by one function, which refuses a malformed one, so that a card has one key, written one way.

use std::fmt::{self, Display, Formatter};
use std::num::NonZeroU32;
use std::str::FromStr;

use schemars::{JsonSchema, Schema};
use serde::{Deserialize, Serialize};

use crate::{Code, Refusal};

/// The letters that open the keys of a board's cards: one or more capitals, from A to Z.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(try_from = "String")]
pub struct Prefix(String);

impl Prefix {
    /// Returns the prefix `text`, for the samples, and for a board whose spec gives none: its id's letters, in capitals.
    pub(crate) fn named(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// Returns the prefix as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Prefix {
    type Error = Refusal;

    /// Reads a prefix, and refuses one that is empty or holds anything but capitals from A to Z.
    fn try_from(text: String) -> Result<Self, Refusal> {
        if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_uppercase()) {
            return Err(Refusal::new(
                Code::BadRef,
                "A board's prefix is one or more capitals from A to Z.",
            ));
        }
        Ok(Self(text))
    }
}

impl Display for Prefix {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// A card's key: its board's prefix, `-`, and its number (of a card), written from 1 with no zero before it, as `FO-12`. Its schema admits a number of any length, and the program reads one up to the greatest number of a card, 4,294,967,295.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String", transform = written)]
pub struct CardKey {
    /// The key as it is written.
    text: String,
    /// Its board's prefix.
    prefix: Prefix,
    /// Its card's number on the board.
    number: NonZeroU32,
}

impl CardKey {
    /// Returns the key of the card numbered `number` on the board of `prefix`.
    #[must_use]
    pub fn of(prefix: &Prefix, number: NonZeroU32) -> Self {
        Self {
            text: format!("{}-{number}", prefix.as_str()),
            prefix: prefix.clone(),
            number,
        }
    }

    /// Returns the key as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Returns the prefix of the key's board.
    #[must_use]
    pub const fn prefix(&self) -> &Prefix {
        &self.prefix
    }

    /// Returns the number of the key's card on its board.
    #[must_use]
    pub const fn number(&self) -> NonZeroU32 {
        self.number
    }
}

impl From<CardKey> for String {
    /// Returns the key as it is written.
    fn from(key: CardKey) -> Self {
        key.text
    }
}

impl TryFrom<String> for CardKey {
    type Error = Refusal;

    /// Reads a key, and refuses any text but a prefix, `-` and a card's number written from 1 with no zero before it.
    fn try_from(text: String) -> Result<Self, Refusal> {
        let read = text.split_once('-').and_then(|(prefix, number)| {
            let prefix = Prefix::try_from(prefix.to_owned()).ok()?;
            let written =
                !number.starts_with('0') && number.bytes().all(|digit| digit.is_ascii_digit());
            let number = number.parse::<NonZeroU32>().ok().filter(|_| written)?;
            Some((prefix, number))
        });
        let Some((prefix, number)) = read else {
            return Err(Refusal::new(
                Code::BadRef,
                &format!(
                    "`{text}` is no card's key: a key is its board's prefix in capitals, `-`, and the card's number from 1, as `FO-12`."
                ),
            ));
        };
        Ok(Self {
            text,
            prefix,
            number,
        })
    }
}

/// How a card's key is written, as its schema says it: a prefix in capitals, `-`, and a number from 1 with no zero before it.
const WRITTEN: &str = r"^[A-Z]+-[1-9][0-9]*$";

/// Tells the schema of a card's key how a key is written.
fn written(schema: &mut Schema) {
    schema.insert("pattern".to_owned(), WRITTEN.into());
}

impl FromStr for CardKey {
    type Err = Refusal;

    fn from_str(text: &str) -> Result<Self, Refusal> {
        Self::try_from(text.to_owned())
    }
}

impl Display for CardKey {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}
