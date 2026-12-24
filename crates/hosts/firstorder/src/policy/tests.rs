// SPDX-License-Identifier: Apache-2.0
//! The program's own judgements of a policy, on the default policy that it carries: they stand in no crate that a test can call, and a run of the program would judge a folder on the disk, never the carried files.

use cli::Judgements;
use wire::policy::{Policy, default_policy};

use super::Contexts;

/// The program's judgements find no problem in the default policy that it carries.
///
/// Scenario: the default policy's files are read, and judged by the program's contexts, the board's and then landing's.
///
/// Expected behavior:
/// - no context finds a problem.
#[test]
fn the_program_finds_no_problem_in_the_default_policy() {
    let policy = Policy::read(&default_policy()).unwrap();

    let found = Contexts.judge(&policy);

    assert_eq!(found, []);
}
