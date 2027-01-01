// SPDX-License-Identifier: Apache-2.0
//! The refusal `bad_policy`, which says every problem of a policy at once, each in its file.
//!
//! The reading of the files says a problem for each file that is missing or is none of the policy's, and for each that holds no TOML of its file's shape; and one, by its JSON pointer, for the first person whose address `people.toml` lists again. A context's check of its part says a problem for each value that it refuses, by the value's JSON pointer, since it reads the file's type and never its text.

use crate::{Code, Problem, Problems, Refusal};

/// Returns the refusal `bad_policy` that says each of `problems`, in their order, or none where there is none.
///
/// The reading's problems come in the order of the policy files, `board.toml`, `people.toml`, `tags.toml`, `repositories.toml`, `limits.toml`, `settings.toml`, `kinds.toml`, and then each name that is no policy file, in the byte order of the names; a context's check's in the order that it gives them. Its message says the first problem, for a person, and its `details` are [`Problems`], for a program.
#[must_use]
pub fn refusal(problems: &[Problem]) -> Option<Refusal> {
    problems
        .split_first()
        .map(|(first, rest)| bad_policy(first, rest))
}

/// Returns the refusal `bad_policy` that says `first` and then each of `rest`.
pub(crate) fn bad_policy(first: &Problem, rest: &[Problem]) -> Refusal {
    Problems::refusal(Code::BadPolicy, "policy", first, rest)
}
