// SPDX-License-Identifier: Apache-2.0
//! A token of ours: what a caller shows in order to act as an actor, or as a pool's runner, written as `fo_`, its type, `_`, its organisation, `_`, 43 characters and a checksum of 6, so that a scan for leaked secrets knows one and tells it from random text; its bearer, whom it was given to; and its hash, by which alone a store keeps it.

use std::fmt::{self, Debug, Formatter};

use wire::access::OrganisationId;
use wire::board::ActorId;
use wire::endpoints::Credential;
use wire::object::Id;

use crate::drawn::{CHARACTERS, Digest, Drawn, url_safe};

/// What every token opens with, an attempt's among them, which another context writes. No token that an issuer signs opens so, since its first part writes a JSON object, whose first character these three do not write.
pub(crate) const OPENING: &str = "fo_";

/// The type (of a token): whom a token is given to, which says how long it lasts, and which endpoints take it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TokenType {
    /// A person's own machine, which acts as that person: the type that the first token is.
    Laptop,
    /// A pool, whose runner (of a pool) shows it: it acts as nobody.
    Pool,
    /// An automation, a program of the organisation's own, such as its CI, which acts as itself, and for no person.
    Automation,
}

impl TokenType {
    /// Every type, in the order in which a token's text is read.
    pub const ALL: [Self; 3] = [Self::Laptop, Self::Pool, Self::Automation];

    /// Returns the type's word, which a token's text and a store's row write.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Laptop => "laptop",
            Self::Pool => "pool",
            Self::Automation => "auto",
        }
    }

    /// Returns the type that `word` writes; none where it is no type's.
    #[must_use]
    pub fn read(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|each| each.word() == word)
    }

    /// Returns the credential that a token of the type is, as a row of the table of the endpoints names it.
    #[must_use]
    pub const fn credential(self) -> Credential {
        match self {
            Self::Laptop => Credential::Laptop,
            Self::Pool => Credential::Pool,
            Self::Automation => Credential::Automation,
        }
    }

    /// Returns how many seconds a token of the type lasts from when it is made: a laptop's, 30 days, and a pool's and an automation's, 90.
    #[must_use]
    pub const fn lasts(self) -> u32 {
        match self {
            Self::Laptop => 30 * 24 * 60 * 60,
            Self::Pool | Self::Automation => 90 * 24 * 60 * 60,
        }
    }
}

/// The bearer (of a token): whom a token was given to, an actor or a pool, one case for each type, so that no token is of one type and of another's bearer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bearer {
    /// The person whose laptop shows it, by their actor.
    Laptop(ActorId),
    /// The pool whose runner (of a pool) shows it, by the pool's id.
    Pool(Id),
    /// The automation that shows it, by its own actor.
    Automation(ActorId),
}

impl Bearer {
    /// Returns the type of a token that the bearer shows.
    #[must_use]
    pub const fn r#type(&self) -> TokenType {
        match self {
            Self::Laptop(_) => TokenType::Laptop,
            Self::Pool(_) => TokenType::Pool,
            Self::Automation(_) => TokenType::Automation,
        }
    }
}

/// A token of ours, as a caller shows it: `fo_`, its type's word, `_`, its organisation's id, `_`, 43 characters of the URL-safe alphabet, `A` to `Z`, `a` to `z`, `0` to `9`, `-` and `_`, and its checksum, 6 more of them. Neither a type's word nor an organisation's id holds an underscore, so the first two underscores set the parts off. It is never written but to the one who is given it, so it has no `Display`, and its `Debug` writes its type alone.
#[derive(Clone, PartialEq, Eq)]
pub struct Token {
    /// Its type.
    r#type: TokenType,
    /// The organisation that it is a token of.
    organisation: OrganisationId,
    /// The whole of it, as it is written.
    text: String,
}

impl Token {
    /// Returns the token of `type` and of `organisation` whose characters are `random`, 32 bytes that its caller drew at random, written in the URL-safe alphabet, and then its checksum.
    #[must_use]
    pub fn made(r#type: TokenType, organisation: &OrganisationId, random: &[u8; 32]) -> Self {
        let body = format!(
            "{OPENING}{}_{organisation}_{}",
            r#type.word(),
            Drawn::made(random).written()
        );
        let text = format!("{body}{}", checksum(&body));
        Self {
            r#type,
            organisation: organisation.clone(),
            text,
        }
    }

    /// Reads a token from `text`, as a caller shows it, its checksum compared with what precedes it before anything else is asked of it.
    ///
    /// # Errors
    ///
    /// [`NotAToken`] where `text` is not `fo_`, a type's word, `_`, an organisation's id, `_`, and 49 characters of the URL-safe alphabet, the last 6 of which are the checksum of all that precedes them.
    pub fn read(text: &str) -> Result<Self, NotAToken> {
        let rest = text.strip_prefix(OPENING).ok_or(NotAToken)?;
        let (word, rest) = rest.split_once('_').ok_or(NotAToken)?;
        let (organisation, characters) = rest.split_once('_').ok_or(NotAToken)?;
        let (drawn, sum) = characters.split_at_checked(CHARACTERS).ok_or(NotAToken)?;
        Drawn::read(drawn).map_err(|_| NotAToken)?;
        // A text equal to a checksum is 6 characters of the alphabet, so neither is asked of `sum`.
        let body = text.strip_suffix(sum).ok_or(NotAToken)?;
        if checksum(body) != sum {
            return Err(NotAToken);
        }
        let r#type = TokenType::read(word).ok_or(NotAToken)?;
        let organisation = organisation.parse().map_err(|_| NotAToken)?;
        Ok(Self {
            r#type,
            organisation,
            text: text.to_owned(),
        })
    }

    /// Returns its type.
    #[must_use]
    pub const fn r#type(&self) -> TokenType {
        self.r#type
    }

    /// Returns the organisation that it is a token of, as its text names it.
    #[must_use]
    pub const fn organisation(&self) -> &OrganisationId {
        &self.organisation
    }

    /// Returns its hash, by which alone a store keeps it.
    #[must_use]
    pub fn hash(&self) -> Hash {
        Hash(Digest::of(&self.text))
    }

    /// Returns the token as it is written, for the one place that hands it to whom it is given.
    #[must_use]
    pub fn written(&self) -> &str {
        &self.text
    }
}

impl Debug for Token {
    /// Writes its type, and never its organisation or its characters.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "Token({OPENING}{}_…)", self.r#type.word())
    }
}

/// Returns the checksum of `body`, a token's text before its checksum: the first 4 bytes of its sha256, in the URL-safe alphabet, unpadded, so 6 characters. Four bytes are what a scanner for leaked secrets is asked to check, and sha256, which a token's hash takes already, needs nothing more to compute them.
fn checksum(body: &str) -> String {
    let [first, second, third, fourth, ..] = *Digest::of(body).bytes();
    url_safe(&[first, second, third, fourth])
}

/// A token's hash: the token's own name for the digest of its text, the one thing of it that a store keeps, so that what a store holds signs nobody in. It is a type of its own, so that no other text's digest is looked up as a token's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Hash(Digest);

impl Hash {
    /// Returns its 32 bytes.
    #[must_use]
    pub const fn bytes(&self) -> &[u8; 32] {
        self.0.bytes()
    }
}

/// Why a text is not read as a token: it is not `fo_`, a type's word, `_`, an organisation's id, `_`, and 49 characters of the URL-safe alphabet whose last 6 are the checksum of what precedes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAToken;

impl fmt::Display for NotAToken {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "A token is `fo_`, its type, `_`, its organisation, `_`, and 49 characters of `A` to `Z`, `a` to `z`, `0` to `9`, `-` and `_`, the last 6 of which are the checksum of all that precedes them.",
        )
    }
}
