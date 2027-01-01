// SPDX-License-Identifier: Apache-2.0
//! What a caller is told of themselves: their organisation, their sort, their actor, and when the credential that they showed ends.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::OrganisationId;
use crate::board::ActorId;
use crate::policy::Email;
use crate::{Grows, Open, Sample, Time};

/// What the program answers a caller who asks who they are, by the one credential that they showed. It says nothing of anybody else, and nothing of what the caller may do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CallerView {
    /// The organisation that the credential is of, the only one that it opens.
    pub organisation: CallersOrganisation,
    /// The caller's sort.
    pub sort: Open<CallerSort>,
    /// The caller's actor, by its id: the person's own, where their laptop calls for them.
    pub actor: ActorId,
    /// The person's name, as the policy in force gives it to their address. Absent for a person whom that policy does not list, and for an automation, whose actor's id is all that is told of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The person's own email address, as the program keeps it. Absent for an automation, which has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<Email>,
    /// When the credential ends, as it stands once this is answered: from this instant on it opens nothing. A browser's sign-in ends later where it is used again before, and never later than 30 days after it was made.
    pub ends: Time,
}

/// The organisation that a caller's credential is of, as a page names it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CallersOrganisation {
    /// Its id.
    pub id: OrganisationId,
    /// Its name, as its own settings write it. Absent where they write none, and it goes by its id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The time zone in which its working day begins and ends, by its name in the time zone database: the program's own, `UTC`, where its settings write none.
    pub zone: String,
}

/// Which sort of caller a credential makes, from a set that may grow. The words are those by which a line of the log says the door of such a caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum CallerSort {
    /// A person, signed in from a browser.
    Page,
    /// An agent on a person's own machine, which acts as that person, by their laptop's token.
    Laptop,
    /// An automation: a program of the organisation's own, such as its CI, by its own token.
    Automation,
}

impl Grows for CallerSort {}

impl Sample for CallerView {
    /// Returns a person at a page, of an organisation that has a name; a guest's laptop, whom the policy does not name, of one that has none; and an automation.
    fn samples() -> Vec<Self> {
        let organisation = |name: Option<&str>, zone: &str| CallersOrganisation {
            id: OrganisationId::named("acme"),
            name: name.map(str::to_owned),
            zone: zone.to_owned(),
        };
        vec![
            Self {
                organisation: organisation(Some("Acme"), "Europe/London"),
                sort: CallerSort::Page.into(),
                actor: ActorId::numbered(3),
                name: Some("Ada".to_owned()),
                address: Some(Email::named("ada@example.com")),
                ends: Time::sample(),
            },
            Self {
                organisation: organisation(None, "UTC"),
                sort: CallerSort::Laptop.into(),
                actor: ActorId::numbered(4),
                name: None,
                address: Some(Email::named("ada@localhost")),
                ends: Time::sample(),
            },
            Self {
                organisation: organisation(None, "UTC"),
                sort: CallerSort::Automation.into(),
                actor: ActorId::numbered(5),
                name: None,
                address: None,
                ends: Time::sample(),
            },
        ]
    }
}
