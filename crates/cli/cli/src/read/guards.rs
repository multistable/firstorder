// SPDX-License-Identifier: Apache-2.0
//! `dev guards`: what guards each repository named from an agent's change, a line for each thing, for whoever sets the program up.
//!
//! This crate reads the repositories that the command's words name, and knows no forge, as `dev read` does not: the [`DevGuards`] that it is handed asks it, and what is told of a repository that was read is landing's own, line by line. What is told of one of which nothing was read is said here, since its mend is a name that the caller typed, or the token that it set.

use wire::landing::{ForgeFailure, GuardLine, Guards, RepositoryGuards, RepositoryName};
use wire::{Code, Effect, Envelope, Level, LineLevel, NextAction, Refusal, Time};

use crate::answers::{Answer, misread};
use crate::commands::Command;
use crate::refused::Refused;
use crate::words::{Form, Given, Place, Places, Written};

use super::{FORGE_TOKEN_VARIABLE, written};

/// What guards each repository named.
pub(crate) const DEV_GUARDS: Command = Command {
    words: "dev guards",
    says: "Tell what guards each repository named after these words, as `owner/name`, from a change that none of its owners was asked about. It tells whether the default branch takes a change by a pull request alone, whose approval that needs, whether the approval still counts after a later push, and whether the account that asks may bypass the branch's rules. It tells what each workflow would hand to an agent's branch, or to people who may not write to the repository. It is a tool of whoever sets firstorder up: run it before agents work on a repository, and when its rules have changed. It asks the forge, writes nothing, and changes no rule. Each thing is a line, at one of three levels. `ok`: the forge showed that it is well. `warn`: the forge showed a risk, which is the team's own to act on or to leave, and refuses nothing. `not_known`: what decides it could not be read, or was not judged, which is no sign that all is well. A repository that the forge does not show hides no other's lines. Where none was read, the command refuses, and the refusal's details hold every line. The token in `FIRSTORDER_FORGE_TOKEN`, where it is set, says who asks.",
    effect: Effect::Reads,
    reversible: true,
    external: true,
    level: Level::Three,
    examples: &[
        "dev guards example/widgets",
        "dev guards example/widgets example/site",
    ],
    given: "and one or more repositories written `owner/name`",
    form: Form {
        places: Places::OneOrMore(Place::written("repository", REPOSITORY)),
        flags: &[],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program.dev_guards, (program.now)(), given)),
};

/// A repository, written as the published language reads one, so that what the form holds a word to and what the leaf reads cannot disagree.
const REPOSITORY: Written = Written {
    how: "owner/name",
    reads: |word| word.parse::<RepositoryName>().is_ok(),
    found: None,
};

/// What is told of each of several repositories, in their order: its lines, or the failure (of the forge) after which nothing is known of it.
type Told = Vec<Result<Vec<GuardLine>, ForgeFailure>>;

/// The part that the program hands `dev guards`, which the host fills: it asks the forge what guards each repository named, as the host reads it, and landing for what is told of that.
pub trait DevGuards {
    /// Returns what is told of what guards each of `repositories`, in the order asked: its lines, or the failure (of the forge) after which nothing is known of it. Each is asked once.
    ///
    /// # Errors
    ///
    /// Where the forge cannot be asked at all, with what to do about it.
    fn guards(&self, repositories: &[RepositoryName]) -> Result<Told, Box<Refused>>;
}

/// Answers `dev guards` at `at` with what its form read of the words after its own, each a repository written `owner/name`: what is told of each, in their order, with what to run again for those of which nothing was read; the same, refused, where that is every one; or the refusal that says why the forge was not asked.
fn answer(dev_guards: &dyn DevGuards, at: Time, given: &Given<'_>) -> Envelope<Guards> {
    let read: Option<Vec<RepositoryName>> =
        given.places.iter().map(|word| word.parse().ok()).collect();
    let Some(named) = read else {
        return misread(&DEV_GUARDS, &REPOSITORY.unread("repository"));
    };
    let args = DEV_GUARDS.args(given);
    let told = match dev_guards.guards(&named) {
        Ok(told) => told,
        Err(refused) => return refused.envelope(&DEV_GUARDS, args, None),
    };
    let refusal = unread(&told);
    let (mut again, mut mends) = (Vec::new(), Vec::new());
    let mut repositories = Vec::with_capacity(named.len());
    for (repository, told) in named.into_iter().zip(told) {
        let lines = told.unwrap_or_else(|failure| {
            let line = not_known(&repository, &failure);
            again.push(repository.to_string());
            mends.extend(line.mend.clone().filter(|mend| !mends.contains(mend)));
            vec![line]
        });
        repositories.push(RepositoryGuards { repository, lines });
    }
    let guards = Guards { at, repositories };
    let Some(refusal) = refusal else {
        let next = (!again.is_empty()).then(|| {
            NextAction::literal(
                &DEV_GUARDS.with(&again),
                "Ask again of the repositories of which nothing was read, once what their lines say is done.",
            )
        });
        let next = Vec::from_iter(next);
        return Envelope::answered(&DEV_GUARDS.line(), guards, next).with_args(args);
    };
    let again = refusal.retryable().then(|| DEV_GUARDS.again(given));
    Refused::of(refusal.with_shape(&guards), &mends.join(" ")).envelope(&DEV_GUARDS, args, again)
}

/// Returns the refusal that `told` is where nothing was read of any repository, without its details; none where one was read: `away`, with the reason `unread`, where the same line may read one later; else `usage`, where a name or the token is to be mended first; and else `bug`.
fn unread(told: &[Result<Vec<GuardLine>, ForgeFailure>]) -> Option<Refusal> {
    let failures: Option<Vec<&ForgeFailure>> =
        told.iter().map(|told| told.as_ref().err()).collect();
    let failures = failures.filter(|failures| !failures.is_empty())?;
    let codes = failures.iter().map(|failure| match failure {
        ForgeFailure::Limited { until: _ } | ForgeFailure::Unreachable => Code::Away,
        ForgeFailure::Missing | ForgeFailure::Refused => Code::Usage,
        ForgeFailure::Unreadable => Code::Bug,
    });
    let codes: Vec<Code> = codes.collect();
    let says = "Nothing was read of what guards any repository that was named.";
    if codes.contains(&Code::Away) {
        Some(Refusal::new(Code::Away, says).with_reason("unread"))
    } else if codes.contains(&Code::Usage) {
        Some(Refusal::new(Code::Usage, says))
    } else {
        Some(Refusal::new(Code::Bug, says))
    }
}

/// Returns the one line that is told of `repository`, of which nothing was read for `failure`.
fn not_known(repository: &RepositoryName, failure: &ForgeFailure) -> GuardLine {
    let (why, mend) = match failure {
        ForgeFailure::Missing => (
            "GitHub does not show it to this command, or it holds no commit yet".to_owned(),
            format!(
                "Name each repository as GitHub does, and set `{FORGE_TOKEN_VARIABLE}` to a token that may read its contents."
            ),
        ),
        ForgeFailure::Refused => (
            "GitHub refused the token".to_owned(),
            format!("Set `{FORGE_TOKEN_VARIABLE}` to a token that GitHub takes."),
        ),
        ForgeFailure::Limited { until } => {
            let until = written(until);
            (
                format!("GitHub takes no more questions from this command until {until}"),
                format!(
                    "Ask again after {until}. Where `{FORGE_TOKEN_VARIABLE}` is not set, set it: GitHub takes far fewer questions with no token."
                ),
            )
        }
        ForgeFailure::Unreachable => (
            "GitHub did not answer".to_owned(),
            "Ask again later.".to_owned(),
        ),
        ForgeFailure::Unreadable => (
            "GitHub answered in a form that this program does not read".to_owned(),
            "Look at the repository's rulesets and at its workflows by hand.".to_owned(),
        ),
    };
    GuardLine {
        level: LineLevel::NotKnown,
        says: format!(
            "What guards `{repository}` is not known: {why}. This is no sign that all is well."
        ),
        mend: Some(mend),
    }
}

#[cfg(test)]
mod tests;
