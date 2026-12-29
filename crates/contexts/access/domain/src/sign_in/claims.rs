// SPDX-License-Identifier: Apache-2.0
//! What an identity token claims, and whether it is the token of this request to sign in: from the issuer that is trusted, for this program alone, within its time, in answer to this request, and with what is required of everyone who signs in.
//!
//! Whether the issuer signed the token is judged before, by whatever read it into [`Claims`], and is not judged here. The rules are those of `OpenID` Connect Core 1.0, section 3.1.3.7, <https://openid.net/specs/openid-connect-core-1_0.html#IDTokenValidation>, and are stricter in two places, which [`judge`] names.

use std::collections::{BTreeMap, BTreeSet};

use wire::Time;

use super::request::{Nonce, Returned};
use crate::Email;

/// How many seconds ahead of the program's time an identity token may say that it was issued, since two clocks differ.
const AHEAD: u32 = 60;

/// An issuer: whom a cell trusts to say who a person is, by its name. Two names are one issuer only where each character is the same: neither is folded, trimmed or read as an address.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Issuer(String);

impl Issuer {
    /// Reads an issuer from `name`, as a configuration or a token writes it.
    ///
    /// # Errors
    ///
    /// [`NotAnIssuer`] where `name` is empty, so that a configuration that names none trusts none, and never a token that names none.
    pub fn read(name: &str) -> Result<Self, NotAnIssuer> {
        if name.is_empty() {
            return Err(NotAnIssuer);
        }
        Ok(Self(name.to_owned()))
    }

    /// Returns its name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Why a text is no issuer's name: it is empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAnIssuer;

/// The subject (of an identity): the issuer's own id for a person, which it gives nobody else, 1 to 255 characters of ASCII, its case kept: `OpenID` Connect Core 1.0, section 2.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Subject(String);

impl Subject {
    /// How many characters a subject holds at most.
    const LONGEST: usize = 255;

    /// Reads a subject from `text`.
    ///
    /// # Errors
    ///
    /// [`NotASubject`] where `text` is empty, is longer than 255 characters, or holds one that is not ASCII.
    pub fn read(text: &str) -> Result<Self, NotASubject> {
        if text.is_empty() || text.len() > Self::LONGEST || !text.is_ascii() {
            return Err(NotASubject);
        }
        Ok(Self(text.to_owned()))
    }

    /// Returns it as the issuer writes it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Why a text is no subject: it is not 1 to 255 characters of ASCII. It holds nothing of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotASubject;

/// The identity by which an issuer knows a person: the issuer and its subject for them, which only together name one person.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Identity {
    /// The issuer.
    pub issuer: Issuer,
    /// Its own id for the person.
    pub subject: Subject,
}

/// A client (of an issuer): a program that an issuer signs people in to, by the id that the issuer knows it by. This program is one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Client(String);

impl Client {
    /// Reads a client from `id`, as a configuration or a token writes it.
    ///
    /// # Errors
    ///
    /// [`NotAClient`] where `id` is empty, so that a configuration that names none takes no token that names none.
    pub fn read(id: &str) -> Result<Self, NotAClient> {
        if id.is_empty() {
            return Err(NotAClient);
        }
        Ok(Self(id.to_owned()))
    }
}

/// Why a text is no client's id: it is empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAClient;

/// What an identity token claims of its person's address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClaimedAddress {
    /// The issuer says that it verified this address to be theirs.
    Verified(Email),
    /// The issuer says that it did not verify the address.
    Unverified,
    /// The token names no address, or does not say whether it was verified, which is never taken for a yes.
    Unsaid,
}

/// The claims (of an identity token) whose signature is checked, each read once from the token into its type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claims {
    /// Who issued it.
    pub issuer: Issuer,
    /// Whom it is said of, as the issuer knows them.
    pub subject: Subject,
    /// Its audiences: the clients that it is for.
    pub audiences: BTreeSet<Client>,
    /// Its authorised party: the client that it was issued to, where it names one.
    pub authorised_party: Option<Client>,
    /// When it was issued.
    pub issued: Time,
    /// When it ends: from this instant on it is not taken.
    pub ends: Time,
    /// The nonce that it repeats; none where it repeats none, or a text that is no nonce of ours.
    pub nonce: Option<Nonce>,
    /// What it says of the person's address.
    pub address: ClaimedAddress,
    /// Each further claim that is a text or a list of texts, by its name, with its texts.
    pub stated: BTreeMap<String, BTreeSet<String>>,
}

/// A claim that is required of everyone who signs in: it is met where the claim of this name is this text, or a list that holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Required {
    /// The claim's name.
    pub name: String,
    /// The text that it must hold.
    pub value: String,
}

/// What a cell expects of every identity token, as its configuration says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expected {
    /// The one issuer that it trusts.
    pub issuer: Issuer,
    /// This program, as that issuer knows it.
    pub client: Client,
    /// The claims that it requires, in the order in which they are judged.
    pub required: Vec<Required>,
}

/// Why an identity token's claims are refused, in the order in which they are judged. No case holds a value that the token gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotProven {
    /// It is not from the issuer that is trusted.
    Issuer,
    /// It was not made for this program alone.
    Audience,
    /// It has ended.
    Ended,
    /// It was issued more than 60 seconds ahead of the program's time.
    Ahead,
    /// It does not repeat the nonce of this request.
    Nonce,
    /// It lacks a claim that the configuration requires, or the value that it requires of one. The name is the configuration's, for the program's own log: what the person is told leaves it out.
    Required(String),
}

/// What the claims of an identity token proved: who the issuer says the person is, and their address where the issuer verified it.
///
/// Only [`judge`] makes one: no code outside it can build it, so nobody is known by an identity that was not judged. Of these two, the first compiles, since it reads the identity of one that it is given, and the second, which builds one of an identity, is refused:
///
/// ```
/// use firstorder_access_domain::sign_in::{Identity, Proven};
///
/// fn read(proven: &Proven) -> &Identity {
///     proven.identity()
/// }
/// ```
///
/// ```compile_fail,E0451
/// use firstorder_access_domain::sign_in::{Identity, Proven};
///
/// fn forged(identity: Identity) -> Proven {
///     Proven { identity, verified: None }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proven {
    /// The identity.
    identity: Identity,
    /// The address that the issuer verified, where it did.
    verified: Option<Email>,
}

impl Proven {
    /// Returns the identity by which the issuer knows the person.
    #[must_use]
    pub const fn identity(&self) -> &Identity {
        &self.identity
    }

    /// Returns the address that the issuer verified to be the person's; none where it does not say so.
    #[must_use]
    pub const fn verified(&self) -> Option<&Email> {
        self.verified.as_ref()
    }
}

/// Returns what `claims` prove of who signs in, for the request that `returned` holds, at `at`, as the cell's configuration `expected` has it.
///
/// It is stricter than the standard in two places. A token may be for further clients where its reader trusts them, and a cell trusts none, so this program must be the only one. And a token that names a party that it was issued to must name this program, which the standard only recommends.
///
/// # Errors
///
/// The first case of [`NotProven`] that holds.
pub fn judge(
    claims: Claims,
    expected: &Expected,
    returned: &Returned<'_>,
    at: Time,
) -> Result<Proven, NotProven> {
    if claims.issuer != expected.issuer {
        return Err(NotProven::Issuer);
    }
    let alone = claims.audiences.len() == 1 && claims.audiences.contains(&expected.client);
    let issued_to_another = claims
        .authorised_party
        .is_some_and(|party| party != expected.client);
    if !alone || issued_to_another {
        return Err(NotProven::Audience);
    }
    if at >= claims.ends {
        return Err(NotProven::Ended);
    }
    if claims.issued > at.plus_seconds(AHEAD) {
        return Err(NotProven::Ahead);
    }
    if claims.nonce.as_ref() != Some(&returned.request().nonce) {
        return Err(NotProven::Nonce);
    }
    let unmet = expected.required.iter().find(|required| {
        claims
            .stated
            .get(&required.name)
            .is_none_or(|texts| !texts.contains(&required.value))
    });
    if let Some(required) = unmet {
        return Err(NotProven::Required(required.name.clone()));
    }
    Ok(Proven {
        identity: Identity {
            issuer: claims.issuer,
            subject: claims.subject,
        },
        verified: match claims.address {
            ClaimedAddress::Verified(address) => Some(address),
            ClaimedAddress::Unverified | ClaimedAddress::Unsaid => None,
        },
    })
}
