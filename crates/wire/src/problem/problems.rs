// SPDX-License-Identifier: Apache-2.0
//! A problem, one thing wrong with what a judge refused, and the one refusal that says every problem at once.
//!
//! A judge that finds every problem before it answers refuses once: its message says how many there are and the first, for a person, and its `details` are [`Problems`], for a program. A refusal's `details` are any object to every other code, so a contract that holds such a refusal states its `details` as [`Problems`], and ties them to its code.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::Serialize;

use crate::problem::sentence::sentence;
use crate::sample::Sample;
use crate::{Code, Location, Refusal};

/// One thing wrong with what a judge refused: the file that it is in, where there is one, where in it it is, what is wrong, and the code of the refusal that it is, where its judge has a code for each problem.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Problem {
    /// The file that the problem is in, by its name: a policy file, or a name beside them that is none. Absent where what was judged is no file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Where it is, as `location` says.
    #[serde(flatten)]
    pub location: Location,
    /// What is wrong, in a sentence.
    pub message: String,
    /// The code of the refusal that the problem is, where its judge has a code for each problem, as a plan's has: the refusal that says them all takes the code of its first. Absent where its judge has one code for every problem, as a policy's and a write's have.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<Code>,
}

/// The `details` of a refusal that says every problem at once, as `bad_policy`, `invalid` and a plan's refusals do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Problems {
    /// The problems, at least one, in the order that the refusal's judge gives them.
    #[schemars(length(min = 1))]
    pub problems: Vec<Problem>,
}

impl Problem {
    /// Returns the problem that `message` says, in `file`, at `location`.
    #[must_use]
    pub fn new(file: &str, location: Location, message: &str) -> Self {
        Self {
            file: Some(file.to_owned()),
            location,
            message: message.to_owned(),
            code: None,
        }
    }

    /// Returns the problem that `message` says at `location`, in what is no file.
    ///
    /// # Examples
    ///
    /// ```
    /// use firstorder_wire::{Location, Problem};
    ///
    /// let prefix = Problem::at(Location::value(&["spec", "prefix"]), "A board's prefix is one or more capitals from A to Z.");
    ///
    /// assert_eq!(prefix.file, None);
    /// assert_eq!(prefix.location, Location::Value { pointer: "/spec/prefix".to_owned() });
    /// ```
    #[must_use]
    pub fn at(location: Location, message: &str) -> Self {
        Self {
            file: None,
            location,
            message: message.to_owned(),
            code: None,
        }
    }

    /// Returns the problem as the refusal of `code`, which its judge has for it.
    ///
    /// # Examples
    ///
    /// ```
    /// use firstorder_wire::{Code, Location, Problem};
    ///
    /// let aim = Problem::at(Location::value(&["aim"]), "The plan says no aim.").coded(Code::PlanWithoutAim);
    ///
    /// assert_eq!(aim.code, Some(Code::PlanWithoutAim));
    /// ```
    #[must_use]
    pub fn coded(self, code: Code) -> Self {
        Self {
            code: Some(code),
            ..self
        }
    }

    /// Returns the problem of `text`, whose reading as TOML stopped as `error` says, in no file: at the line and the column where it stopped, where the reading says one, else the text as a whole; and what the reading said, as a sentence.
    pub(crate) fn of_toml(text: &str, error: &toml::de::Error) -> Self {
        let location = error
            .span()
            .and_then(|span| Location::in_text(text, span.start))
            .unwrap_or(Location::Whole);
        Self::at(location, &sentence(error.message()))
    }

    /// Returns the problem of a text whose reading as JSON stopped as `error` says, in no file: at the line and the column where it stopped, where the reading says both, else the text as a whole; and what the reading said, as a sentence, without where it stopped, which the location says.
    pub(crate) fn of_json(error: &serde_json::Error) -> Self {
        let at = |n: usize| u32::try_from(n).ok().and_then(NonZeroU32::new);
        let location = match (at(error.line()), at(error.column())) {
            (Some(line), Some(column)) => Location::Text { line, column },
            (None, _) | (_, None) => Location::Whole,
        };
        let said = error.to_string();
        let said = said
            .rsplit_once(" at line ")
            .map_or(said.as_str(), |(said, _)| said);
        Self::at(location, &sentence(said))
    }

    /// Returns the problem for a person, as the rest of a sentence: ` at `, where it is, its file in backquotes first and then its line and its column or its pointer in backquotes, with a comma between them, which is nothing for the whole of what is in no file, nor for the value at its top; then a colon and what is wrong.
    fn said(&self) -> String {
        let file = self.file.as_ref().map(|file| format!("`{file}`"));
        let place: Vec<String> = file.into_iter().chain(self.location.said()).collect();
        if place.is_empty() {
            format!(": {}", self.message)
        } else {
            format!(" at {}: {}", place.join(", "), self.message)
        }
    }
}

impl Problems {
    /// Returns the refusal of `code` that says `first` and then each of `rest`, problems of `what`, which its judge refused: its message the first, where it is and what is wrong, and how many there are, for a person, as "The policy has a problem at …" or "The policy has 3 problems, each in `details`; the first is at …"; and its `details` all of them, in their order, for a program.
    ///
    /// # Examples
    ///
    /// ```
    /// use firstorder_wire::{Code, Location, Problem, Problems};
    ///
    /// let lead = Problem::new("tags.toml", Location::value(&["tag", "night", "route", "lead"]), "No person has this email address.");
    /// let missing = Problem::new("people.toml", Location::Whole, "The file is missing, and the policy needs it.");
    ///
    /// assert_eq!(
    ///     Problems::refusal(Code::BadPolicy, "policy", &lead, &[]).to_string(),
    ///     "The policy has a problem at `tags.toml`, `/tag/night/route/lead`: No person has this email address.",
    /// );
    /// assert_eq!(
    ///     Problems::refusal(Code::BadPolicy, "policy", &missing, &[lead]).to_string(),
    ///     "The policy has 2 problems, each in `details`; the first is at `people.toml`: The file is missing, and the policy needs it.",
    /// );
    /// ```
    #[must_use]
    pub fn refusal(code: Code, what: &str, first: &Problem, rest: &[Problem]) -> Refusal {
        let message = match rest.len() {
            0 => format!("The {what} has a problem{}", first.said()),
            more => format!(
                "The {what} has {} problems, each in `details`; the first is{}",
                more.saturating_add(1),
                first.said()
            ),
        };
        let problems = Self {
            problems: std::iter::once(first).chain(rest).cloned().collect(),
        };
        Refusal::new(code, &message).with_shape(&problems)
    }

    /// Returns the refusal that says `first` and then each of `rest`, problems of `what`, each beside the code of the refusal that it is, as a judge that has a code for each problem gives them: each problem coded with its own, and the refusal of the code of `first`, so that the refusal's code and its first problem's are one value; its message and its `details` as [`Problems::refusal`] says them.
    ///
    /// # Examples
    ///
    /// ```
    /// use firstorder_wire::{Code, Location, Open, Problem, Problems};
    ///
    /// let aim = (Code::PlanWithoutAim, Problem::at(Location::value(&["aim"]), "The plan says no aim."));
    /// let budget = (Code::BudgetOverCeiling, Problem::at(Location::value(&["budget"]), "The budget is above the ceiling."));
    ///
    /// let refusal = Problems::coded("plan", aim, [budget]);
    ///
    /// assert_eq!(refusal.code(), Open::Known(Code::PlanWithoutAim));
    /// assert_eq!(refusal.to_string(), "The plan has 2 problems, each in `details`; the first is at `/aim`: The plan says no aim.");
    /// ```
    #[must_use]
    pub fn coded(
        what: &str,
        first: (Code, Problem),
        rest: impl IntoIterator<Item = (Code, Problem)>,
    ) -> Refusal {
        let code = first.0;
        let coded = |(code, problem): (Code, Problem)| problem.coded(code);
        let rest: Vec<Problem> = rest.into_iter().map(coded).collect();
        Self::refusal(code, what, &coded(first), &rest)
    }
}

impl Sample for Problems {
    /// Returns problems in each case of location: three of a policy, each in its file; one of a write, in no file; and one of a plan, in no file, with its code.
    fn samples() -> Vec<Self> {
        let problem = |file: &str, location, message: &str| Problem::new(file, location, message);
        vec![Self {
            problems: vec![
                problem(
                    "notes.toml",
                    Location::Whole,
                    "No file of the policy has this name: its files are `board.toml`, `people.toml`, `tags.toml`, `repositories.toml`, `limits.toml`, `settings.toml` and `kinds.toml`.",
                ),
                problem(
                    "board.toml",
                    Location::Text {
                        line: NonZeroU32::MIN.saturating_add(3),
                        column: NonZeroU32::MIN.saturating_add(9),
                    },
                    "A board's prefix is one or more capitals from A to Z.",
                ),
                problem(
                    "tags.toml",
                    Location::value(&["tag", "channel-night", "route", "lead"]),
                    "No person has this email address.",
                ),
                Problem::at(
                    Location::value(&["spec", "prefix"]),
                    "A board's prefix is one or more capitals from A to Z.",
                ),
                Problem::at(
                    Location::value(&["piece", "0", "needs", "0"]),
                    "The piece `read` needs `ghost`, which is no piece and no milestone of the plan, nor a piece already cut or a milestone already passed: name one of those.",
                )
                .coded(Code::PieceNeedsUnknown),
            ],
        }]
    }
}
