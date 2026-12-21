// SPDX-License-Identifier: Apache-2.0
//! A token of ours: what a caller shows in order to act as an actor, written as `fo_`, its kind, `_` and 43 characters, so that a scan for leaked secrets knows one; and its hash, by which alone a store keeps it.

use std::fmt::{self, Debug, Formatter};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};

/// What every token opens with.
const OPENING: &str = "fo_";

/// How many characters follow a token's kind: its 32 random bytes in the URL-safe alphabet, unpadded.
const CHARACTERS: usize = 43;

/// The kind (of a token): whom a token is given to, which says how long it lasts. A laptop's is the one kind today.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TokenKind {
    /// A person's own machine, which acts as that person: the kind that the first token is, and that a sign-in will give.
    Laptop,
}

impl TokenKind {
    /// Every kind, in the order in which a token's text is read.
    pub const ALL: [Self; 1] = [Self::Laptop];

    /// Returns the kind's word, which a token's text and a store's row write.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Laptop => "laptop",
        }
    }

    /// Returns the kind that `word` writes; none where it is no kind's.
    #[must_use]
    pub fn read(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.word() == word)
    }

    /// Returns how many seconds a token of the kind lasts from when it is made: a laptop's, 30 days.
    #[must_use]
    pub const fn lasts(self) -> u32 {
        match self {
            Self::Laptop => 30 * 24 * 60 * 60,
        }
    }
}

/// A token of ours, as a caller shows it: `fo_`, its kind's word, `_`, and 43 characters of the URL-safe alphabet, `A` to `Z`, `a` to `z`, `0` to `9`, `-` and `_`. It is never written but to the one who is given it, so it has no `Display`, and its `Debug` writes its kind alone.
#[derive(Clone, PartialEq, Eq)]
pub struct Token {
    /// Its kind.
    kind: TokenKind,
    /// The whole of it, as it is written.
    text: String,
}

impl Token {
    /// Returns the token of `kind` whose characters are `random`, 32 bytes that its caller drew at random, written in the URL-safe alphabet.
    #[must_use]
    pub fn made(kind: TokenKind, random: &[u8; 32]) -> Self {
        let text = format!(
            "{OPENING}{}_{}",
            kind.word(),
            URL_SAFE_NO_PAD.encode(random)
        );
        Self { kind, text }
    }

    /// Reads a token from `text`, as a caller shows it.
    ///
    /// # Errors
    ///
    /// [`NotAToken`] where `text` is not `fo_`, a kind's word, `_` and 43 characters of the URL-safe alphabet.
    pub fn read(text: &str) -> Result<Self, NotAToken> {
        let rest = text.strip_prefix(OPENING).ok_or(NotAToken)?;
        TokenKind::ALL
            .into_iter()
            .find_map(|kind| {
                let characters = rest.strip_prefix(kind.word())?.strip_prefix('_')?;
                let alphabet = characters
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
                (characters.len() == CHARACTERS && alphabet).then(|| Self {
                    kind,
                    text: text.to_owned(),
                })
            })
            .ok_or(NotAToken)
    }

    /// Returns its kind.
    #[must_use]
    pub const fn kind(&self) -> TokenKind {
        self.kind
    }

    /// Returns its hash, by which alone a store keeps it.
    #[must_use]
    pub fn hash(&self) -> Hash {
        Hash(Sha256::digest(self.text.as_bytes()).into())
    }

    /// Returns the token as it is written, for the one place that hands it to whom it is given.
    #[must_use]
    pub fn written(&self) -> &str {
        &self.text
    }
}

impl Debug for Token {
    /// Writes its kind, and never its characters.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "Token({OPENING}{}_…)", self.kind.word())
    }
}

/// A token's hash: the sha256 of its text, the one thing of it that a store keeps, so that what a store holds signs nobody in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Hash([u8; 32]);

impl Hash {
    /// Returns its 32 bytes.
    #[must_use]
    pub const fn bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// Why a text is not read as a token: it is not `fo_`, a kind's word, `_` and 43 characters of the URL-safe alphabet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAToken;

impl fmt::Display for NotAToken {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "A token is `fo_`, its kind, `_` and 43 characters of `A` to `Z`, `a` to `z`, `0` to `9`, `-` and `_`.",
        )
    }
}
