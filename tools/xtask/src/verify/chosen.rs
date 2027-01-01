// SPDX-License-Identifier: Apache-2.0
//! The crates that `--crates` gives a run: the words of a test check that runs their tests alone, and what is refused, so that a run which is asked for tests and would take none of them never passes.

use std::path::Path;

use super::filter;
use crate::checks::workspace;
use crate::finding::{Failure, Form};
use crate::members::{self, Check, Kind, Member};

/// The program of nextest's run, as `members.toml` names it.
const NEXTEST: &str = "cargo-nextest";

/// The crates whose tests a run is given, by their packages' names, read against the workspace.
pub(super) struct Chosen(Vec<String>);

impl Chosen {
    /// Returns the crates `names` for a run of `members`, or none where none is asked for or they are every crate of the workspace, which is what `*` names. Or it returns why they cannot be read: the workspace or its members cannot be listed, or it has no crate of a name, or they are none where a member runs nextest ([`Self::none_for`]), or the run leaves out the tests of one ([`Self::left_out`]).
    ///
    /// No run of CI meets that last refusal, though its job `tests` runs the member `crates` alone. A change that reaches the tool's crate owes everything, and is given `*`: the test `a_change_owes_the_crates_that_it_reaches` holds it. One to another crate's manifest owes every crate by its name, the tool's among them, and each member that runs the tool's tests: `the_tool_s_tests_owe_each_member_that_runs_a_part_of_them` holds that, and every name is taken as `*` here.
    pub(super) fn of(
        root: &Path,
        names: Option<&[String]>,
        members: &[(String, Member)],
    ) -> Result<Option<Self>, String> {
        let Some(names) = names else {
            return Ok(None);
        };
        let failed = |failure: Failure| failure.print(Form::Text);
        let crates = workspace::crates(root).map_err(failed)?;
        if let Some(stray) = names
            .iter()
            .find(|name| crates.iter().all(|one| one.name != **name))
        {
            return Err(format!(
                "`--crates` names `{stray}`, which is no crate of the workspace"
            ));
        }
        let chosen = Self(names.to_vec());
        if let Some(refused) = chosen.none_for(members) {
            return Err(refused);
        }
        if crates.iter().all(|one| names.contains(&one.name)) {
            return Ok(None);
        }
        let all = members::all(root).map_err(failed)?;
        chosen.left_out(members, &all).map_or(Ok(Some(chosen)), Err)
    }

    /// Returns why these crates are refused to `members`, where they are none and a member runs nextest's tests, which would then run none: a list of crates that was lost on its way must not pass as a run.
    fn none_for(&self, members: &[(String, Member)]) -> Option<String> {
        if !self.0.is_empty() {
            return None;
        }
        let nextest = |check: &Check| check.kind == Kind::Test && narrows(&check.run);
        let mut running = members
            .iter()
            .filter(|(_, of)| of.check.iter().any(|(_, check)| nextest(check)));
        let (name, _) = running.next()?;
        Some(format!(
            "`--crates` names no crate, so the tests of `{name}`, which nextest runs, would run none: name each crate whose tests are owed, as `ci plan` prints them, or `*` for every crate's"
        ))
    }

    /// Returns why one of these crates is refused to `members`: a check of theirs leaves its tests out by its filter, `!package(=<crate>)`, and the run lacks one of the members, of `all`, whose checks run them by a filter that opens with `package(=<crate>)`.
    fn left_out(&self, members: &[(String, Member)], all: &[(String, Member)]) -> Option<String> {
        self.0.iter().find_map(|name| {
            let its = format!("package(={name})");
            let out = format!("!{its}");
            let leaves = |own: &str| own.split('&').any(|part| part == out);
            let (by, _) = members.iter().find(|(_, of)| filters(of).any(leaves))?;
            let running = all
                .iter()
                .filter(|(_, of)| filters(of).any(|own| own.starts_with(&its)));
            let running: Vec<&str> = running.map(|(name, _)| name.as_str()).collect();
            let here = |one: &&str| members.iter().any(|(name, _)| name == one);
            if !running.is_empty() && running.iter().all(here) {
                return None;
            }
            let running = running.join(" ");
            Some(format!(
                "`--crates` names `{name}`, whose tests `{by}` leaves out, so they would not run: `cargo xtask verify --tests --member \"{running}\"` runs them"
            ))
        })
    }
}

/// Returns the filter of each check of `of` that gives nextest one.
fn filters(of: &Member) -> impl Iterator<Item = &str> {
    let checks = of.check.iter();
    checks.filter_map(|(_, check)| filter(&check.run))
}

/// Returns the words of the test check `run` for the crates `chosen` alone, which are never none where nextest runs ([`Chosen::none_for`]). Nextest's run takes a filter of each crate's tests, `-E package(=<crate>)`, joined to the filter of its own where it has one, since nextest runs a test that any one of its filters takes; and builds what it built; it passes where the crates hold no test, since each is a crate of the workspace, and a crate that holds none has none to fail. Another check runs as it is.
pub(super) fn narrowed(run: &str, chosen: &Chosen) -> String {
    if !narrows(run) {
        return run.to_owned();
    }
    let own = filter(run);
    let run = own.map_or_else(
        || run.to_owned(),
        |own| run.replace(&format!(" -E {own}"), ""),
    );
    let and = own.map_or_else(String::new, |own| format!("&{own}"));
    let filters = chosen
        .0
        .iter()
        .map(|name| format!("-E package(={name}){and}"));
    format!(
        "{run} --no-tests=pass {}",
        filters.collect::<Vec<_>>().join(" ")
    )
}

/// Returns whether a run given crates runs the test check `run` for them alone: it is nextest's, and its own filter names no package that its tests are of, as `package(=xtask)&…` does.
fn narrows(run: &str) -> bool {
    let of_a_package = filter(run).is_some_and(|own| own.starts_with("package("));
    run.split_whitespace().next() == Some(NEXTEST) && !of_a_package
}

#[cfg(test)]
mod tests;
