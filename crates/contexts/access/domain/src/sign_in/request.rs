// SPDX-License-Identifier: Apache-2.0
//! A request to sign in to one organisation: what the program keeps of it, what goes to the issuer, what the browser that asked keeps, and the judgement of a return against it.
//!
//! The flow is `OpenID` Connect's code flow with a proof key. The request's state leaves in an address and comes back in one, so whoever sees either address holds it. The browser's secret is in no address: without it a person could be sent somebody else's return, and be signed in as them, against which RFC 6749, section 10.12, <https://www.rfc-editor.org/rfc/rfc6749#section-10.12>, has a return bound to the browser that asked.

use std::fmt::{self, Debug, Formatter};

use wire::Time;
use wire::access::OrganisationId;

use super::invitation::InvitationCode;
use crate::drawn::{Digest, Drawn, NotDrawn, value};

value!(
    /// The secret (of a request to sign in): what the browser that asked keeps and no address shows, by which a return is known to be that browser's. The program keeps its digest alone.
    Secret
);

impl Secret {
    /// Returns its digest, by which alone the program keeps it.
    #[must_use]
    pub fn digest(&self) -> Digest {
        Digest::of(self.written())
    }
}

value!(
    /// The nonce of a request: what goes to the issuer, and what the identity token must repeat.
    Nonce
);
value!(
    /// The verifier of a request: the secret by which the program proves, when it exchanges the issuer's code, that it is what began the request. The issuer is sent its [`Challenge`] first, and the verifier only then.
    Verifier
);

impl Verifier {
    /// Returns the challenge that is sent in its place: the sha256 of its characters, in the URL-safe alphabet, unpadded, the method `S256` of RFC 7636, section 4.2, <https://www.rfc-editor.org/rfc/rfc7636#section-4.2>.
    #[must_use]
    pub fn challenge(&self) -> Challenge {
        Challenge(Drawn::made(Digest::of(self.written()).bytes()))
    }
}

/// The challenge of a verifier, which goes to the issuer when the request begins and from which the verifier is not found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Challenge(Drawn);

impl Challenge {
    /// Returns it as it is written.
    #[must_use]
    pub fn written(&self) -> &str {
        self.0.written()
    }
}

/// The state (of a request to sign in): what goes to the issuer and comes back in the return, written as its organisation's id, `_` and 43 characters, so that the organisation whose store holds the request is known before anything is read. No organisation's id holds an underscore, so the first one sets the parts off. The program keeps its digest alone.
#[derive(Clone, PartialEq, Eq)]
pub struct RequestState {
    /// The organisation that it names.
    organisation: OrganisationId,
    /// The whole of it, as it is written.
    text: String,
}

impl RequestState {
    /// Returns the state of `organisation` whose characters are `random`.
    fn made(organisation: &OrganisationId, random: &[u8; 32]) -> Self {
        Self {
            organisation: organisation.clone(),
            text: Drawn::made(random).written_beside(organisation),
        }
    }

    /// Reads a state from `text`, as a return brings it.
    ///
    /// # Errors
    ///
    /// [`NotDrawn`] where `text` is not an organisation's id, `_` and 43 characters of the URL-safe alphabet.
    pub fn read(text: &str) -> Result<Self, NotDrawn> {
        let (organisation, _) = Drawn::read_beside_its_organisation(text)?;
        Ok(Self {
            organisation,
            text: text.to_owned(),
        })
    }

    /// Returns the organisation that it names.
    #[must_use]
    pub const fn organisation(&self) -> &OrganisationId {
        &self.organisation
    }

    /// Returns its digest, by which alone a store keeps a request and finds it.
    #[must_use]
    pub fn digest(&self) -> Digest {
        Digest::of(&self.text)
    }

    /// Returns it as it is written, for the address that sends the browser to the issuer.
    #[must_use]
    pub fn written(&self) -> &str {
        &self.text
    }
}

impl Debug for RequestState {
    /// Writes the type, and never the organisation or the characters.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("RequestState(…)")
    }
}

/// The random bytes of one request, 32 for each of its four values, which its caller draws. It has no `Debug`, since the bytes are the request's secrets.
pub struct Draws {
    /// The state's.
    pub state: [u8; 32],
    /// The secret's.
    pub secret: [u8; 32],
    /// The nonce's.
    pub nonce: [u8; 32],
    /// The verifier's.
    pub verifier: [u8; 32],
}

/// A request (to sign in): what the program keeps from when a person asks to sign in to one organisation until their issuer sends them back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    /// The organisation that the person asked to sign in to.
    pub organisation: OrganisationId,
    /// The digest of its state.
    pub state: Digest,
    /// The digest of its secret.
    pub secret: Digest,
    /// Its nonce, whole, since an identity token's is compared with it.
    pub nonce: Nonce,
    /// Its verifier, whole, since the exchange of the issuer's code sends it.
    pub verifier: Verifier,
    /// The digest of the invitation's code that the person showed as they asked; none where they showed none. It is kept from then, since a return brings no more than the issuer was sent.
    pub invitation: Option<Digest>,
    /// When it was asked, from which each of its values lasts [`Request::LASTS`].
    pub asked: Time,
}

/// What asking to sign in gives: the request to keep, what goes to the issuer, and what the browser keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// What the program keeps.
    pub request: Request,
    /// The state, for the issuer.
    pub state: RequestState,
    /// The nonce, for the issuer.
    pub nonce: Nonce,
    /// The verifier's challenge, for the issuer.
    pub challenge: Challenge,
    /// The secret, for the browser that asked and for nothing else.
    pub secret: Secret,
}

/// Returns a request to sign in to `organisation`, asked at `at` by a person who showed `invitation`, the code of their invitation, where they showed one, and whose values are written from `draws`.
///
/// Nothing is said of the code here: whether it is the member's is judged once the issuer has said who the person is, so that whoever asks learns nothing of who was invited.
#[must_use]
pub fn ask(
    organisation: &OrganisationId,
    invitation: Option<&InvitationCode>,
    draws: &Draws,
    at: Time,
) -> Asked {
    let state = RequestState::made(organisation, &draws.state);
    let secret = Secret(Drawn::made(&draws.secret));
    let nonce = Nonce(Drawn::made(&draws.nonce));
    let verifier = Verifier(Drawn::made(&draws.verifier));
    Asked {
        challenge: verifier.challenge(),
        request: Request {
            organisation: organisation.clone(),
            state: state.digest(),
            secret: secret.digest(),
            nonce: nonce.clone(),
            verifier,
            invitation: invitation.map(InvitationCode::digest),
            asked: at,
        },
        state,
        nonce,
        secret,
    }
}

/// A return (of a request to sign in): a browser that the issuer sent back, with what it brings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Return {
    /// The state that the address of the return holds.
    pub state: RequestState,
    /// The secret that the browser keeps; none where it keeps none, or keeps a text that is no secret.
    pub secret: Option<Secret>,
}

/// Whether what signs somebody in once already did: a request, by a return, which the store that keeps it says; or an opening (of `up`'s pages), by its code, which the `up` that keeps it says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    /// It did not.
    Unused,
    /// It did.
    Used,
}

/// Why a return is refused, in the order in which it is judged. No case holds a value of the request or of the return.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotReturned {
    /// The return names another organisation than the request's.
    Organisation,
    /// The return's state is not the request's.
    State,
    /// The return comes from another browser than the one that asked: it brings no secret, or another.
    Browser,
    /// A return used the request already.
    Used,
    /// The request has ended.
    Ended,
}

/// A request whose return was judged to be its own, on which alone an identity token's claims are judged. It holds the request whole, so that whoever judged the return hands it on, and keeps nothing beside it.
///
/// Only [`Request::returned`] makes one: no code outside it can build it, so no claims are judged for a return that was not. Of these two, the first compiles, since it gives back the one that it is given, and the second, which forges another from it by filling in its fields, is refused, since every field is private:
///
/// ```
/// use firstorder_access_domain::sign_in::Returned;
///
/// fn given(one: Returned) -> Returned {
///     one
/// }
/// ```
///
/// ```compile_fail,E0451
/// use firstorder_access_domain::sign_in::Returned;
///
/// fn given(one: Returned) -> Returned {
///     Returned { ..one }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Returned {
    /// The request.
    request: Request,
}

impl Returned {
    /// Returns the request.
    #[must_use]
    pub const fn request(&self) -> &Request {
        &self.request
    }
}

impl Request {
    /// How many seconds a request lasts from when it was asked: 10 minutes.
    pub const LASTS: u32 = 10 * 60;

    /// Returns the request as returned, where `back` is its own return, at `at`, and `used` says that no return used it before.
    ///
    /// What is wrong is said in one order. The state is judged before the browser, and the browser before what the request has come to, so that only the browser that asked is told whether its request was used or has ended.
    ///
    /// # Errors
    ///
    /// The first case of [`NotReturned`] that holds.
    pub fn returned(&self, used: Use, back: &Return, at: Time) -> Result<Returned, NotReturned> {
        if back.state.organisation() != &self.organisation {
            return Err(NotReturned::Organisation);
        }
        if back.state.digest() != self.state {
            return Err(NotReturned::State);
        }
        let brought = back.secret.as_ref().map(Secret::digest);
        if brought != Some(self.secret) {
            return Err(NotReturned::Browser);
        }
        match used {
            Use::Used => return Err(NotReturned::Used),
            Use::Unused => {}
        }
        if at >= self.asked.plus_seconds(Self::LASTS) {
            return Err(NotReturned::Ended);
        }
        Ok(Returned {
            request: self.clone(),
        })
    }
}
