// SPDX-License-Identifier: Apache-2.0
//! `dev read`: each pull named, as the forge holds it now, or why the forge did not find it.
//!
//! This crate reads the pulls that the command's words name, and refuses a word that names none before the forge is asked. It knows no forge: the [`DevRead`] that it is handed asks it, once for each pull.

use std::ffi::OsString;

use serde_json::{Map, Value};
use wire::landing::{ForgeAnswer, ForgeAnswers, ForgeFailure, PullFound, PullRef};
use wire::{Code, Envelope, NextAction, Refusal};

use crate::commands::{DESCRIBE, DEV_READ};
use crate::shell::quoted;

/// The variable of the program's environment that holds the token that says who asks the forge; with none, the forge is asked by no account.
pub const FORGE_TOKEN_VARIABLE: &str = "FIRSTORDER_FORGE_TOKEN";

/// Why `dev read` could not ask the forge at all: its refusal, and what to do about it.
#[derive(Debug)]
pub struct Unasked {
    /// The refusal.
    pub refusal: Refusal,
    /// What to do about it, as instructions.
    pub fix: String,
}

/// The part that the program hands `dev read`, which the host fills: it asks the forge for the pulls named, as the host reads them. The host hands it to [`run`](crate::run), as it hands its server.
pub trait DevRead {
    /// Returns what the forge holds now of each of `pulls`, in the order asked: the pull as found, or the failure (of the forge) that says why it was not found. Each is asked once.
    ///
    /// # Errors
    ///
    /// Where the forge cannot be asked at all, with what to do about it.
    fn read(&self, pulls: &[PullRef])
    -> Result<Vec<Result<PullFound, ForgeFailure>>, Box<Unasked>>;
}

/// Returns the pulls that `words`, those after `dev read`'s own, name, each as `owner/name#number`; none where they name none, or where a word names no pull.
pub(crate) fn pulls(words: &[OsString]) -> Option<Vec<PullRef>> {
    let given = crate::words::read(&DEV_READ.form, words)?;
    given.places.iter().map(|word| word.parse().ok()).collect()
}

/// Answers `dev read` with `words` after its own: each pull that they name, as found or not found, in their order, with what to run again for each failure (of the forge) that asking again may mend; or the refusal that says why the forge was not asked.
pub(crate) fn answer(dev_read: &dyn DevRead, words: &[OsString]) -> Envelope<ForgeAnswers> {
    let command = format!("firstorder {}", DEV_READ.words);
    let describe = vec![NextAction::literal(
        &format!("firstorder {}", DESCRIBE.words),
        DESCRIBE.says,
    )];
    let Some(pulls) = pulls(words) else {
        return Envelope::refused(
            &command,
            Refusal::new(
                Code::Usage,
                "`dev read` takes one or more pulls, each as `owner/name#number`, and this line gives it none, or a word that names no pull.",
            ),
            "Give `dev read` each pull to read as `owner/name#number`, as `multistable/firstorder#12`.",
            describe,
        );
    };
    let args = Map::from_iter([(
        "pulls".to_owned(),
        Value::from(pulls.iter().map(ToString::to_string).collect::<Vec<_>>()),
    )]);
    match dev_read.read(&pulls) {
        Ok(found) => {
            let answers: Vec<ForgeAnswer> = pulls
                .into_iter()
                .zip(found)
                .map(|(pull, found)| match found {
                    Ok(found) => ForgeAnswer::Found(found),
                    Err(failure) => ForgeAnswer::NotFound { pull, failure },
                })
                .collect();
            let next = again(&answers);
            Envelope::answered(&command, ForgeAnswers(answers), next).with_args(args)
        }
        Err(unasked) => {
            Envelope::refused(&command, unasked.refusal, &unasked.fix, describe).with_args(args)
        }
    }
}

/// What to do about a failure (of the forge) that asking again may mend, and none for one that it never mends.
fn mend(failure: &ForgeFailure) -> Option<String> {
    match failure {
        ForgeFailure::Missing => Some(format!(
            "Ask again for the pulls that the forge did not show, once each is named right and the token in `{FORGE_TOKEN_VARIABLE}` may see it."
        )),
        ForgeFailure::Refused => Some(format!(
            "Ask again for the pulls whose asking the forge refused, once `{FORGE_TOKEN_VARIABLE}` holds a token that it takes."
        )),
        ForgeFailure::Limited { until } => {
            let until = serde_json::to_value(until).unwrap_or_default();
            Some(format!(
                "Ask again for the pulls that the forge's limit kept, after {}.",
                until.as_str().unwrap_or_default()
            ))
        }
        ForgeFailure::Unreachable => {
            Some("Ask again later for the pulls that the forge did not answer.".to_owned())
        }
        ForgeFailure::Unreadable => None,
    }
}

/// Returns `dev read` for the pulls of each failure (of the forge) that asking again may mend, one line for each sentence of [`mend`], in the order of the first pull that each holds, each pull one word of a shell.
fn again(answers: &[ForgeAnswer]) -> Vec<NextAction> {
    let mut lines: Vec<(String, Vec<String>)> = Vec::new();
    let mendable = answers.iter().filter_map(|answer| match answer {
        ForgeAnswer::NotFound { pull, failure } => mend(failure).map(|sentence| (sentence, pull)),
        ForgeAnswer::Found(_) => None,
    });
    for (sentence, pull) in mendable {
        match lines.iter_mut().find(|(said, _)| *said == sentence) {
            Some((_, pulls)) => pulls.push(quoted(&pull.to_string())),
            None => lines.push((sentence, vec![quoted(&pull.to_string())])),
        }
    }
    lines
        .into_iter()
        .map(|(sentence, pulls)| {
            NextAction::literal(
                &format!("firstorder {} {}", DEV_READ.words, pulls.join(" ")),
                &sentence,
            )
        })
        .collect()
}
