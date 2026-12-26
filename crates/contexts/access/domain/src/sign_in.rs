// SPDX-License-Identifier: Apache-2.0
//! What decides that whoever signs in answers the request that was made, before anything asks who they are: the request to sign in, which the program keeps from when a person asks until their issuer sends them back; the judgement of that return against it; and the judgement of what the issuer's identity token claims, once its signature is checked.
//!
//! Each judgement answers with a value that nothing else makes, and the next asks for it: no claims are judged but on a [`Returned`], and nobody is known by their issuer but through a [`Proven`].

mod claims;
mod drawn;
mod request;

pub use claims::{
    ClaimedAddress, Claims, Client, Expected, Identity, Issuer, NotASubject, NotProven, Proven,
    Required, Subject, judge,
};
pub use drawn::{Digest, NotDrawn};
pub use request::{
    Asked, Challenge, Draws, Nonce, NotReturned, Request, RequestState, Return, Returned, Secret,
    Use, Verifier, ask,
};
