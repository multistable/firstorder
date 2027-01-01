// SPDX-License-Identifier: Apache-2.0
//! What GitHub's expressions, `${{ … }}`, name in a workflow's texts: the secrets that they read, and whose code they point at.
//!
//! An expression is taken apart only as far as the names in it: `secrets.KEY` and `secrets['KEY']` are one name, in any case of letters, and what stands in quotes is text and no name. Nothing is worked out. One that is never closed, or a quote in one, is read to the end of its text: GitHub runs no workflow that holds either.
//!
//! A condition, `if`, is an expression without these marks, and GitHub lets none read a secret, so what one names outside them is not looked for.

use std::collections::BTreeSet;
use std::str::Chars;

use landing_domain::workflows::{Checkout, Secret, SecretName};
use serde_json::Value;

/// What opens an expression.
const OPENS: &str = "${{";

/// What names code of the repository's own, whoever started the workflow, where an event that people from outside can cause runs it: the branch, the tag or the commit that it runs, the branch that a pull request goes to, and the repository itself.
const OWN: [&[&str]; 8] = [
    &["github", "ref"],
    &["github", "ref_name"],
    &["github", "sha"],
    &["github", "base_ref"],
    &["github", "repository"],
    &["github", "repository_owner"],
    &["github", "event", "pull_request", "base"],
    &["github", "event", "repository"],
];

/// What names the code of the pull request that started a workflow, or that started the run before it.
const PULLS: [&[&str]; 8] = [
    &["github", "head_ref"],
    &["github", "event", "pull_request", "head"],
    &["github", "event", "pull_request", "merge_commit_sha"],
    &["github", "event", "workflow_run", "head_branch"],
    &["github", "event", "workflow_run", "head_commit"],
    &["github", "event", "workflow_run", "head_repository"],
    &["github", "event", "workflow_run", "head_sha"],
    &["github", "event", "workflow_run", "pull_requests"],
];

/// A part of an expression, as far as names go.
#[derive(PartialEq, Eq)]
enum Token {
    /// A name, or a word such as `true`.
    Name(String),
    /// What stands in quotes.
    Text(String),
    /// Any other letter but white space.
    Mark(char),
}

/// What an expression names, such as `github.event.number`.
struct Path {
    /// Its names in small letters, from the first down.
    names: Vec<String>,
    /// Whether what follows them is worked out as the workflow runs.
    worked_out: bool,
}

impl Path {
    /// Returns whether it names what one of `known` does, or a part of that.
    fn is_of(&self, known: &[&[&str]]) -> bool {
        known.iter().any(|known| {
            self.names.len() >= known.len()
                && self.names.iter().zip(*known).all(|(name, of)| name == of)
        })
    }
}

/// Returns whether `text` holds an expression.
pub(super) fn holds_one(text: &str) -> bool {
    text.contains(OPENS)
}

/// Returns the secrets that the expressions anywhere in `said` read, those in the keys of its maps among them.
pub(super) fn secrets(said: &Value) -> BTreeSet<Secret> {
    let mut secrets = BTreeSet::new();
    gather(said, &mut secrets);
    secrets
}

/// Adds to `secrets` those that the expressions anywhere in `said` read.
fn gather(said: &Value, secrets: &mut BTreeSet<Secret>) {
    match said {
        Value::String(text) => secrets.extend(read_by(text)),
        Value::Array(several) => several.iter().for_each(|one| gather(one, secrets)),
        Value::Object(fields) => {
            for (key, one) in fields {
                secrets.extend(read_by(key));
                gather(one, secrets);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

/// Returns the secrets that the expressions of `text` read, each as often as they do.
fn read_by(text: &str) -> impl Iterator<Item = Secret> {
    paths(text).into_iter().filter_map(|path| secret(&path))
}

/// Returns the secret that `path` reads, or none where it reads no secret of the repository.
fn secret(path: &Path) -> Option<Secret> {
    let mut names = path.names.iter().map(String::as_str);
    if names.next() != Some("secrets") {
        return None;
    }
    match names.next() {
        Some(name) if SecretName::is_run_token(name) => None,
        Some(name) => Some(SecretName::read(name).map_or(Secret::WorkedOut, Secret::Named)),
        None if path.worked_out => Some(Secret::WorkedOut),
        None => Some(Secret::Every),
    }
}

/// Returns whose code a checkout takes that is given `text`: a pull request's, where an expression names it or the name does that GitHub keeps it under; code that is worked out as the job runs, where an expression names anything that is not known to be the repository's own; and otherwise none of a pull request's.
pub(super) fn checkout(text: &str) -> Checkout {
    let paths = paths(text);
    if text.contains("refs/pull/") || paths.iter().any(|path| path.is_of(&PULLS)) {
        Checkout::Pull
    } else if paths.iter().all(|path| path.is_of(&OWN)) {
        Checkout::NotPull
    } else {
        Checkout::WorkedOut
    }
}

/// Returns what the expressions of `text` name.
fn paths(text: &str) -> Vec<Path> {
    let mut paths = Vec::new();
    let mut rest = text;
    while let Some((_, opened)) = rest.split_once(OPENS) {
        let (tokens, after) = tokens(opened);
        rest = after;
        let mut left = tokens.as_slice();
        let mut within = false;
        while let [first, others @ ..] = left {
            left = others;
            if let (Token::Name(root), false) = (first, within) {
                let (path, others) = path(root, others);
                paths.push(path);
                left = others;
            }
            within = *first == Token::Mark('.');
        }
    }
    paths
}

/// Returns the path that opens with the name `root` and goes on in `rest`, and what follows it.
fn path<'a>(root: &str, mut rest: &'a [Token]) -> (Path, &'a [Token]) {
    let mut names = vec![root.to_ascii_lowercase()];
    while let [Token::Mark('.'), Token::Name(name), after @ ..]
    | [
        Token::Mark('['),
        Token::Text(name),
        Token::Mark(']'),
        after @ ..,
    ] = rest
    {
        names.push(name.to_ascii_lowercase());
        rest = after;
    }
    let worked_out = rest.first() == Some(&Token::Mark('['));
    (Path { names, worked_out }, rest)
}

/// Returns the parts of the expression that `opened` begins with, and the text after it.
fn tokens(opened: &str) -> (Vec<Token>, &str) {
    let mut tokens = Vec::new();
    let mut letters = opened.chars();
    while let Some(letter) = letters.next() {
        let rest = letters.as_str();
        if letter == '}' && rest.starts_with('}') {
            break;
        }
        if letter == '\'' {
            tokens.push(Token::Text(quoted(&mut letters)));
        } else if letter.is_ascii_alphabetic() || letter == '_' {
            // The name's end is looked for, and the rest is never gone over again, so that a text of many names costs its length once.
            let ends = rest.find(|next| !in_name(next)).unwrap_or(rest.len());
            let (more, after) = rest.split_at_checked(ends).unwrap_or((rest, ""));
            tokens.push(Token::Name(format!("{letter}{more}")));
            letters = after.chars();
        } else if !letter.is_whitespace() {
            tokens.push(Token::Mark(letter));
        }
    }
    (tokens, letters.as_str())
}

/// Returns the text that `letters` hold up to the quote that closes it. Two quotes in a row are one of its letters.
fn quoted(letters: &mut Chars<'_>) -> String {
    let mut text = String::new();
    while let Some(letter) = letters.next() {
        if letter == '\'' {
            if !letters.as_str().starts_with('\'') {
                break;
            }
            letters.next();
        }
        text.push(letter);
    }
    text
}

/// Returns whether `letter` may stand in a name after its first.
fn in_name(letter: char) -> bool {
    letter.is_ascii_alphanumeric() || letter == '_' || letter == '-'
}
