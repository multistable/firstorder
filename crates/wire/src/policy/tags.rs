// SPDX-License-Identifier: Apache-2.0
//! The file `tags.toml`: the declared tags, each with its meaning in words and its effects.
//!
//! An effect's meaning belongs to the context that judges it; this file only says how each is written. The board holds that two tags of one card do not disagree: `route`, `type`, `accept` and `runner` take one value, and `hold`, `scope` and `require` add up.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use schemars::{JsonSchema, Schema};
use serde::{Deserialize, Serialize};

use crate::access::Kind;
use crate::board::{CardType, CheckName, Stage, TagId, name};
use crate::landing::{RepositoryName, StatusName};
use crate::policy::{Email, PAUSED, QUARANTINED};
use crate::sample::Sample;
use crate::{Code, Open, Refusal};

name!(
    /// A group of tags, of which a card carries one at most.
    GroupName,
    "group of tags"
);
name!(
    /// An actor as the policy names them: an extension by its name, or a person by their email address.
    ActorName,
    "actor's name"
);

/// The file `tags.toml`: each declared tag, as `[tag.<id>]` lists it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tags {
    /// The declared tags, by id.
    pub tag: BTreeMap<TagId, Tag>,
}

/// A declared tag: its meaning in words, and its effects.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "TagSpec")]
pub struct Tag {
    /// What the tag means, in words that an agent reads.
    pub means: String,
    /// The group of tags that it is one of. Absent from a tag of no group.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub group: Option<GroupName>,
    /// Who besides an engineer may add the tag or remove it. Absent, or empty, where only an engineer may. Of the tag `paused` it gives nobody anything, since a pause and a resume alone move that one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub set_by: Vec<Setter>,
    /// Whom the cards that the tag brings go to, and how many it may bring a day. Absent from a tag that routes nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub route: Option<Route>,
    /// The type of card that the tag gives. Absent from a tag that gives none.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub card_type: Option<TagType>,
    /// Who may accept a card that carries the tag. Absent from a tag that says nothing of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub accept: Option<Acceptance>,
    /// What the tag stops. Absent from a tag that stops nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub hold: Option<Hold>,
    /// How the turns of a card that carries the tag run. Absent from a tag that says nothing of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub runner: Option<Runner>,
    /// What the work of a card that carries the tag may reach. Absent from a tag that says nothing of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub scope: Option<Scope>,
    /// The checks and statuses that must pass before a stage. Absent, or empty, where there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub require: Vec<Requirement>,
}

/// Who besides an engineer may add a guarded tag or remove it, written `kind:<kind>` or `actor:<name>`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String", into = "String")]
#[schemars(transform = Setter::two_parts)]
pub enum Setter {
    /// The turns of one kind of session.
    Kind(Kind),
    /// One actor, by the name that the policy gives them.
    Actor(ActorName),
}

impl Setter {
    /// Gives the setter's schema the form of its text, its sort and what it names, which the schema of a text lacks. The kinds are a set that may grow, so the schema names none.
    fn two_parts(schema: &mut Schema) {
        schema.insert("pattern".to_owned(), r"^(kind|actor):[\s\S]".into());
    }
}

impl From<Setter> for String {
    fn from(setter: Setter) -> Self {
        match setter {
            Setter::Kind(kind) => format!("kind:{}", Open::Known(kind)),
            Setter::Actor(name) => format!("actor:{name}"),
        }
    }
}

impl TryFrom<String> for Setter {
    type Error = Refusal;

    /// Reads `kind:build`, `kind:investigate` or `actor:` and a name, and refuses anything else.
    fn try_from(text: String) -> Result<Self, Refusal> {
        let refused = || {
            Refusal::new(
                Code::BadRef,
                "Who may set a tag is `kind:` and a kind of session, `build` or `investigate`, or `actor:` and an actor's name.",
            )
        };
        match text.split_once(':') {
            Some(("kind", "build")) => Ok(Self::Kind(Kind::Build)),
            Some(("kind", "investigate")) => Ok(Self::Kind(Kind::Investigate)),
            Some(("actor", name)) => ActorName::try_from(name.to_owned())
                .map(Self::Actor)
                .map_err(|_| refused()),
            _ => Err(refused()),
        }
    }
}

/// Whom the cards that a tag brings go to, its lead, and how many it may bring a day.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Route {
    /// The lead: the person whom the cards go to, by their email address.
    pub lead: Email,
    /// How many cards the tag may bring to a board in a day. Absent where there is no limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cap_per_day: Option<NonZeroU32>,
}

/// The type of card that a tag gives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TagType {
    /// The type.
    pub is: CardType,
    /// Whether a card of it waits for a person's yes before its work begins. Absent where the board's word for the type holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gated: Option<bool>,
}

/// Who may accept a card that carries a tag, written `{ by = "<who>" }`, with `actors` where `by` is `creator` and nowhere else.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "Accepting", into = "Accepting")]
pub enum Acceptance {
    /// The card's engineer answers an ask for it.
    Engineer,
    /// Creating the card accepts it, where its creator is one of `actors`; otherwise the card's engineer answers an ask for it.
    Creator {
        /// The actors whose creating a card accepts it.
        actors: Vec<ActorName>,
    },
    /// No one, until the card is handed over.
    Nobody,
}

/// Who may accept a card, as it is written.
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Accepting {
    /// Who.
    by: Accepter,
    /// The actors, by their names, where `by` is `creator`. Absent everywhere else.
    #[serde(skip_serializing_if = "Option::is_none")]
    actors: Option<Vec<ActorName>>,
}

/// Who may accept a card that carries a tag, from a set that may grow.
#[derive(Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
enum Accepter {
    /// The card's engineer.
    Engineer,
    /// The card's creator.
    Creator,
    /// No one.
    Nobody,
}

impl From<Acceptance> for Accepting {
    fn from(acceptance: Acceptance) -> Self {
        let (by, actors) = match acceptance {
            Acceptance::Engineer => (Accepter::Engineer, None),
            Acceptance::Creator { actors } => (Accepter::Creator, Some(actors)),
            Acceptance::Nobody => (Accepter::Nobody, None),
        };
        Self { by, actors }
    }
}

impl TryFrom<Accepting> for Acceptance {
    type Error = Refusal;

    /// Reads who may accept, and refuses actors where `by` is not `creator`, and their absence where it is.
    fn try_from(written: Accepting) -> Result<Self, Refusal> {
        match (written.by, written.actors) {
            (Accepter::Engineer, None) => Ok(Self::Engineer),
            (Accepter::Nobody, None) => Ok(Self::Nobody),
            (Accepter::Creator, Some(actors)) => Ok(Self::Creator { actors }),
            (Accepter::Engineer | Accepter::Nobody, Some(_)) | (Accepter::Creator, None) => {
                Err(Refusal::new(
                    Code::BadRef,
                    "An acceptance names its `actors` where `by` is `creator`, and nowhere else.",
                ))
            }
        }
    }
}

/// What a tag stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hold {
    /// What it stops.
    pub what: Stops,
}

/// What a hold stops, from the most to the least, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Stops {
    /// Every turn: a running turn is stopped and none begins.
    Turns,
    /// Every write: turns go on with a token that only reads, and nothing lands.
    Writes,
    /// Landing: turns go on, nothing lands, and a queued pull request is taken out.
    Landing,
}

/// How the turns of a card that carries a tag run. Flow judges each part; until it does, each is kept as written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Runner {
    /// The model. Absent where the tag names none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The model to take when the first is overloaded. Absent where there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<String>,
    /// How hard the model works. Absent where the tag says nothing of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
    /// How many steps a turn may take. Absent where the tag sets no limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<NonZeroU32>,
    /// Whether the turns run on the fake model, which costs nothing. Absent where they do not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fake: bool,
    /// What the turns run as in the cloud, by the name that the policy gives it. Absent where they run as their kind of session does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runs_as: Option<String>,
}

/// What the work of a card that carries a tag may reach. Access judges it; until it does, each part is kept as written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    /// The repositories to clone. Absent, or empty, where the tag adds none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repos: Vec<String>,
    /// The paths that the work may change, as path rules. Absent, or empty, where the tag limits none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<String>,
}

/// A condition that must hold before a stage: one of the card's checks, or a named status that the forge reports on the pull of one repository of the change. It is written with `before` and one of `check` or `status`, and a `status` with its `repository`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "Requiring", into = "Requiring")]
pub enum Requirement {
    /// A check of the card, which must pass.
    Check {
        /// The check, by its name.
        check: CheckName,
        /// The stage that it holds up.
        before: Stage,
    },
    /// A named status, which the change's pull in the repository that it names owes; landing judges it, as its page states.
    Status {
        /// The named status, by its name.
        status: StatusName,
        /// The repository whose pull owes it. Absent only from a policy written before a requirement named one, which landing refuses.
        repository: Option<RepositoryName>,
        /// The stage that it holds up.
        before: Stage,
    },
}

/// A requirement, as it is written.
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Requiring {
    /// The check, by its name. Absent where the requirement is a named status.
    #[serde(skip_serializing_if = "Option::is_none")]
    check: Option<CheckName>,
    /// The named status, by its name. Absent where the requirement is a check.
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<StatusName>,
    /// The repository whose pull owes the named status. Absent where the requirement is a check.
    #[serde(skip_serializing_if = "Option::is_none")]
    repository: Option<RepositoryName>,
    /// The stage that it holds up.
    before: Stage,
}

impl From<Requirement> for Requiring {
    fn from(requirement: Requirement) -> Self {
        let (check, status, repository, before) = match requirement {
            Requirement::Check { check, before } => (Some(check), None, None, before),
            Requirement::Status {
                status,
                repository,
                before,
            } => (None, Some(status), repository, before),
        };
        Self {
            check,
            status,
            repository,
            before,
        }
    }
}

impl TryFrom<Requiring> for Requirement {
    type Error = Refusal;

    /// Reads a requirement, and refuses one that names both a check and a status, or neither, and a check with a repository.
    fn try_from(written: Requiring) -> Result<Self, Refusal> {
        let before = written.before;
        match (written.check, written.status, written.repository) {
            (Some(check), None, None) => Ok(Self::Check { check, before }),
            (None, Some(status), repository) => Ok(Self::Status {
                status,
                repository,
                before,
            }),
            (Some(_), Some(_) | None, _) | (None, None, _) => Err(Refusal::new(
                Code::BadRef,
                "A requirement names one `check` or one `status`, and not both; and a `repository` only with a `status`, since a check is the card's.",
            )),
        }
    }
}

impl Sample for Tags {
    /// Returns a tag with each effect, two tags of one group, a plainer one with a meaning alone, and `paused` and `quarantined`, each with a hold of turns.
    fn samples() -> Vec<Self> {
        let plain = |means: &str| Tag {
            means: means.to_owned(),
            group: None,
            set_by: Vec::new(),
            route: None,
            card_type: None,
            accept: None,
            hold: None,
            runner: None,
            scope: None,
            require: Vec::new(),
        };
        let night = Tag {
            group: Some(GroupName::named("channel")),
            set_by: vec![
                Setter::Kind(Kind::Investigate),
                Setter::Actor(ActorName::named("night")),
            ],
            route: Some(Route {
                lead: Email::named("ada@example.com"),
                cap_per_day: NonZeroU32::new(5),
            }),
            card_type: Some(TagType {
                is: CardType::named("bug"),
                gated: Some(false),
            }),
            accept: Some(Acceptance::Creator {
                actors: vec![ActorName::named("night")],
            }),
            hold: Some(Hold {
                what: Stops::Writes,
            }),
            runner: Some(Runner {
                model: Some("a-model".to_owned()),
                fallback: Some("another-model".to_owned()),
                effort: Some("high".to_owned()),
                steps: NonZeroU32::new(200),
                fake: true,
                runs_as: Some("tracker-writer".to_owned()),
            }),
            scope: Some(Scope {
                repos: vec!["website".to_owned()],
                paths: vec!["docs/**".to_owned()],
            }),
            require: vec![
                Requirement::Check {
                    check: CheckName::named("mockups"),
                    before: Stage::Brief,
                },
                Requirement::Status {
                    status: StatusName::named("design-review"),
                    repository: Some(RepositoryName::named("multistable/site")),
                    before: Stage::Merge,
                },
            ],
            ..plain("Created by last night's run, which went red.")
        };
        let manual = Tag {
            group: Some(GroupName::named("channel")),
            accept: Some(Acceptance::Engineer),
            ..plain("Created by a person by hand.")
        };
        let product = Tag {
            accept: Some(Acceptance::Nobody),
            ..plain("Created for the product, and accepted once it is handed over.")
        };
        let paused = Tag {
            hold: Some(Hold { what: Stops::Turns }),
            ..plain("Paused by a person.")
        };
        let quarantined = Tag {
            hold: Some(Hold { what: Stops::Turns }),
            ..plain("Put aside until an engineer has looked.")
        };
        let tags = [
            ("channel-night", night),
            ("channel-manual", manual),
            ("product", product),
            ("good-first", plain("A small change for a newcomer.")),
            (PAUSED, paused),
            (QUARANTINED, quarantined),
        ]
        .map(|(id, tag)| (TagId::named(id), tag));
        vec![Self { tag: tags.into() }]
    }
}
