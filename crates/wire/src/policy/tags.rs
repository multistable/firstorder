// SPDX-License-Identifier: Apache-2.0
//! The file `tags.toml`: the declared tags, each with its meaning in words and its effects.
//!
//! An effect's meaning belongs to the context that judges it; this file only says how each is written. The board holds that two tags of one card do not disagree: `route`, `type`, `accept` and `runner` take one value, and `hold`, `scope` and `require` add up.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use serde::Deserialize;

use crate::access::Kind;
use crate::board::{CardType, CheckName, Stage, TagName, name};
use crate::landing::{RepositoryName, StatusName};
use crate::policy::{Email, PAUSED, QUARANTINED};
use crate::sample::Sample;
use crate::{Code, Refusal};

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

/// The file `tags.toml`: each declared tag, as `[tag."<name>"]` lists it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tags {
    /// The declared tags, by name.
    pub tag: BTreeMap<TagName, Tag>,
}

/// A declared tag: its meaning in words, and its effects.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tag {
    /// What the tag means, in words that an agent reads.
    pub means: String,
    /// The group of tags that it is one of. Absent from a tag of no group.
    pub group: Option<GroupName>,
    /// Who besides an engineer may add the tag or remove it. Absent, or empty, where only an engineer may.
    #[serde(default)]
    pub set_by: Vec<Setter>,
    /// Whom the cards that the tag brings go to, and how many it may bring a day. Absent from a tag that routes nothing.
    pub route: Option<Route>,
    /// The type of card that the tag gives. Absent from a tag that gives none.
    #[serde(rename = "type")]
    pub card_type: Option<TagType>,
    /// Who may accept a card that carries the tag. Absent from a tag that says nothing of it.
    pub accept: Option<Acceptance>,
    /// What the tag stops. Absent from a tag that stops nothing.
    pub hold: Option<Hold>,
    /// How the turns of a card that carries the tag run. Absent from a tag that says nothing of it.
    pub runner: Option<Runner>,
    /// What the work of a card that carries the tag may reach. Absent from a tag that says nothing of it.
    pub scope: Option<Scope>,
    /// The checks and statuses that must pass before a stage. Absent, or empty, where there are none.
    #[serde(default)]
    pub require: Vec<Requirement>,
}

/// Who besides an engineer may add a guarded tag or remove it, written `kind:<kind>` or `actor:<name>`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub enum Setter {
    /// The turns of one kind of session.
    Kind(Kind),
    /// One actor, by the name that the policy gives them.
    Actor(ActorName),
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
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Route {
    /// The lead: the person whom the cards go to, by their email address.
    pub lead: Email,
    /// How many cards the tag may bring to a board in a day. Absent where there is no limit.
    pub cap_per_day: Option<NonZeroU32>,
}

/// The type of card that a tag gives.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TagType {
    /// The type.
    pub is: CardType,
    /// Whether a card of it waits for a person's yes before its work begins. Absent where the board's word for the type holds.
    pub gated: Option<bool>,
}

/// Who may accept a card that carries a tag, written `{ by = "<who>" }`, with `actors` where `by` is `creator` and nowhere else.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "Accepting")]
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

/// Who may accept a card, as the file writes it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Accepting {
    /// Who.
    by: By,
    /// The actors, where `by` is `creator`.
    actors: Option<Vec<ActorName>>,
}

/// Who may accept a card, by the word that the file writes.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum By {
    /// The card's engineer.
    Engineer,
    /// The card's creator.
    Creator,
    /// No one.
    Nobody,
}

impl TryFrom<Accepting> for Acceptance {
    type Error = Refusal;

    /// Reads who may accept, and refuses actors where `by` is not `creator`, and their absence where it is.
    fn try_from(written: Accepting) -> Result<Self, Refusal> {
        match (written.by, written.actors) {
            (By::Engineer, None) => Ok(Self::Engineer),
            (By::Nobody, None) => Ok(Self::Nobody),
            (By::Creator, Some(actors)) => Ok(Self::Creator { actors }),
            (By::Engineer | By::Nobody, Some(_)) | (By::Creator, None) => Err(Refusal::new(
                Code::BadRef,
                "An acceptance names its `actors` where `by` is `creator`, and nowhere else.",
            )),
        }
    }
}

/// What a tag stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hold {
    /// What it stops.
    pub what: Stops,
}

/// What a hold stops, from the most to the least.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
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
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Runner {
    /// The model. Absent where the install's holds.
    pub model: Option<String>,
    /// The model to take when the first is overloaded. Absent where there is none.
    pub fallback: Option<String>,
    /// How hard the model works. Absent where the install's word holds.
    pub effort: Option<String>,
    /// How many steps a turn may take. Absent where the install's limit holds.
    pub steps: Option<NonZeroU32>,
    /// Whether the turns run on the fake model, which costs nothing. Absent where they do not.
    #[serde(default)]
    pub fake: bool,
    /// What the turns run as in the cloud, by the name that the policy gives it. Absent where they run as their kind of session does.
    pub runs_as: Option<String>,
}

/// What the work of a card that carries a tag may reach. Access judges it; until it does, each part is kept as written.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    /// The repositories to clone. Absent, or empty, where the tag adds none.
    #[serde(default)]
    pub repos: Vec<String>,
    /// The paths that the work may change, as path rules. Absent, or empty, where the tag limits none.
    #[serde(default)]
    pub paths: Vec<String>,
}

/// A condition that must hold before a stage: one of the card's checks, or a named status that the forge reports on the pull of one repository of the change. It is written with `before` and one of `check` or `status`, and a `status` with its `repository`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "Requiring")]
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

/// A requirement, as the file writes it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Requiring {
    /// The check, where the requirement is one.
    check: Option<CheckName>,
    /// The named status, where the requirement is one.
    status: Option<StatusName>,
    /// The repository whose pull owes the named status, where the requirement is one.
    repository: Option<RepositoryName>,
    /// The stage that it holds up.
    before: Stage,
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
            ("channel:night", night),
            ("channel:manual", manual),
            ("product", product),
            ("good-first", plain("A small change for a newcomer.")),
            (PAUSED, paused),
            (QUARANTINED, quarantined),
        ]
        .map(|(name, tag)| (TagName::named(name), tag));
        vec![Self { tag: tags.into() }]
    }
}
