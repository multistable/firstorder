// SPDX-License-Identifier: Apache-2.0
//! The deliveries (of the forge) that GitHub sends, told from anyone else's, and each read into its envelope and into what it says.
//!
//! GitHub signs a delivery's body, and nothing beside it, with the secret that its app and the program share: the header `x-hub-signature-256` holds `sha256=` and the HMAC-SHA256 of the body in hexadecimal. So a delivery whose signature holds has a body that GitHub made, while its id and the name of its event, which stand in headers of their own, are as whoever sent it wrote them, and nothing signed says when it was sent.
//!
//! [`verify`] takes the body as the bytes that arrived. A body that was parsed and written again is another body. [`envelope`] and [`said`] each parse it for themselves, since whoever takes a delivery in needs its envelope before the body is kept, and whoever acts on it reads what it says from the body that was kept.

mod events;
mod fields;
pub(crate) mod states;

use std::fmt::{self, Debug, Display, Formatter};

use http::{HeaderMap, HeaderName};
use landing_domain::{DeliveryId, Envelope, Heading, InstallationId};
use landing_ports::Unreadable;
use octocrab::models::webhook_events::verify_signature;

pub use events::{ReadEvent, said};
use fields::Fields;

/// The signature of a delivery's body. The older `x-hub-signature`, whose digest is SHA-1, is not read.
const SIGNATURE: HeaderName = HeaderName::from_static("x-hub-signature-256");

/// A delivery's id.
const ID: HeaderName = HeaderName::from_static("x-github-delivery");

/// The name of a delivery's event.
const EVENT: HeaderName = HeaderName::from_static("x-github-event");

/// The secret that GitHub signs the app's deliveries with. It is never blank, since anyone could sign with one that is, and it holds no NUL, since HMAC fills a short key with them: a secret with NULs after it is the same key without them, and NULs alone are the empty key.
pub struct Secret(String);

/// Why a text is no [`Secret`]. No case holds anything of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnfitSecret {
    /// It is empty, or white space alone.
    Blank,
    /// It holds a NUL.
    HoldsNul,
}

impl Display for UnfitSecret {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Blank => {
                "The secret that the forge signs its deliveries with is empty, or white space alone."
            }
            Self::HoldsNul => {
                "The secret that the forge signs its deliveries with holds a NUL character."
            }
        })
    }
}

impl Secret {
    /// Returns the secret `text`, character by character as it was set at the forge.
    ///
    /// # Errors
    ///
    /// The first of these that holds: [`UnfitSecret::Blank`], [`UnfitSecret::HoldsNul`].
    pub fn new(text: String) -> Result<Self, UnfitSecret> {
        if text.trim().is_empty() {
            return Err(UnfitSecret::Blank);
        }
        if text.contains('\0') {
            return Err(UnfitSecret::HoldsNul);
        }
        Ok(Self(text))
    }
}

impl Debug for Secret {
    /// Writes that it is a secret, and nothing of it, its length included.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("Secret(…)")
    }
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

/// Returns the heading of the delivery whose headers are `headers` and whose body is `body`, byte for byte as it arrived, where the forge signed that body with `secret`.
///
/// The signature is judged before anything else of the delivery is read. GitHub's client judges it: it takes HMAC-SHA256 alone, and compares in constant time, so that how long a refusal takes says nothing of the right signature.
///
/// # Errors
///
/// The first of these that holds: [`Unverified::NoSignature`], [`Unverified::Mismatched`], [`Unverified::NoId`], [`Unverified::NoEvent`].
pub fn verify(headers: &HeaderMap, body: &[u8], secret: &Secret) -> Result<Heading, Unverified> {
    let signature = headers.get(SIGNATURE).ok_or(Unverified::NoSignature)?;
    let signature = signature.to_str().map_err(|_| Unverified::Mismatched)?;
    verify_signature(signature, &secret.0, body).map_err(|_| Unverified::Mismatched)?;
    Ok(Heading {
        id: plain(headers, ID)
            .and_then(DeliveryId::read)
            .ok_or(Unverified::NoId)?,
        event: plain(headers, EVENT)
            .and_then(|name| name.parse().ok())
            .ok_or(Unverified::NoEvent)?,
    })
}

/// Returns the envelope of the delivery whose heading is `heading` and whose body is `body`: beside the heading, the installation (of the forge's app) and the repository that the body names, each none where the body leaves it out.
///
/// It reads what it is handed: [`verify`] says whether the delivery is the forge's.
///
/// # Errors
///
/// [`Unreadable`], where `body` is no JSON object, or where it names an installation with no `id` that is a whole number, or a repository with no `full_name` that is `owner/name`.
pub fn envelope(heading: Heading, body: &[u8]) -> Result<Envelope, Unreadable> {
    let fields = Fields::parse(body)?;
    Ok(Envelope {
        heading,
        installation: fields
            .hold("installation")
            .then(|| fields.value("installation.id"))
            .transpose()?
            .map(InstallationId::numbered),
        repository: fields
            .hold("repository")
            .then(|| fields.value("repository.full_name"))
            .transpose()?,
    })
}

/// Returns the value of the header `name`, or none where there is none, or where it is not plain text: a character outside ASCII, or one that prints nothing, but for a space and a tab.
fn plain(headers: &HeaderMap, name: HeaderName) -> Option<&str> {
    headers.get(name)?.to_str().ok()
}
