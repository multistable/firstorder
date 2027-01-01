// SPDX-License-Identifier: Apache-2.0
//! An identity token as an issuer writes it: three parts, signed, by the rules of RFC 7515, <https://www.rfc-editor.org/rfc/rfc7515>, and what its claims say once its signature is checked. Nothing here writes a word of a token: a failure is a case, and holds nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Formatter};

use access_domain::Email;
use access_domain::sign_in::{self, ClaimedAddress, Claims, Client, Nonce, Subject};
use access_domain::workload::WorkloadClaims;
use access_ports::Untrusted;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jiff::Timestamp;
use serde::de::{Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};
use wire::{Time, policy};

use super::keys::{Keys, Method};

/// An identity token whose header is read, and whose signature is not checked yet: nothing of its claims is read before that, but for whose token it says that it is, by [`Token::says`], for which nothing is believed.
pub(super) struct Token<'text> {
    /// Its first two parts, as they are written, which its signature signs.
    signed: &'text str,
    /// Its signature.
    signature: Vec<u8>,
    /// Its claims, as bytes that nobody vouches for yet.
    claims: Vec<u8>,
    /// The method that its header says that it is signed by.
    method: Method,
    /// The id of the key that its header names, where it names one.
    key: Option<String>,
}

impl<'text> Token<'text> {
    /// Reads `text` into its parts, and its header into the method and the key that it names.
    ///
    /// # Errors
    ///
    /// [`Untrusted::Unread`] where it is not three parts of base64url with no padding, or its header is no JSON object, writes a member twice, holds `crit`, which asks that an extension be understood, names no method, or names its method or its key by no text; [`Untrusted::Unsigned`] where its method is `none`; and [`Untrusted::Method`] where it is any other than the two that the program takes, each symmetric one among them.
    pub(super) fn read(text: &'text str) -> Result<Self, Untrusted> {
        let (signed, signature) = text.rsplit_once('.').ok_or(Untrusted::Unread)?;
        let (header, claims) = signed.split_once('.').ok_or(Untrusted::Unread)?;
        // A further part leaves a `.` in the claims, which is no character of base64url.
        let signature = part(signature)?;
        let claims = part(claims)?;
        let mut header = Members::read(&part(header)?)?;
        if header.take("crit").is_some() {
            return Err(Untrusted::Unread);
        }
        let method = header.text("alg")?.ok_or(Untrusted::Unread)?;
        if method == "none" {
            return Err(Untrusted::Unsigned);
        }
        Ok(Self {
            signed,
            signature,
            claims,
            method: Method::named(&method).ok_or(Untrusted::Method)?,
            key: header.text("kid")?,
        })
    }

    /// Whether the token says that `issuer` gave it. Nobody vouches for that yet: it says whom to ask, or that nobody is to be asked, and is no more than the word of whoever shows the token.
    ///
    /// # Errors
    ///
    /// [`Untrusted::Unread`] where its claims are no JSON object or write a member twice, or name no issuer.
    pub(super) fn says(&self, issuer: &sign_in::Issuer) -> Result<bool, Untrusted> {
        let said = Members::read(&self.claims)?.text("iss")?;
        Ok(said.ok_or(Untrusted::Unread)? == issuer.as_str())
    }

    /// Returns the members of what the token says, where its key is one of `keys` and signed it.
    ///
    /// # Errors
    ///
    /// Where [`Keys::of`] finds it no key, what that says; [`Untrusted::Signature`] where the key did not sign it, before anything of its claims is read; and [`Untrusted::Unread`] where its claims are no JSON object or write a member twice.
    pub(super) fn signed_by(&self, keys: &Keys) -> Result<Members, Untrusted> {
        let key = keys.of(self.key.as_deref(), self.method)?;
        if !key.signed(self.signed.as_bytes(), &self.signature) {
            return Err(Untrusted::Signature);
        }
        Members::read(&self.claims)
    }

    /// Whether the token may be taken by the keys that the issuer publishes later than those by which it was refused for `why`: none of these is known to be its own. It names one that is not among them; or it names none, and none serves, several could, or the one that serves did not sign it. An issuer that names no key may show two for a while as it changes them, and one alone after. A token that names a key which is among them is refused by that key, and by no later one.
    pub(super) fn may_be_of_a_later_key(&self, why: Untrusted) -> bool {
        match why {
            Untrusted::UnknownKey => true,
            Untrusted::SeveralKeys | Untrusted::Signature => self.key.is_none(),
            Untrusted::Unread
            | Untrusted::Unsigned
            | Untrusted::Method
            | Untrusted::NotIdentity => false,
        }
    }
}

/// Returns the bytes of `text`, one part of a token.
fn part(text: &str) -> Result<Vec<u8>, Untrusted> {
    URL_SAFE_NO_PAD.decode(text).map_err(|_| Untrusted::Unread)
}

/// Returns what a token claims of its person's address: `email`, the address, and `verified`, whether the issuer verified it, a JSON boolean by the standard and a text of one from some issuers.
fn address(email: Option<Value>, verified: Option<Value>) -> ClaimedAddress {
    let verified = verified.and_then(|said| {
        said.as_bool()
            .or_else(|| said.as_str().and_then(|said| said.parse().ok()))
    });
    let email = email.and_then(|email| email.as_str()?.parse::<policy::Email>().ok());
    match (verified, email) {
        (Some(true), Some(email)) => ClaimedAddress::Verified(Email::read(&email)),
        (Some(false), _) => ClaimedAddress::Unverified,
        (Some(true), None) | (None, _) => ClaimedAddress::Unsaid,
    }
}

/// Returns the texts of `value`, which is a text or a list of texts; none where it is neither.
fn texts(value: &Value) -> Option<BTreeSet<String>> {
    match value.as_array() {
        Some(list) => list
            .iter()
            .map(|one| one.as_str().map(str::to_owned))
            .collect(),
        None => value.as_str().map(|one| BTreeSet::from([one.to_owned()])),
    }
}

/// The members of a JSON object, of which no two have one name: two readers of an object that writes a name twice may each take another of the two. It sees its own members' names alone, and not those of an object inside it, of which the program reads none.
pub(super) struct Members(Map<String, Value>);

impl Members {
    /// Returns what a person's identity token claims, each claim taken into its type and out of the members, so that what is left is what the issuer states beside.
    ///
    /// # Errors
    ///
    /// [`Untrusted::NotIdentity`] where the token names a use that is not to say who a person is; and [`Untrusted::Unread`] where a claim that each identity token has is missing or is of another type, or the nonce or the authorised party that it names is no text.
    pub(super) fn claims(mut self) -> Result<Claims, Untrusted> {
        // An issuer that gives several tokens of one form says in this claim which one each is.
        if self
            .take("token_use")
            .is_some_and(|named| named.as_str() != Some("id"))
        {
            return Err(Untrusted::NotIdentity);
        }
        let client = |id: String| Client::read(&id).map_err(|_| Untrusted::Unread);
        let issuer = self.text("iss")?.ok_or(Untrusted::Unread)?;
        Ok(Claims {
            issuer: sign_in::Issuer::read(&issuer).map_err(|_| Untrusted::Unread)?,
            subject: self.subject()?,
            audiences: self
                .audiences()?
                .into_iter()
                .map(client)
                .collect::<Result<_, _>>()?,
            authorised_party: self.text("azp")?.map(client).transpose()?,
            issued: self.time("iat")?,
            ends: self.time("exp")?,
            nonce: self
                .text("nonce")?
                .and_then(|nonce| Nonce::read(&nonce).ok()),
            address: address(self.take("email"), self.take("email_verified")),
            stated: self.stated(),
        })
    }

    /// Returns what a workload's identity token claims.
    ///
    /// # Errors
    ///
    /// [`Untrusted::Unread`] where one of its claims is missing or is of another type, but the time that it begins, which it may leave out.
    pub(super) fn workload(mut self) -> Result<WorkloadClaims, Untrusted> {
        let says_when = self.0.contains_key("nbf");
        Ok(WorkloadClaims {
            subject: self.subject()?,
            audiences: self.audiences()?,
            begins: says_when.then(|| self.time("nbf")).transpose()?,
            issued: self.time("iat")?,
            ends: self.time("exp")?,
        })
    }

    /// Takes out whom the token is said of.
    fn subject(&mut self) -> Result<Subject, Untrusted> {
        let subject = self.text("sub")?.ok_or(Untrusted::Unread)?;
        Subject::read(&subject).map_err(|_| Untrusted::Unread)
    }

    /// Takes out whom the token is for.
    fn audiences(&mut self) -> Result<BTreeSet<String>, Untrusted> {
        let audiences = self.take("aud");
        audiences.as_ref().and_then(texts).ok_or(Untrusted::Unread)
    }

    /// Reads `bytes`, one part of a token.
    fn read(bytes: &[u8]) -> Result<Self, Untrusted> {
        serde_json::from_slice(bytes).map_err(|_| Untrusted::Unread)
    }

    /// Takes out the member `name`; none where there is none.
    fn take(&mut self, name: &str) -> Option<Value> {
        self.0.remove(name)
    }

    /// Takes out the member `name`, which is a text; none where there is none.
    fn text(&mut self, name: &str) -> Result<Option<String>, Untrusted> {
        self.take(name)
            .map(|value| value.as_str().map(str::to_owned).ok_or(Untrusted::Unread))
            .transpose()
    }

    /// Takes out the member `name`, which is an instant: a whole number of seconds since the Unix epoch.
    fn time(&mut self, name: &str) -> Result<Time, Untrusted> {
        self.take(name)
            .and_then(|value| Timestamp::from_second(value.as_i64()?).ok())
            .map(Time::from)
            .ok_or(Untrusted::Unread)
    }

    /// Returns each member that is left and is a text or a list of texts, by its name.
    fn stated(self) -> BTreeMap<String, BTreeSet<String>> {
        self.0
            .into_iter()
            .filter_map(|(name, value)| Some((name, texts(&value)?)))
            .collect()
    }
}

impl<'de> Deserialize<'de> for Members {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(Once)
    }
}

/// Reads an object member by member, each name once.
struct Once;

impl<'de> Visitor<'de> for Once {
    type Value = Members;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("an object that writes no member twice")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut object: A) -> Result<Members, A::Error> {
        let mut members = Map::new();
        while let Some((name, value)) = object.next_entry()? {
            if members.insert(name, value).is_some() {
                return Err(A::Error::custom("a member is written twice"));
            }
        }
        Ok(Members(members))
    }
}
