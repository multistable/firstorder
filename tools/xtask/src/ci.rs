// SPDX-License-Identifier: Apache-2.0
//! `cargo xtask ci`: what `.github/workflows/ci.yml` asks of the tool, so that each of its decisions is code with tests, and none is written in the workflow.
//!
//! - `ci plan` says what a run owes: the jobs, and whether it owes every check, or the checks that run no test with the tests of some members and crates ([`plan`]). On a pull request the workflow asks the planner of the base too, from the base's own tree, and gives its answer here: the run owes what either owes. That bounds a change only where it touches none of the tool, the workflow, and what builds and runs the tool; such a change plans and judges itself, and review alone holds it.
//! - `ci image` prints the reference by which the pins name an image, read by the tool's own reader of them, so that the workflow reads that file in no other way.
//! - `ci owed` says what a change owes beside the checks that run no test, by the crates that it reaches and the members whose paths it changes ([`owed`]). A pull request's plan reads it, with what the base's planner says.
//! - `ci rules` holds the rules that GitHub applies to `main`, as its API gives them, to `.github/rules.toml` ([`rules`]).
//! - `ci verdict` reads the run's own list of jobs, as GitHub's API gives it, and answers for the job `ci-ok`, the one check that the repository requires ([`verdict`]).

pub(crate) mod land;
mod owed;
mod plan;
mod rules;
mod verdict;

use std::io::{self, Write};
use std::path::Path;

use crate::finding::{Failure, Finding, Form};
use crate::tool::unreadable;
use crate::{members, pins, registry};

/// The workflow whose jobs these commands serve, from the root.
pub(crate) const WORKFLOW: &str = ".github/workflows/ci.yml";

/// What `cargo xtask ci` is asked.
pub(crate) enum Ci {
    /// Say what the run owes.
    Plan {
        /// The event that started the run, as GitHub names it.
        event: String,
        /// The commits that a pull request's change runs between: its base, and its head.
        between: Option<(String, String)>,
        /// The file that holds what the base's planner answered, on a pull request.
        base: Option<String>,
    },
    /// Print the reference by which the pins name an image.
    Image {
        /// The image's name in the pins.
        name: String,
    },
    /// Say what a change owes beside the checks that run no test, by what it reaches.
    Owed {
        /// The commits that the change runs between: its base, and its head.
        between: (String, String),
    },
    /// Hold the rules of `main` to the file that names them.
    Rules {
        /// The file that holds the rules of `main`, as GitHub's API gives them.
        live: String,
    },
    /// Answer for the run.
    Verdict {
        /// The jobs that the run owes, as the plan printed them.
        due: String,
        /// The members whose tests the run owes, as the plan printed them.
        members: String,
        /// The file that holds the run's jobs, as GitHub's API lists them.
        jobs: String,
    },
}

/// Does what `ci` asks, and returns the exit: 0, 1 for a run that is not green, 2 where the tool cannot answer.
pub(crate) fn run(ci: &Ci, out: &mut impl Write, err: &mut impl Write) -> io::Result<u8> {
    let root = members::root()
        .map_err(|why| Failure::new("xtask", &why, "run it in a checkout of the repository"));
    let answered = root.and_then(|root| answer(ci, &root));
    match answered {
        Ok((text, exit)) => write!(out, "{text}").map(|()| exit),
        Err(failure) => writeln!(err, "{}", failure.print(Form::Text)).map(|()| 2),
    }
}

/// Returns what `ci` prints, and its exit.
fn answer(ci: &Ci, root: &Path) -> Result<(String, u8), Failure> {
    match ci {
        Ci::Plan {
            event,
            between,
            base,
        } => {
            let owed = plan::owed(root, event, between.as_ref())?;
            // It owes everything where it cannot read the base's plan.
            let owed = match base {
                Some(file) => owed.with(
                    plan::Plan::of(&std::fs::read_to_string(file).unwrap_or_default()),
                    root,
                )?,
                None => owed,
            };
            Ok((owed.print(), 0))
        }
        Ci::Image { name } => {
            let images = pins::images(root)?;
            let Some(image) = images.into_iter().find(|image| image.name == *name) else {
                let what = format!("`{}` pins no image `{name}`", pins::FILE);
                return Err(Failure::new("xtask", &what, "pin it there by its digest"));
            };
            Ok((format!("reference={}\n", image.reference), 0))
        }
        Ci::Owed {
            between: (base, head),
        } => Ok((owed::of(root, base, head)?.print(), 0)),
        Ci::Rules { live } => {
            let named = read(root, rules::FILE)?;
            let live = read(Path::new(""), live)?;
            printed(&rules::judge(&named, &live, &registry::fix(rules::RULE)?)?)
        }
        Ci::Verdict { due, members, jobs } => {
            let fails = |why: String| {
                Failure::new(
                    "xtask",
                    &why,
                    "see that the run's list of jobs was written whole",
                )
            };
            let listed = read(Path::new(""), jobs)?;
            // Without the workflow's text, a finding loses its line number alone.
            let workflow = std::fs::read_to_string(root.join(WORKFLOW)).unwrap_or_default();
            let found = verdict::judge((due, members), &listed, &workflow).map_err(fails)?;
            printed(&found)
        }
    }
}

/// Returns the text of the file `path`, from the folder `from`: from where the run stands, where `from` is empty.
fn read(from: &Path, path: &str) -> Result<String, Failure> {
    std::fs::read_to_string(from.join(path)).map_err(|error| unreadable(path, &error))
}

/// Whether `path` is `folder`, or stands within it: the one test of a path against a folder that a member, a crate or a held path names.
fn within(path: &str, folder: &str) -> bool {
    path.strip_prefix(folder)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Returns the findings as text, one a line, and the exit: 1 for any.
fn printed(found: &[Finding]) -> Result<(String, u8), Failure> {
    let mut text = String::new();
    for finding in found {
        let line = finding
            .print(Form::Text)
            .map_err(|error| Failure::new("xtask", &error.to_string(), "run it again"))?;
        text = format!("{text}{line}\n");
    }
    Ok((text, u8::from(!found.is_empty())))
}
