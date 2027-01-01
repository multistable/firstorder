// SPDX-License-Identifier: Apache-2.0
//! The forge's deliveries, as a port: how one that arrived is told from anyone else's, and how it is read, by whoever holds the secret that the forge signs with, and holds no forge.

use std::fmt::{self, Display, Formatter};

use http::HeaderMap;
use landing_domain::{Envelope, Heading, Said};
use wire::landing::EventName;

use crate::Unreadable;

/// The deliveries (of the forge) as they arrive, each a request's headers and its body. It asks the forge nothing: it proves a delivery by the secret that it holds, and reads it.
///
/// It is apart from [`Forge`](crate::Forge), which asks the forge with the program's own credential: what takes a delivery in answers whoever calls, so it holds no credential that acts at the forge, and the secret that it holds is in no hand that asks.
pub trait Deliveries: Send + Sync {
    /// Returns the heading of the delivery whose headers are `headers` and whose body is `body`, byte for byte as it arrived, where the forge signed that body. The signature is judged before anything else of the delivery is read.
    ///
    /// # Errors
    ///
    /// The first case of [`Unverified`] that holds, in the order of the cases.
    fn proven(&self, headers: &HeaderMap, body: &[u8]) -> Result<Heading, Unverified>;

    /// Returns the envelope of the delivery whose heading is `heading` and whose body is `body`. It reads what it is handed: [`Deliveries::proven`] says whether it is the forge's.
    ///
    /// # Errors
    ///
    /// Why the body did not read, which names nothing of it.
    fn envelope(&self, heading: Heading, body: &[u8]) -> Result<Envelope, Unreadable>;

    /// Returns what the delivery says whose event is `event` and whose body is `body`, as [`Forge::told`](crate::Forge::told) does of the body that was kept.
    ///
    /// # Errors
    ///
    /// As [`Forge::told`](crate::Forge::told) fails.
    fn told(&self, event: &EventName, body: &str) -> Result<Said, Unreadable>;
}

/// Why a delivery was not taken for the forge's. No case holds anything of the delivery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unverified {
    /// It carries no signature.
    NoSignature,
    /// Its signature is not the forge's of this body under this secret: another body's, another secret's, of the old digest, or of no form of a signature. Which of these it was is not said.
    Mismatched,
    /// Its signature holds, and it carries no id, or none that is plain text.
    NoId,
    /// Its signature holds, and it carries no name of an event, or none that is plain text.
    NoEvent,
}

impl Display for Unverified {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NoSignature => "The delivery carries no signature.",
            Self::Mismatched => "The delivery's signature is not the forge's.",
            Self::NoId => "The delivery carries no id.",
            Self::NoEvent => "The delivery carries no name of its event.",
        })
    }
}
