// SPDX-License-Identifier: Apache-2.0
//! `policy check`: a policy read from the files of its folder, and judged by the contexts that the program hands it.
//!
//! This crate reads the folder and the policy's shape, both the published language's, and knows no context: the [`Judgements`] that it is handed say what the contexts refuse in a policy that read.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::path::Path;

use serde_json::{Map, Value};
use wire::policy::{Checked, Location, Policy, PolicyFile, Problem, refusal};
use wire::{Code, Envelope, NextAction, Refusal};

use crate::commands::{DESCRIBE, POLICY_CHECK};

/// The judgements by which the program checks a policy that read, each a context's. The host fills it, and hands it to [`run`](crate::run).
pub trait Judgements {
    /// Returns what the contexts refuse in `policy`, as its problems, each context's in its own order. Empty where the policy holds.
    fn judge(&self, policy: &Policy) -> Vec<Problem>;
}

/// What to do about a policy that does not hold.
pub(crate) const MEND: &str = "Mend each problem in `details`, then check the policy again.";

/// Returns the folder that `words`, those after the command's own, name: one word, of UTF-8 text.
pub(crate) fn folder(words: &[OsString]) -> Option<&str> {
    match words {
        [folder] => folder.to_str(),
        _ => None,
    }
}

/// Answers `policy check` with `words` after its own: the files read, where the policy holds, or the refusal that says each of its problems. A line that names no one folder is refused before anything is read.
pub(crate) fn answer(judgements: &impl Judgements, words: &[OsString]) -> Envelope<Checked> {
    let command = format!("firstorder {}", POLICY_CHECK.words);
    let Some(folder) = folder(words) else {
        return Envelope::refused(
            &command,
            Refusal::new(
                Code::Usage,
                "`policy check` takes one folder, and this line gives it none, more than one, or one that is no UTF-8 text.",
            ),
            "Give `policy check` the one folder that holds `board.toml`, `people.toml` and `tags.toml`.",
            vec![NextAction::literal(
                &format!("firstorder {}", DESCRIBE.words),
                DESCRIBE.says,
            )],
        );
    };
    let args = Map::from_iter([("folder".to_owned(), Value::from(folder))]);
    match checked(judgements, folder) {
        Ok(checked) => Envelope::answered(&command, checked, Vec::new()).with_args(args),
        Err(refused) => {
            let again = format!("{command} {}", quoted(folder));
            let next = vec![NextAction::literal(&again, POLICY_CHECK.says)];
            Envelope::refused(&command, *refused, MEND, next).with_args(args)
        }
    }
}

/// Returns what `policy check` answers of the policy in `folder`, or the refusal `bad_policy` that says each of its problems, as [`held`] does.
fn checked(judgements: &impl Judgements, folder: &str) -> Result<Checked, Box<Refusal>> {
    let texts = held(judgements, folder)?;
    Ok(Checked {
        read: PolicyFile::ALL
            .into_iter()
            .filter(|file| texts.contains_key(file.name()))
            .collect(),
        disagreeing: Vec::new(),
    })
}

/// Returns the text of each policy file in `folder`, under its name, where the policy that they hold holds; or the refusal `bad_policy` that says each of its problems: those of the folder's reading, the policy files that cannot be read as text, else those of the policy's, else those that the contexts judge.
pub(crate) fn held(
    judgements: &impl Judgements,
    folder: &str,
) -> Result<BTreeMap<String, String>, Box<Refusal>> {
    let texts = texts(folder)?;
    let policy = Policy::read(&texts)?;
    if let Some(refused) = refusal(&judgements.judge(&policy)) {
        return Err(Box::new(refused));
    }
    Ok(texts)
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

/// Returns `word` as a shell reads it back as one word: as it is where it holds only letters, digits and `-_./:@%+,=`, and between single quotes otherwise.
pub(crate) fn quoted(word: &str) -> String {
    let plain = !word.is_empty()
        && word
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || "-_./:@%+,=".contains(letter));
    if plain {
        word.to_owned()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}
