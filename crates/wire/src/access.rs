// SPDX-License-Identifier: Apache-2.0
//! Who sends a command, as access knows them: the caller, of which the door that an act came through follows; the id of an organisation, by which every token names its own, and every address of an endpoint but the caller's own and the forge's; the permissions, each one thing that may be done, and one as the published list gives it; a grant of a role, with its two lines; the two lines of a member's binding to an identity; an organisation's making, with its line, and the list of those kept; a member invited, and an automation made, by whoever runs the program; the id of a consent, given at an outside service; what a caller is told of themselves; the kinds of session, and the classifications of the data that one may read; and the port by which the program signs what it says of a caller, and knows it again.
//!
//! No caller is written as such: an entry writes the caller's actor and the door, its `via`, which [`Caller::via`] gives, so that the two never disagree.

use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::{ActorId, CardId, Via};
use crate::flow::TurnNumber;
use crate::object::{Ending, slug};
use crate::{Code, Grows, Refusal};

mod automation;
mod consent;
mod grant;
mod identity;
mod invited;
mod organisation;
mod permission;
mod published;
mod signatures;
mod view;

pub use automation::AutomationMade;
pub use consent::ConsentId;
pub use grant::{At, GrantGiven, GrantId, GrantRevoked, RoleId, To};
pub use identity::{IdentityBound, IdentityUnbound};
pub use invited::OrgInvited;
pub use organisation::{KeptOrganisation, Migrated, OrgCreated, Organisations};
pub use permission::Permission;
pub use published::PublishedPermission;
pub use signatures::{KeyId, KnownKeys, Signature, Signatures, Unsigned};
pub use view::{CallerSort, CallerView, CallersOrganisation};

/// An organisation, by its id: a lower-case letter, then 1 to 38 lower-case letters, digits or hyphens. It holds no underscore, so that a text whose parts an underscore sets off can hold it.
#[derive(
    Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(try_from = "String")]
pub struct OrganisationId(#[schemars(pattern(r"^[a-z][a-z0-9-]{1,38}$"))] String);

impl OrganisationId {
    /// Returns the id `text`, for the samples.
    pub(crate) fn named(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// Returns the id as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for OrganisationId {
    type Error = Refusal;

    /// Reads an organisation's id, and refuses any text but a lower-case letter followed by 1 to 38 lower-case letters, digits or hyphens: a slug of 2 to 39 characters that may end with a hyphen, as its published pattern has it.
    fn try_from(text: String) -> Result<Self, Refusal> {
        if !slug(&text, 2..=39, Ending::OrHyphen) {
            return Err(Refusal::new(
                Code::BadRef,
                &format!(
                    "`{text}` is no organisation's id: an id is a lower-case letter, then 1 to 38 lower-case letters, digits or hyphens."
                ),
            ));
        }
        Ok(Self(text))
    }
}

impl FromStr for OrganisationId {
    type Err = Refusal;

    fn from_str(text: &str) -> Result<Self, Refusal> {
        Self::try_from(text.to_owned())
    }
}

impl Display for OrganisationId {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Who sends a command, as access knows them, one sort to a case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Caller {
    /// A person, on the page or at the command line.
    Person {
        /// The person.
        actor: ActorId,
        /// What the person may do.
        role: Role,
        /// Where the person sends the command from.
        surface: Surface,
    },
    /// An agent on a person's own machine, which acts as that person.
    Laptop {
        /// The person whose machine it is.
        actor: ActorId,
        /// What the person may do.
        role: Role,
    },
    /// A turn that the program started for one card.
    Turn(Turn),
    /// An extension, acting on its own account.
    Extension {
        /// The extension.
        actor: ActorId,
    },
    /// An automation, a program of the organisation's own, such as its CI, acting on its own account.
    Automation {
        /// The automation.
        actor: ActorId,
    },
    /// A connector, acting for a person whom it identified in its outside place.
    Connector {
        /// Which connector.
        connector: Connector,
        /// The person it acts for.
        actor: ActorId,
        /// What the person may do.
        role: Role,
    },
    /// The program itself, on its own account.
    Platform {
        /// The platform's own actor.
        actor: ActorId,
    },
}

impl Caller {
    /// Returns the actor that an entry names for what the caller did: the person for whom a laptop or a connector acts, never the laptop or the connector.
    #[must_use]
    pub fn actor(&self) -> &ActorId {
        match self {
            Self::Person {
                actor,
                role: _,
                surface: _,
            }
            | Self::Laptop { actor, role: _ }
            | Self::Extension { actor }
            | Self::Automation { actor }
            | Self::Connector {
                connector: _,
                actor,
                role: _,
            }
            | Self::Platform { actor }
            | Self::Turn(Turn {
                actor,
                kind: _,
                card: _,
                number: _,
                live: _,
            }) => actor,
        }
    }

    /// Returns the door that what the caller did came through, which an entry writes as its `via`.
    #[must_use]
    pub const fn via(&self) -> Via {
        match self {
            Self::Person {
                actor: _,
                role: _,
                surface: Surface::Page,
            } => Via::Page,
            Self::Person {
                actor: _,
                role: _,
                surface: Surface::CommandLine,
            } => Via::Cli,
            Self::Laptop { actor: _, role: _ } => Via::Laptop,
            Self::Turn(_) => Via::Turn,
            Self::Extension { actor: _ } => Via::Extension,
            Self::Automation { actor: _ } => Via::Automation,
            Self::Connector {
                connector: Connector::Linear,
                actor: _,
                role: _,
            } => Via::Linear,
            Self::Connector {
                connector: Connector::Slack,
                actor: _,
                role: _,
            } => Via::Slack,
            Self::Platform { actor: _ } => Via::Engine,
        }
    }
}

/// A turn that the program started: one attempt of a session of one kind, for one card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    /// The agent whose turn it is.
    pub actor: ActorId,
    /// The kind of its session.
    pub kind: Kind,
    /// The card that the turn is for, and the only one that it acts on.
    pub card: CardId,
    /// Which of the card's turns it is, as its `turn.started` says it.
    pub number: TurnNumber,
    /// Whether this attempt of the turn still runs: an attempt that has ended, or that a later one replaced, is no longer live.
    pub live: bool,
}

/// What a person may do, which the policy gives each person.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Runs the install: an engineer's part, and the install's own acts.
    Owner,
    /// Answers for cards' work: accepts, declines and moves cards, anywhere but past a yes that they lack, and may be a card's engineer, the addressee of its sign-off.
    Engineer,
    /// Creates cards, comments, and answers what is asked of them.
    Reporter,
    /// Creates a few cards a day, and follows their own.
    Guest,
}

/// A kind of session: what a session may read and do, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A session that changes code, and reads no confidential data.
    Build,
    /// A session that may read production, and changes nothing.
    Investigate,
}

impl Grows for Kind {}

/// A classification of data: how restricted it is, from the least to the most, from a set that may grow.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Classification {
    /// What anyone may read, as a public repository's code.
    Public,
    /// What the organisation's own people may read, as a private repository's code.
    Internal,
    /// Private data, which some of the organisation's people may read.
    Confidential,
    /// Private data of the most restricted sort, which the fewest may read.
    Restricted,
}

impl Grows for Classification {}

/// Where a person sends a command from, of the program's own two. Each gives its via.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    /// The program's page.
    Page,
    /// The program's command line.
    CommandLine,
}

/// An outside place whose connector acts for the people it identifies there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Connector {
    /// Linear.
    Linear,
    /// Slack.
    Slack,
}
