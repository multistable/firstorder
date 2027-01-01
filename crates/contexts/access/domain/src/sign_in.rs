// SPDX-License-Identifier: Apache-2.0
//! What decides who is signed in. First, that whoever signs in answers the request that was made: the request to sign in, which the program keeps from when a person asks until their issuer sends them back; the judgement of that return against it; and the judgement of what the issuer's identity token claims, once its signature is checked. Then, which member they are: the invitation by which a member first signs in, and the binding that ties them to one identity from then on. Beside the two, for the person who runs `up` on their own machine, who has no issuer: the opening of its pages, by whose code they are signed in once. Last, what the program keeps of the browser that they signed in from: its sign-in, by which it is known as theirs at each request.
//!
//! Each judgement answers with a value that nothing else makes, and the next asks for it: no claims are judged but on a [`Returned`], nobody is known by their issuer, or found among the members, but through a [`Proven`], nobody is signed in, or unbound, but by an [`Admitted`] or an [`Unbound`], and no browser's sign-in is made but from an [`Admitted`].

mod binding;
mod browser;
mod claims;
mod invitation;
mod opening;
mod request;

pub use crate::drawn::{Digest, NotDrawn};
pub use binding::{Admitted, Binding, Member, NotAdmitted, NotBound, Unbound, admit, unbind};
pub use browser::{SignIn, SignInSecret};
pub(crate) use claims::AHEAD;
pub use claims::{
    ClaimedAddress, Claims, Client, Expected, Identity, Issuer, NotAClient, NotASubject,
    NotAnIssuer, NotProven, Proven, Required, Subject, judge,
};
pub use invitation::{Invitation, InvitationCode};
pub use opening::{NotOpened, Opening, OpeningCode};
pub use request::{
    Asked, Challenge, Draws, Nonce, NotReturned, Request, RequestState, Return, Returned, Secret,
    Use, Verifier, ask,
};
