// SPDX-License-Identifier: Apache-2.0
//! What the start of a turn that the engine begins says its kind may read: what the policy in force as it began lets it, by its file `kinds.toml`, and what the program lets it where the policy has none.

use wire::Open;
use wire::access::{Classification, Kind};
use wire::log::Event;

use super::whole::Program;
use crate::policy::policy;

/// The engine writes in a turn's start what the policy in force lets the turn's kind read, so that a policy that says otherwise later takes nothing from what is known of that turn.
///
/// Scenario: the tests' policy says nothing of a kind. The engine begins the investigation of one card, and the build of another; then the policy gains the file `kinds.toml`, by which an investigation may read internal data and a build public data; and the engine begins an investigation and a build of two cards more.
///
/// Expected behavior:
/// - the first investigation's start says restricted data, and the first build's internal data;
/// - the second investigation's says internal data, and the second build's public data.
#[tokio::test]
async fn a_turn_begins_under_what_the_policy_lets_its_kind_read() {
    let mut program = Program::begun().await;
    let said =
        "[kind.build]\nmay_read = \"public\"\n\n[kind.investigate]\nmay_read = \"internal\"\n";
    let mut lowered = policy();
    lowered.insert("kinds.toml".to_owned(), said.to_owned());

    let mut began = begins_each(&mut program).await;
    program.both.keep(&lowered).await;
    began.extend(begins_each(&mut program).await);
    program.both.remove().await;

    assert_eq!(
        began,
        [
            (Kind::Investigate, Classification::Restricted),
            (Kind::Build, Classification::Internal),
            (Kind::Investigate, Classification::Internal),
            (Kind::Build, Classification::Public),
        ]
        .map(|(kind, class)| (Open::Known(kind), Some(Open::Known(class))))
    );
}

/// Has the engine begin the investigation of a new card and the build of another, and returns the kind of each turn that it began, with what its start says that the kind may read.
async fn begins_each(program: &mut Program) -> Vec<(Open<Kind>, Option<Open<Classification>>)> {
    let investigated = program.created().await;
    let built = program.waiting().await;
    let mut began = Vec::new();
    for card in [investigated, built] {
        program.advances(card).await;
        for entry in program.both.entries(card).await {
            if let Event::TurnStarted(started) = entry.event {
                began.push((started.kind, started.may_read));
            }
        }
    }
    began
}
