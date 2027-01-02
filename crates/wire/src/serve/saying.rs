// SPDX-License-Identifier: Apache-2.0
//! What a command that goes on, `serve`, `up`, `smoke` or `pool run`, says before its answer.

use std::fmt::{self, Debug, Formatter};

use schemars::JsonSchema;
use serde::Serialize;

use crate::access::OrganisationId;
use crate::flow::RunnerId;
use crate::object::Id;
use crate::policy::Email;
use crate::{Sample, Time, Walked};

/// Whom `up` serves: an organisation, and the admin of it who ran `up`. A line holds the two as fields of its own, present together or absent together.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Whom {
    /// The organisation that `up` made, or found there with this person as its admin. Absent from `serve`'s line, which names none.
    pub organisation: OrganisationId,
    /// That organisation's admin whom `up` serves: the user who ran it, by their address. Absent where the organisation is.
    pub person: Email,
}

/// Where the person who runs `up` signs in from a browser, once. Whoever reads the address can sign in as them until it ends, so no other line or answer holds it.
#[derive(Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct OpenAt {
    /// The address, for that person to open in a browser of this machine: the program's own page of signing in, with the code that signs them in after its `#`. It works once. No browser sends what follows a `#` to a server, so no server's log holds the code. The browser's own history may keep the address, which signs nobody in once it was used or its minute is over.
    pub address: String,
    /// When it works no more, by the database's clock: a minute after `up` made it.
    pub ends: Time,
}

impl Debug for OpenAt {
    /// Writes when the address ends, and never the address.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OpenAt")
            .field("ends", &self.ends)
            .finish_non_exhaustive()
    }
}

/// A line that a command that goes on, `serve`, `up`, `smoke` or `pool run`, says before its answer, one whole JSON object on a line of its own, sorted by what it says, which is written under the key `said`, from a set that may grow.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "said", rename_all = "snake_case")]
pub enum Saying {
    /// It listens at `address` and serves there, from this line until it answers.
    #[schemars(extend("dependentRequired" = {"organisation": ["person"], "person": ["organisation"]}))]
    Listening {
        /// The address that it listens on, as a host and a port, in the form that `--listen` takes: the one that it was given, or the port that the system chose where it was given `0`; and, of `up`, which is given none, the port that the credentials file holds for its database, or one that the system chose where the file holds none or that one cannot be had.
        address: String,
        /// Whom it serves, which `up` alone says.
        #[serde(flatten)]
        whom: Option<Whom>,
    },
    /// Its engine beats, from this line until it answers, whether or not it holds the lease: a program that runs the engine alone, and so listens nowhere, says it once, as its first line, in the place of `listening`.
    Beating,
    /// Another program's engine holds the lease, so this one's engine stands by, and takes up the work once that lease runs out. Said once each time the engine begins to stand by, and always after the program's first line, `listening` or `beating`. Taking the lease is not said: silence after this line does not mean that the engine still stands by.
    StandingBy,
    /// `smoke` saw a step of its card's walk. Said once of each step, as its line comes, but for `closed` where the walk failed, whose answer says whether the card was closed.
    Step(Walked),
    /// `up` says where the person who runs it signs in from a browser. Said once, right after `listening`, and only where a terminal reads what it says: a pipe or a file is told nothing in its place, and a program that gives `up` a terminal of its own making is taken for the person who runs it.
    Opens(OpenAt),
    /// `pool run` registered as its pool's active runner (of a pool), and the pool takes attempts by it from this line until it answers, or until another registers. Said once, as its one line. Another program that says it of the same pool took this one's place, and two that say it in turn are one pool that is installed twice.
    Registered {
        /// The organisation whose pool it is.
        organisation: OrganisationId,
        /// The pool, by its id.
        pool: Id,
        /// The namespace of its cluster in which each attempt is started.
        namespace: String,
        /// The id that it gave itself, drawn as it started, so that one that starts again is told from the one before.
        runner: RunnerId,
    },
}

impl Sample for Saying {
    /// Returns the line of each command that listens on a port of the loopback, `serve`'s and then `up`'s, which says whom it serves, the line that an engine which runs alone beats, the line that an engine stands by, the line of the first step of a walk, the line that says where the person who runs `up` signs in, and the line that a pool's runner registered.
    fn samples() -> Vec<Self> {
        vec![
            Self::Listening {
                address: "127.0.0.1:54321".to_owned(),
                whom: None,
            },
            Self::Listening {
                address: "127.0.0.1:54321".to_owned(),
                whom: Some(Whom {
                    organisation: OrganisationId::named("local"),
                    person: Email::named("ada@localhost"),
                }),
            },
            Self::Beating,
            Self::StandingBy,
            Self::Step(Walked::sample()),
            Self::Opens(OpenAt {
                address: "http://127.0.0.1:54321/sign-in?org=local#AbCdEfGhIjKlMnOpQrStUvWxYz0123456789-_AbCdE".to_owned(),
                ends: Time::sample(),
            }),
            Self::Registered {
                organisation: OrganisationId::named("acme"),
                pool: Id::named("default"),
                namespace: "acme-default-sessions".to_owned(),
                runner: RunnerId::named("7f9c2b1e-4a53-4d0e-9c1b-2f6a8d3e5b70"),
            },
        ]
    }
}
