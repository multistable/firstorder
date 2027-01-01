// SPDX-License-Identifier: Apache-2.0
//! The ids and the names by which the board's shapes refer to things.
//!
//! An id is a UUID that whoever makes the thing gives it, so that no rule makes one, and a retry names the same thing; or a slug that the thing's maker chooses. A name is a text that the policy or a person gives. Each is a type of its own, read from text by one function, which refuses a malformed one.

use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{Code, Refusal};

/// An id that is a UUID, of whichever sort: what a reader of a word asks of a type before it says that such a word is a UUID, which no name and no slug is.
pub trait UuidId: FromStr<Err = Refusal> {}

/// Declares an id: a UUID of one sort, which `parse` reads, `numbered` makes from a number for the samples and the tests, `of_bytes` builds for a caller that makes its own, and `from_uuid` and `as_uuid` give a store its column's value both ways.
macro_rules! id {
    ($(#[$doc:meta])* $name:ident, $sort:literal) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
        #[serde(transparent)]
        pub struct $name(Uuid);

        impl $name {
            /// Returns the id whose UUID is the number `n`, its 16 bytes most significant first, so that `numbered(0x2a)` is written `00000000-0000-0000-0000-00000000002a`: the one way that the samples and the tests of every part make an id from a number.
            #[must_use]
            pub const fn numbered(n: u128) -> Self {
                Self(Uuid::from_u128(n))
            }

            /// Returns the id whose UUID is the 16 bytes `bytes`, as a caller that makes its own ids makes one.
            #[must_use]
            pub const fn of_bytes(bytes: [u8; 16]) -> Self {
                Self(Uuid::from_bytes(bytes))
            }

            /// Returns the id whose UUID is `uuid`, as a store reads one from its column.
            #[must_use]
            pub const fn from_uuid(uuid: Uuid) -> Self {
                Self(uuid)
            }

            /// Returns its UUID, as a store writes it to its column.
            #[must_use]
            pub const fn as_uuid(self) -> Uuid {
                self.0
            }
        }

        impl $crate::board::UuidId for $name {}

        impl FromStr for $name {
            type Err = Refusal;

            /// Reads the id from its UUID, written in any of its usual forms.
            fn from_str(text: &str) -> Result<Self, Refusal> {
                Uuid::try_parse(text).map(Self).map_err(|_| {
                    Refusal::new(Code::BadRef, &format!("`{text}` is no {}'s id: an id is a UUID.", $sort))
                })
            }
        }

        impl Display for $name {
            fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
                Display::fmt(&self.0, formatter)
            }
        }
    };
}

/// Declares a name: a text of one sort that is not empty, which `parse` reads, and only `named`, within the crate, builds otherwise. Its paths are whole, so that any module of the crate may declare one. Attributes after the sort go below the derives, as a schema's transform must.
macro_rules! name {
    ($(#[$doc:meta])* $name:ident, $sort:literal $(, #[$after:meta])*) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, ::serde::Serialize, ::serde::Deserialize, ::schemars::JsonSchema)]
        #[serde(try_from = "String")]
        #[schemars(transform = $name::not_empty)]
        $(#[$after])*
        pub struct $name(#[schemars(length(min = 1))] String);

        impl $name {
            /// Gives the name's schema its least length, 1, which a schema of the name as it is read takes from `String` without, since it is read through `try_from`.
            fn not_empty(schema: &mut ::schemars::Schema) {
                schema.insert("minLength".to_owned(), 1.into());
            }

            /// Returns the name `text`, for the samples, and for each name that the crate itself makes, as the kind of a link that a rule reads, or a board's id, from its object's id.
            pub(crate) fn named(text: &str) -> Self {
                Self(text.to_owned())
            }

            /// Returns the name as it is written.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl TryFrom<String> for $name {
            type Error = $crate::Refusal;

            /// Reads the name, which is any text but the empty one.
            fn try_from(text: String) -> Result<Self, $crate::Refusal> {
                if text.is_empty() {
                    return Err($crate::Refusal::new($crate::Code::BadRef, &format!("A {} is never empty.", $sort)));
                }
                Ok(Self(text))
            }
        }

        impl ::std::str::FromStr for $name {
            type Err = $crate::Refusal;

            fn from_str(text: &str) -> Result<Self, $crate::Refusal> {
                Self::try_from(text.to_owned())
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                formatter.write_str(&self.0)
            }
        }
    };
}

/// Declares an id that is a slug: a text of one sort that the thing's maker chooses, which `parse` and `try_from` read. It is a lower-case letter, then lower-case letters, digits and hyphens, the last a letter or a digit, 63 characters at most, so that a cluster takes it as a name. The pattern that its schema publishes, the lengths that it reads and the sentence of its refusal stand here, each once, for every such id. Its paths are whole, so that any module of the crate may declare one.
macro_rules! slug_id {
    ($(#[$doc:meta])* $name:ident, $sort:literal) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, ::serde::Serialize, ::serde::Deserialize, ::schemars::JsonSchema)]
        #[serde(try_from = "String")]
        #[schemars(transform = $name::a_slug)]
        pub struct $name(#[schemars(pattern($name::PATTERN))] String);

        impl $name {
            /// The pattern of the id, which its schema publishes.
            const PATTERN: &str = r"^[a-z]([a-z0-9-]{0,61}[a-z0-9])?$";

            /// Gives the id's schema its pattern, which a schema of the id as it is read takes from `String` without, since it is read through `try_from`.
            fn a_slug(schema: &mut ::schemars::Schema) {
                schema.insert("pattern".to_owned(), Self::PATTERN.into());
            }

            /// Returns the id as it is written.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl TryFrom<String> for $name {
            type Error = $crate::Refusal;

            /// Reads the id, and refuses any text that is not a slug of 1 to 63 characters, ending with a letter or a digit.
            fn try_from(text: String) -> Result<Self, $crate::Refusal> {
                if !$crate::object::slug(&text, 1..=63, $crate::object::Ending::LetterOrDigit) {
                    return Err($crate::Refusal::new(
                        $crate::Code::BadRef,
                        &format!("`{text}` is no {}'s id: an id is a lower-case letter, then lower-case letters, digits and hyphens, the last a letter or a digit, 63 characters at most.", $sort),
                    ));
                }
                Ok(Self(text))
            }
        }

        impl ::std::str::FromStr for $name {
            type Err = $crate::Refusal;

            fn from_str(text: &str) -> Result<Self, $crate::Refusal> {
                Self::try_from(text.to_owned())
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                formatter.write_str(&self.0)
            }
        }
    };
}

pub(crate) use {id, name, slug_id};

id!(
    /// A card's id.
    CardId,
    "card"
);
id!(
    /// A comment's id.
    CommentId,
    "comment"
);
id!(
    /// An ask's id.
    AskId,
    "ask"
);
id!(
    /// A consult's id.
    ConsultId,
    "consult"
);
id!(
    /// A link's id.
    LinkId,
    "link"
);
id!(
    /// A file's id.
    FileId,
    "file"
);
id!(
    /// An actor's id: a person's, an agent's, an automation's or the platform's.
    ActorId,
    "actor"
);

name!(
    /// A board's id, which its policy gives it.
    BoardId,
    "board's id"
);
name!(
    /// The name of a type of card, which a board's policy declares.
    CardType,
    "card's type"
);
name!(
    /// What sort of thing a link ties a card to: any name. A kind that the program does not know is taken and kept, and no rule judges it.
    LinkKind,
    "link's kind",
    #[schemars(transform = crate::board::link::kinds)]
);
name!(
    /// A check's name, which is its id among the checks of one subject.
    CheckName,
    "check's name"
);
name!(
    /// The key of one option of an ask, which an answer names.
    OptionKey,
    "key of an option"
);

slug_id!(
    /// The id of a channel, by which a card names the one that it came through: a slug that the channel's maker chooses and that never changes, in the form of every object's id. Each board has the channel `direct`, for its own people and their agents.
    ChannelId,
    "channel"
);

impl ChannelId {
    /// Returns the id of the channel that each board has for its own people and their agents, `direct`, which a create that names none comes through.
    #[must_use]
    pub fn direct() -> Self {
        Self("direct".to_owned())
    }
}

slug_id!(
    /// A tag's id, by which the policy declares the tag and a card carries it: a slug, in the form of every object's id, that names one tag in the whole organisation. A tag that the policy does not declare has an id of the same form, since the policy may declare it later, and it is then the same tag.
    TagId,
    "tag"
);

impl TagId {
    /// Returns the id `text`, for the samples.
    pub(crate) fn named(text: &str) -> Self {
        Self(text.to_owned())
    }
}

/// The key that a caller gives a command, so that the command sent again under it is answered as it was the first time and writes nothing: 1 to 255 visible ASCII characters, which the caller makes at random for each command. A key is its actor's: two actors' keys never meet, and a person's are one whatever door sent them.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CommandKey(String);

impl CommandKey {
    /// Returns the key as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for CommandKey {
    type Err = Refusal;

    /// Reads the key, which is 1 to 255 characters of visible ASCII, from `!` to `~`. A malformed key is refused `bad_key`, with the sentence that says what a key is.
    fn from_str(text: &str) -> Result<Self, Refusal> {
        let visible = text.bytes().all(|byte| byte.is_ascii_graphic());
        if text.is_empty() || text.len() > 255 || !visible {
            return Err(Refusal::new(
                Code::BadKey,
                "A command's key is 1 to 255 characters of visible ASCII, from `!` to `~`.",
            ));
        }
        Ok(Self(text.to_owned()))
    }
}

impl Display for CommandKey {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
