// SPDX-License-Identifier: Apache-2.0
//! The plan as a whole: a project's brief, which holds the project's intent alone.
//!
//! What has landed, what is proven and what was decided are read from the log beside it, and never written in it, so that no one marks work done by editing a plan.

use std::borrow::Cow;
use std::num::NonZeroU32;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use crate::board::plan::{
    Criterion, Dollars, Id, Learned, Milestone, OpenQuestion, Oracle, Piece, PieceHolder,
    PlanDecision, Signer, Size,
};
use crate::board::{ActorId, CardType, TagName};
use crate::landing::RepositoryName;
use crate::sample::Sample;

/// A plan: a project's brief, handed in and accepted revision by revision. Its pieces become cards one at a time, as what each needs lands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    /// The shape of a brief's body that it is written in.
    pub v: Second,
    /// The revision of the plan that it was written against. Absent from a project's first plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<NonZeroU32>,
    /// What will be true when the project is done, in a paragraph. A plan without one is refused.
    #[serde(default)]
    pub aim: String,
    /// What keeps unfinished work from users, in a sentence: a flag, a place that nobody is sent to, or that there are no users yet. A plan without one is refused.
    #[serde(default)]
    pub behind: String,
    /// What the project may spend, in whole US dollars; accepting the plan accepts it. Absent where only its cards' own limits and the organisation's bind it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget: Option<Dollars>,
    /// What a fresh session must know to work under the plan. Absent where the plan says nothing more.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    /// What is out of the project's scope. Absent where the plan names nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_doing: Vec<String>,
    /// When work under the project halts and a person is asked, beyond its budget and its milestones. Absent where the plan names nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stops_when: Vec<String>,
    /// What will be proven: one criterion at least, or the plan is refused.
    #[serde(default)]
    pub criterion: Vec<Criterion>,
    /// The decisions (of a plan) that it rests on. Absent where it rests on none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decision: Vec<PlanDecision>,
    /// Its pieces that have not landed, in order. Absent where it lists none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub piece: Vec<Piece>,
    /// Its milestones. Absent where it names none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub milestone: Vec<Milestone>,
    /// What is not yet known. Absent where the plan says nothing is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub open: Vec<OpenQuestion>,
    /// What the work taught that changed the plan. Absent where it taught nothing yet.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub learned: Vec<Learned>,
}

/// The second shape of a brief's body, which a plan is written in: the number 2, since a card's own brief is the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct Second;

impl TryFrom<u8> for Second {
    type Error = String;

    /// Reads 2, and refuses any other number.
    fn try_from(number: u8) -> Result<Self, String> {
        if number == 2 {
            Ok(Self)
        } else {
            Err(format!(
                "`v` is {number}, and a plan is the brief's second shape, `v = 2`"
            ))
        }
    }
}

impl From<Second> for u8 {
    fn from(_: Second) -> Self {
        2
    }
}

/// The shape's number is published as the one value that it reads.
impl JsonSchema for Second {
    fn schema_name() -> Cow<'static, str> {
        "Second".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": "The second shape of a brief's body, which a plan is written in: the number 2, since a card's own brief is the first.",
            "type": "integer",
            "minimum": 2,
            "maximum": 2,
            "const": 2,
        })
    }
}

impl Sample for Plan {
    /// Returns a plan that says every part, its pieces one ready and one coarse, and a first plan that says only what a plan must.
    fn samples() -> Vec<Self> {
        vec![full(), first()]
    }
}

/// Returns a whole number that is not 0, for the samples.
fn number(n: u32) -> NonZeroU32 {
    NonZeroU32::new(n).unwrap_or(NonZeroU32::MIN)
}

/// Returns a plan that says every part.
fn full() -> Plan {
    let id = |text: &str| Id::named(text);
    Plan {
        v: Second,
        on: Some(number(4)),
        aim: "The log can be exported to one file and read back whole.".to_owned(),
        behind: "the command `export`, which no guide names yet".to_owned(),
        budget: Dollars::new(400),
        context: Some(
            "The log is read through the board's port. Each line is one event.".to_owned(),
        ),
        not_doing: vec!["exporting to a database".to_owned()],
        stops_when: vec!["an export would need a line that the log does not keep".to_owned()],
        criterion: vec![
            Criterion {
                number: number(1),
                says: "An exported log reads back to the same cards.".to_owned(),
                oracle: Oracle::Trial,
                by: Some("an engineer, on three boards of a test cell".to_owned()),
            },
            Criterion {
                number: number(2),
                says: "A log of ten thousand lines exports inside a second.".to_owned(),
                oracle: Oracle::Cases,
                by: None,
            },
        ],
        decision: vec![
            PlanDecision {
                ask: number(3),
                reverses: Vec::new(),
            },
            PlanDecision {
                ask: number(7),
                reverses: vec![number(3)],
            },
        ],
        piece: pieces(),
        milestone: vec![Milestone {
            id: id("pilot"),
            title: "The export is right on real boards".to_owned(),
            after: vec![id("export-write")],
            criteria: vec![number(1)],
            evidence: Some("the trial's answers, linked".to_owned()),
            signs: Signer::Person(ActorId::numbered(4)),
            r#try: Some("export a board and open the file".to_owned()),
        }],
        open: vec![OpenQuestion {
            question: "Does an export keep a redacted line blank?".to_owned(),
            found_by: Some(id("export-write")),
        }],
        learned: vec![Learned {
            from: id("export-write"),
            says: "A line's body is written as the store keeps it, never as it is shown."
                .to_owned(),
        }],
    }
}

/// Returns the pieces of [`full`]: one with a brief, which proves a criterion, and one with none, which says when it is done.
fn pieces() -> Vec<Piece> {
    let id = |text: &str| Id::named(text);
    vec![
        Piece {
            id: id("export-write"),
            title: "Write the log to one file".to_owned(),
            needs: Vec::new(),
            r#type: CardType::named("change"),
            size: Some(Size::M),
            repositories: vec![RepositoryName::named("example/service")],
            tags: vec![TagName::named("area:log")],
            holder: PieceHolder::Program,
            proves: vec![number(2)],
            done_when: None,
            undo: Some("revert the change: nothing calls the export yet".to_owned()),
            brief: Some("Write each line of the log, in its order, to one file.".to_owned()),
        },
        Piece {
            id: id("export-read"),
            title: "Read an exported file back".to_owned(),
            needs: vec![id("export-write"), id("pilot")],
            r#type: CardType::named("change"),
            size: None,
            repositories: Vec::new(),
            tags: Vec::new(),
            holder: PieceHolder::Person,
            proves: Vec::new(),
            done_when: Some("a file that the export wrote reads back".to_owned()),
            undo: None,
            brief: None,
        },
    ]
}

/// Returns a project's first plan, which says only what a plan must, with one piece and one milestone.
fn first() -> Plan {
    let id = |text: &str| Id::named(text);
    Plan {
        v: Second,
        on: None,
        aim: "The log can be exported.".to_owned(),
        behind: "nothing: it has no users yet".to_owned(),
        budget: None,
        context: None,
        not_doing: Vec::new(),
        stops_when: Vec::new(),
        criterion: vec![Criterion {
            number: number(1),
            says: "An exported log reads back.".to_owned(),
            oracle: Oracle::Reference,
            by: None,
        }],
        decision: Vec::new(),
        piece: vec![Piece {
            id: id("export"),
            title: "Export the log".to_owned(),
            needs: Vec::new(),
            r#type: CardType::named("change"),
            size: None,
            repositories: Vec::new(),
            tags: Vec::new(),
            holder: PieceHolder::Program,
            proves: vec![number(1)],
            done_when: None,
            undo: None,
            brief: None,
        }],
        milestone: vec![Milestone {
            id: id("done"),
            title: "The export reads back".to_owned(),
            after: vec![id("export")],
            criteria: Vec::new(),
            evidence: None,
            signs: Signer::Owner,
            r#try: None,
        }],
        open: Vec::new(),
        learned: Vec::new(),
    }
}
