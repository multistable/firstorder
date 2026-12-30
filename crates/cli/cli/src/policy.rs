// SPDX-License-Identifier: Apache-2.0
//! `policy check`: a policy read from the files of its folder, and judged by the contexts that the program hands it. The other command of its group, `policy show`, stands in `policy/show.rs`.
//!
//! This crate reads the folder and the policy's shape, both the published language's, and knows no context: the [`Judgements`] that it is handed say what the contexts refuse in a policy that read.

pub(crate) mod show;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::{Map, Value};
use wire::policy::{Checked, Policy, PolicyFile, refusal};
use wire::{Envelope, Location, NextAction, Problem, Refusal};

use crate::answers::misread;
use crate::commands::POLICY_CHECK;
use crate::words::{Given, Unread};

/// The judgements by which the program checks a policy that read, each a context's. The host fills it, and hands it to [`run`](crate::run).
pub trait Judgements {
    /// Returns what the contexts refuse in `policy`, as its problems, each context's in its own order. Empty where the policy holds.
    fn judge(&self, policy: &Policy) -> Vec<Problem>;
}

/// What to do about a policy that does not hold.
pub(crate) const MEND: &str = "Mend each problem in `details`, then check the policy again.";

/// Answers `policy check` with what its form read of the words after its own, its one folder: the files read, where the policy holds, or the refusal that says each of its problems.
pub(crate) fn answer(judgements: &dyn Judgements, given: &Given<'_>) -> Envelope<Checked> {
    let command = POLICY_CHECK.line();
    let &[folder] = given.places.as_slice() else {
        return misread(&POLICY_CHECK, &Unread::Places(given.places.len()));
    };
    let args = POLICY_CHECK.args(given);
    match checked(judgements, folder) {
        Ok(checked) => Envelope::answered(&command, checked, Vec::new()).with_args(args),
        Err(refused) => self::refused(&command, *refused, folder, args),
    }
}

/// Returns the refusal of `command`, run with `args`, whose policy in `folder` does not hold, as `refusal` says each of its problems: its fix is to mend each, and the one command that it offers is `policy check` of the folder, the line that says each problem, a folder that opens with `--`, which `org create` takes as `--policy`'s value, given as `./--…`. `policy check` and `org create` each refuse so.
pub(crate) fn refused<R>(
    command: &str,
    refusal: Refusal,
    folder: &str,
    args: Map<String, Value>,
) -> Envelope<R> {
    let here = if folder.starts_with("--") { "./" } else { "" };
    let check = POLICY_CHECK.with(&[format!("{here}{folder}")]);
    let next = vec![NextAction::literal(&check, POLICY_CHECK.says)];
    Envelope::refused(command, refusal, MEND, next).with_args(args)
}

/// Returns what `policy check` answers of the policy in `folder`, or the refusal `bad_policy` that says each of its problems, as [`held`] does.
fn checked(judgements: &dyn Judgements, folder: &str) -> Result<Checked, Box<Refusal>> {
    let (texts, _) = held(judgements, folder)?;
    Ok(Checked {
        read: PolicyFile::ALL
            .iter()
            .copied()
            .filter(|file| texts.contains_key(file.name()))
            .collect(),
        disagreeing: Vec::new(),
    })
}

/// Returns the text of each policy file in `folder`, under its name, and the policy that they hold, as read, where it holds; or the refusal `bad_policy` that says each of its problems: those of the folder's reading, the policy files that cannot be read as text, else those of the policy's, else those that the contexts judge.
pub(crate) fn held(
    judgements: &dyn Judgements,
    folder: &str,
) -> Result<(BTreeMap<String, String>, Policy), Box<Refusal>> {
    let texts = texts(folder)?;
    let policy = Policy::read(&texts)?;
    if let Some(refused) = refusal(&judgements.judge(&policy)) {
        return Err(Box::new(refused));
    }
    Ok((texts, policy))
}

/// Returns the text of each policy file in `folder`, under its name, and each other name in it under no text, so that the policy's reading tells it none of the policy's files, whatever it holds; or the refusal that says each policy file that cannot be read as a file of UTF-8 text, in the order of the policy files. The reading would call such a file missing, so the policy is not read while one stands. Where the folder cannot be read, none of its files can be, and each policy file is said to be one that cannot be read, with why the folder could not be.
fn texts(folder: &str) -> Result<BTreeMap<String, String>, Box<Refusal>> {
    let listed = fs::read_dir(Path::new(folder)).and_then(|entries| {
        entries
            .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
            .collect::<Result<BTreeSet<_>, _>>()
    });
    let names = match listed {
        Ok(names) => names,
        Err(error) => {
            let message = format!(
                "The file cannot be read, since the folder `{folder}` cannot be read: {error}."
            );
            let unread: Vec<Problem> = PolicyFile::ALL
                .iter()
                .map(|file| Problem::new(file.name(), Location::Whole, &message))
                .collect();
            return refusal(&unread)
                .map_or_else(|| Ok(BTreeMap::new()), |refused| Err(Box::new(refused)));
        }
    };
    let mut texts: BTreeMap<String, String> = names
        .iter()
        .filter(|name| PolicyFile::ALL.iter().all(|file| file.name() != *name))
        .map(|name| (name.clone(), String::new()))
        .collect();
    let mut problems = Vec::new();
    for file in PolicyFile::ALL
        .iter()
        .filter(|file| names.contains(file.name()))
    {
        let name = file.name();
        let message = match fs::read(Path::new(folder).join(name)).map(String::from_utf8) {
            Ok(Ok(text)) => {
                texts.insert(name.to_owned(), text);
                continue;
            }
            Ok(Err(_)) => {
                "The file is no UTF-8 text, and a policy file is TOML, which is.".to_owned()
            }
            Err(error) => format!("The file cannot be read: {error}."),
        };
        problems.push(Problem::new(name, Location::Whole, &message));
    }
    refusal(&problems).map_or(Ok(texts), |refused| Err(Box::new(refused)))
}
