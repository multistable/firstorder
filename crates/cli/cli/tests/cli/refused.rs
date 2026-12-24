// SPDX-License-Identifier: Apache-2.0
//! What a part of the host or a reader of a command's words answers, as its makers make it.

use client::{REPORT, Stop};
use firstorder_cli::Refused;
use wire::{Code, Open};

/// A bug that a part or the host makes by its maker says to report it, as the client's bugs do, and its stop says it whole.
///
/// Scenario: a bug is made, with a message of its own, and given as the stop that a card command answers with.
///
/// Expected behavior:
/// - the refusal is `bug`, with the message given, and its fix is the client's sentence of a bug;
/// - the stop holds the same refusal and the same fix.
#[test]
fn a_bug_says_to_report_it_as_the_clients_bugs_do() {
    let refused = Refused::bug("The part met a fault of its own.");

    assert_eq!(refused.refusal.code(), Open::Known(Code::Bug));
    assert_eq!(
        refused.refusal.to_string(),
        "The part met a fault of its own."
    );
    assert_eq!(refused.fix, REPORT);
    let stop = Stop::from(*refused);
    assert_eq!(stop.refusal.code(), Open::Known(Code::Bug));
    assert_eq!(stop.fix.as_deref(), Some(REPORT));
}
