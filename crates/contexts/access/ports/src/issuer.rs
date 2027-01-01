// SPDX-License-Identifier: Apache-2.0
//! The issuer, as a port: what signing in asks of whom a cell trusts to say who a person is. The type of its name is the domain's, `sign_in::Issuer`, and is no part of this port.

use std::fmt::{self, Debug, Formatter};

use access_domain::sign_in::{Asked, Claims, Verifier};

/// The issuer, as signing in asks it: where a person's browser goes to be signed in, and what the code that the browser brings back is worth. An adapter asks each question once, and never again by itself, so that a code is sent to the issuer once whatever comes of it.
pub trait Issuer: Send + Sync {
    /// Returns the address to send the browser to for the request (to sign in) that `asked` holds. It holds the request's state, its nonce and its verifier's challenge, which are the issuer's to have, and neither the verifier nor the browser's secret.
    ///
    /// # Errors
    ///
    /// [`Away`] where the issuer does not say where that is.
    fn begin(&self, asked: &Asked) -> impl Future<Output = Result<SignInAddress, Away>> + Send;

    /// Returns what the identity token says that the issuer gives for `code`, which `verifier` proves to be asked for by whatever began the request.
    ///
    /// The token is the issuer's: a key that the issuer publishes signed it, by that key's own method, and it is an identity token where it says what it is. That is all that an answer means. [`Claims`] are what a token says, and never what the program believes: whether the token is from the issuer that is trusted, for this program, within its time and in answer to this request is judged by [`judge`](access_domain::sign_in::judge) alone, which makes the one value that names a person. So whoever calls this hands what it answers on to be judged, and reads no claim before. A time before which the token is not to be taken, `nbf`, is in no claim that is answered: the token comes from the issuer itself, in answer to a code that it gave a moment ago.
    ///
    /// # Errors
    ///
    /// The case of [`NotExchanged`] that holds. A code that was sent is not to be sent again, whichever it is: the person asks to sign in anew.
    fn exchange(
        &self,
        code: &IssuerCode,
        verifier: &Verifier,
    ) -> impl Future<Output = Result<Claims, NotExchanged>> + Send;
}

/// The code (of an issuer): what the issuer gives a browser that it sends back, which the program exchanges once for an identity token. Its `Debug` writes none of it, and it has no `Display`.
#[derive(Clone, PartialEq, Eq)]
pub struct IssuerCode(String);

impl IssuerCode {
    /// Reads a code from `text`, as the address of a return brings it.
    ///
    /// # Errors
    ///
    /// [`NotACode`] where `text` is empty.
    pub fn read(text: &str) -> Result<Self, NotACode> {
        if text.is_empty() {
            return Err(NotACode);
        }
        Ok(Self(text.to_owned()))
    }

    /// Returns it as it is written, for the issuer alone.
    #[must_use]
    pub fn written(&self) -> &str {
        &self.0
    }
}

impl Debug for IssuerCode {
    /// Writes the type, and never the code.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("IssuerCode(…)")
    }
}

/// Why a text is no code (of an issuer): it is empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotACode;

/// The sign-in address: the address at the issuer that a browser is sent to, for one request (to sign in). It holds the request's state, so its `Debug` writes none of it, and it has no `Display`.
#[derive(Clone, PartialEq, Eq)]
pub struct SignInAddress(String);

impl SignInAddress {
    /// Returns the sign-in address `address`, as an adapter puts it together.
    #[must_use]
    pub const fn new(address: String) -> Self {
        Self(address)
    }

    /// Returns it as it is written, for the browser that asked and for nothing else.
    #[must_use]
    pub fn written(&self) -> &str {
        &self.0
    }
}

impl Debug for SignInAddress {
    /// Writes the type, and never the address.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("SignInAddress(…)")
    }
}

/// Why a code was not exchanged for claims. No case holds a value of the code, of the token or of the issuer's answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotExchanged {
    /// The issuer answered, and gave no token.
    Refused(Refused),
    /// The issuer is away, which says nothing of the person.
    Away(Away),
    /// The issuer gave a token, and it is not believed.
    Untrusted(Untrusted),
}

impl From<Away> for NotExchanged {
    fn from(away: Away) -> Self {
        Self::Away(away)
    }
}

impl From<Untrusted> for NotExchanged {
    fn from(untrusted: Untrusted) -> Self {
        Self::Untrusted(untrusted)
    }
}

/// What the issuer refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The code, or the verifier that came with it: the code has ended, was exchanged before, or is of another request. The person asks to sign in anew.
    Code,
    /// The program, or what it asked: the issuer does not know it as the cell's configuration has it. No person who signs in can mend that; whoever runs the cell does.
    Program,
}

/// Why the issuer is away: it cannot be asked now, and nothing was learnt of the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Away {
    /// It gave no whole answer in time, or said itself that it cannot answer now.
    Unreachable,
    /// It answered in a form that is no issuer's, or that is another issuer's than the one configured. It stays so until whoever runs the cell, or the issuer, mends it.
    Unreadable,
}

impl Away {
    /// Returns its word, which a log line says and no caller is told.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Unreachable => "issuer_unreachable",
            Self::Unreadable => "issuer_unreadable",
        }
    }
}

/// Why an identity token is not believed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Untrusted {
    /// Its form is none that the program reads: it is not three parts of base64url with no padding; its header or its claims are no JSON object, or write a member twice; its header names no method, names its key by no text, or asks that an extension be understood; a claim that each identity token has is missing or is of another type, as a time that is not a whole number; or the nonce or the authorised party that it names is no text.
    Unread,
    /// It is not signed.
    Unsigned,
    /// It says that it is signed by a method that the program does not take, or that the key that it names is not of.
    Method,
    /// It names a key that the issuer does not publish, or names none where none could have signed it.
    UnknownKey,
    /// Several of the issuer's keys could be the one that it names, or could have signed it where it names none.
    SeveralKeys,
    /// The key that it names did not sign it, nor, where it names none, the one that could have.
    Signature,
    /// It says itself that it is a token of another use than to say who a person is.
    NotIdentity,
}

impl Untrusted {
    /// Returns its word, which a log line says and no caller is told.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Unread => "token_unread",
            Self::Unsigned => "token_unsigned",
            Self::Method => "token_method",
            Self::UnknownKey => "token_unknown_key",
            Self::SeveralKeys => "token_several_keys",
            Self::Signature => "token_signature",
            Self::NotIdentity => "token_not_identity",
        }
    }
}
