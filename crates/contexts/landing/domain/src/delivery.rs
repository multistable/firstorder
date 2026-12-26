// SPDX-License-Identifier: Apache-2.0
//! A delivery (of the forge), as values: its heading, which its headers give; its envelope, which is what every delivery says before what it tells is read; and what it says, [`Said`].
//!
//! No rule stands here, and no word of the forge's own but where a value keeps one as it came: landing's infrastructure proves a delivery and reads it into these, and whatever acts on a delivery names them from here.

mod said;

use wire::landing::RepositoryName;

pub use said::{InstallationAct, PullAct, PushAct, PushedTo, ReviewAct, Said, ThreadAct};

/// A delivery's id, which the forge gives it and gives again where it sends the same delivery again: any text but the empty one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeliveryId(String);

impl DeliveryId {
    /// Returns the id `text`, or none where it is empty.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        written(text).map(Self)
    }

    /// Returns the id as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The name of a delivery's event, as the forge writes it: any text but the empty one, since the forge may name an event that the program does not know.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventName(String);

impl EventName {
    /// Returns the name `text`, or none where it is empty.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        written(text).map(Self)
    }

    /// Returns the name as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// An environment, by the name that the forge's deployments give it: any text but the empty one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EnvironmentName(String);

impl EnvironmentName {
    /// Returns the name `text`, or none where it is empty.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        written(text).map(Self)
    }

    /// Returns the name as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// An installation (of the forge's app), by the number that the forge gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InstallationId(u64);

impl InstallationId {
    /// Returns the installation that the forge numbers `number`.
    #[must_use]
    pub const fn numbered(number: u64) -> Self {
        Self(number)
    }

    /// Returns the number.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// A delivery's heading: what its headers say of it, beside its signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    /// Its id.
    pub id: DeliveryId,
    /// The name of its event, which its body does not say.
    pub event: EventName,
}

/// A delivery's envelope: what it says whatever its event is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Envelope {
    /// Its heading.
    pub heading: Heading,
    /// The installation (of the forge's app) that it is for; none where its body names none.
    pub installation: Option<InstallationId>,
    /// The repository that it is of; none where its body names none.
    pub repository: Option<RepositoryName>,
}

/// Returns `text`, or none where it is empty.
fn written(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_owned())
}
