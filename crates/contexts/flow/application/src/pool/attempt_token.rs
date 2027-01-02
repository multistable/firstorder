// SPDX-License-Identifier: Apache-2.0
//! The attempt token: what a claim hands, and the answer to a report gives anew, by which what runs an attempt calls the program. The program signs it and keeps nothing of it, so that the check of one asks no store: its text says whose it is, and its signature that the program said so.

use access_application::{NoBearer, Token, TokenEnding};
use serde::{Deserialize, Serialize};
use serde_json::json;
use wire::access::{Kind, OrganisationId, Signatures, Unsigned};
use wire::flow::{AttemptRef, AttemptToken, HandedOrder};
use wire::{AttemptText, Open, Time};

use crate::claim::Handed;
use crate::failure::Failure;

/// How long an attempt token lasts from when a claim hands it, or the answer to a report gives it, in whole seconds: 30 minutes.
pub const ATTEMPT_TOKEN_SECONDS: u32 = 30 * 60;

/// Whom an attempt token is of, as the token says it, whose end the store's time has not reached: what an act for an attempt takes, so that none is done by a token that was not judged whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttemptBearer {
    /// The attempt, by its card, its turn and its number.
    #[serde(flatten)]
    pub attempt: AttemptRef,
    /// The kind of its session.
    pub kind: Open<Kind>,
    /// When the token ends: from then on it says nothing.
    pub ends: Time,
}

/// What an attempt token says, where its signature holds, whose end nobody has judged yet: so it opens nothing, and says which attempt a request is of before any store is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedAttempt {
    /// The organisation of the attempt.
    organisation: OrganisationId,
    /// Whom the token is of, where it has not ended.
    bearer: AttemptBearer,
}

impl SignedAttempt {
    /// Returns the organisation of the attempt that the token is of.
    #[must_use]
    pub const fn organisation(&self) -> &OrganisationId {
        &self.organisation
    }

    /// Returns the attempt that the token is of.
    #[must_use]
    pub const fn attempt_ref(&self) -> AttemptRef {
        self.bearer.attempt
    }

    /// Returns whom the token is of, where it lasts at `at`. `at` is the store's time, as the end that the token says is, so that no two clocks are compared.
    ///
    /// # Errors
    ///
    /// [`NoAttempt::Ended`], from the token's end on.
    pub fn lasting(self, at: Time) -> Result<AttemptBearer, NoAttempt> {
        if at >= self.bearer.ends {
            return Err(NoAttempt::Ended(self.bearer.ends));
        }
        Ok(self.bearer)
    }
}

/// Why a text says no attempt, as the first of these that is so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoAttempt {
    /// It is no token of ours, or there is none.
    NotOurs,
    /// It is a token of ours of another type, as a laptop's, a pool's and an automation's are.
    AnotherType,
    /// It is an attempt token of another organisation than the one asked.
    Elsewhere,
    /// Its signature is not that of a key that the program knows.
    NotSigned,
    /// It ran out, then: nothing ends one sooner.
    Ended(Time),
}

impl From<NoAttempt> for NoBearer {
    /// Returns why a request that shows such a text has no bearer, whose refusal every endpoint answers. That it is not ours, of another type or not signed is one answer, so that a caller learns nothing of which it was.
    fn from(why: NoAttempt) -> Self {
        match why {
            NoAttempt::NotOurs | NoAttempt::AnotherType | NoAttempt::NotSigned => Self::Unknown,
            NoAttempt::Elsewhere => Self::Elsewhere,
            NoAttempt::Ended(at) => Self::Ended(TokenEnding::RanOut(at)),
        }
    }
}

/// Returns what the attempt token that a request shows as `shown` says, where the organisation that it names is `org`, the text that the request's address gives for its organisation, and its signature is by a key of `signatures`; or why it says none. Whether it has ended is [`SignedAttempt::lasting`]'s to say, so that this asks no store, and nothing outside the program.
///
/// A text that names another organisation is of elsewhere, signed or not, so that no answer tells whether a token of another organisation is a true one.
///
/// It does not tell whether the attempt still lives: one that was stopped, that lapsed or that is gone has a token that lasts to its end all the same. Whoever acts for the attempt asks the store that, with what it acts on.
///
/// A token is judged once, as its request arrives: a request whose body comes late, within the time that its endpoint waits for one, is answered though its token ends meanwhile.
///
/// A token has more than one text that says its attempt: beside a signature (r, s), (r, n − s) holds too, where n is the order of the curve, and whoever holds the one can write the other. So no caller of this may know a token again, or bar one, by its text or by a hash of it.
///
/// # Errors
///
/// [`NoAttempt`], whose `NoBearer` is the refusal, and never [`NoAttempt::Ended`]. Nothing that a text says is read before its signature holds, but the organisation and the key that it names.
pub fn attempt_of(
    org: &str,
    shown: Option<&str>,
    signatures: &impl Signatures,
) -> Result<SignedAttempt, NoAttempt> {
    let text = shown.ok_or(NoAttempt::NotOurs)?;
    let (token, signature) = AttemptText::read(text).ok_or_else(|| match Token::read(text) {
        Ok(_) => NoAttempt::AnotherType,
        Err(_) => NoAttempt::NotOurs,
    })?;
    if token.organisation.as_str() != org {
        return Err(NoAttempt::Elsewhere);
    }
    if !signatures.holds(&token.key, token.covered().as_bytes(), &signature) {
        return Err(NoAttempt::NotSigned);
    }
    let bearer = serde_json::from_slice(&token.says).map_err(|_| NoAttempt::NotOurs)?;
    Ok(SignedAttempt {
        organisation: token.organisation,
        bearer,
    })
}

/// The one field of a work order that its attempt token says too, which an order of any shape has.
#[derive(Deserialize)]
struct Says {
    /// The kind of the turn's session.
    kind: Open<Kind>,
}

/// Returns the attempt token of `handed`, an attempt that a claim hands a pool of `organisation`, signed by the key of `signatures` that signs. It ends [`ATTEMPT_TOKEN_SECONDS`] after the claim's own time.
///
/// # Errors
///
/// [`Failure::NoToken`] where it was not signed, and [`Failure::Flow`] where the work order says no kind of session.
pub(super) async fn attempt_token(
    organisation: &OrganisationId,
    handed: &Handed,
    signatures: &impl Signatures,
) -> Result<AttemptToken, Failure> {
    let bearer = AttemptBearer {
        attempt: handed.attempt,
        kind: kind_of(&handed.order.order)?,
        ends: handed.at.plus_seconds(ATTEMPT_TOKEN_SECONDS),
    };
    signed(organisation, &bearer, signatures).await
}

/// Returns a token anew of the attempt that `bearer` is of, in `organisation`, which ends [`ATTEMPT_TOKEN_SECONDS`] after `at`, the store's time, and is signed by the key of `signatures` that signs. None where half of what a token lasts, or more, is left of `bearer`'s at `at`: so a turn host that reports each minute is given one once in 15 minutes, and holds one that lasts through 15 in which it cannot reach the program. The one that it showed is taken until its own end all the same, since the program keeps nothing of either.
///
/// # Errors
///
/// [`Failure::NoToken`] where it was not signed.
pub(crate) async fn renewed(
    organisation: &OrganisationId,
    bearer: &AttemptBearer,
    at: Time,
    signatures: &impl Signatures,
) -> Result<Option<AttemptToken>, Failure> {
    if bearer.ends.seconds_since(at) >= i64::from(ATTEMPT_TOKEN_SECONDS / 2) {
        return Ok(None);
    }
    let anew = AttemptBearer {
        ends: at.plus_seconds(ATTEMPT_TOKEN_SECONDS),
        ..bearer.clone()
    };
    signed(organisation, &anew, signatures).await.map(Some)
}

/// Returns the attempt token that says `bearer`, of `organisation`, signed by the key of `signatures` that signs.
///
/// # Errors
///
/// [`Failure::NoToken`] where it was not signed.
async fn signed(
    organisation: &OrganisationId,
    bearer: &AttemptBearer,
    signatures: &impl Signatures,
) -> Result<AttemptToken, Failure> {
    let text = AttemptText {
        organisation: organisation.clone(),
        key: signatures.signing_key().clone(),
        says: json!(bearer).to_string().into_bytes(),
    };
    let signature = signatures.sign(text.covered().as_bytes()).await;
    let signature = signature.map_err(|Unsigned| Failure::NoToken)?;
    AttemptToken::try_from(text.signed(&signature)).map_err(|_| Failure::NoToken)
}

/// Returns the kind of session that `order` says.
///
/// # Errors
///
/// [`Failure::Flow`] where it says none, which no order that the program writes does.
fn kind_of(order: &HandedOrder) -> Result<Open<Kind>, Failure> {
    let says: Says = serde_json::from_value(json!(order)).map_err(|_| {
        Failure::Flow(flow_ports::Failure::Corrupt(
            "A work order says no kind of session.".to_owned(),
        ))
    })?;
    Ok(says.kind)
}
