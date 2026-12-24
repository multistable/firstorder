// SPDX-License-Identifier: Apache-2.0
//! Law 16's check `signoff`: the card's check of that name is the change's sign-off, so that a change waits on its sign-off once, however the board gives it.

use firstorder_landing_domain::{Kept, Protected, SignOff, Touch, Touched, Verdict};
use serde_json::json;
use wire::landing::PullRead;

use super::protected::judged;
use super::{CORE, both, check, may_merge, open, run, waits};
use crate::fixtures::number;

/// Returns `multistable/firstorder`'s pull 1, whose `ci-ok` passed, and which modifies the file at `path`, with nothing to show.
fn changing(path: &str) -> PullRead {
    open(
        CORE,
        1,
        &[run("ci-ok", "passed")],
        &json!({"files": {"listed": [{"path": path, "edit": "modified", "patch": ""}], "whole": true}}),
    )
}

/// Returns the verdict on the change whose one pull is `read`, under [`both`], with the checks `checks` and its sign-off as `sign_off` says, nothing lifted.
fn signed(read: &PullRead, checks: &[&str], sign_off: SignOff) -> Verdict {
    judged(
        std::slice::from_ref(read),
        &[],
        &both(),
        checks,
        sign_off,
        &[],
    )
}

/// The card's check `signoff` is the change's sign-off, so that a change waits on it once: where the change owes its sign-off for a protected touch, the check is not said again; where the sign-off was given, neither keeps the change, with a touch or without one; where the change owes nothing for a touch, the check is its one wait.
///
/// Scenario: the board gives `signoff` and then `design`, neither set. `multistable/firstorder`'s pull, whose `ci-ok` passed, modifies `Cargo.lock`, and the sign-off is not given; then it is given; then it is given and the board gives `signoff` alone. Then the pull modifies `src/lib.rs`, which touches nothing, with `signoff` and `design`, the sign-off not given; then given.
///
/// Expected behavior:
/// - the lockfile, not given, waits on its sign-off for the dependencies, then on `design`, and not on `signoff`;
/// - the lockfile, given, waits on `design` alone, and with `signoff` alone it may merge;
/// - the plain file, not given, waits on `signoff`, then on `design`;
/// - the plain file, given, waits on `design` alone.
#[test]
fn the_check_signoff_is_the_sign_off_and_keeps_a_change_once() {
    let lockfile = changing("Cargo.lock");
    let plain = changing("src/lib.rs");
    let checks: &[&str] = &["signoff", "design"];

    assert_eq!(
        signed(&lockfile, checks, SignOff::NotGiven),
        waits(vec![
            Kept::SignOff(vec![Protected {
                pull: number(CORE, 1),
                touched: Touched::File {
                    touch: Touch::Dependencies,
                    path: "Cargo.lock".parse().unwrap(),
                },
            }]),
            check("design"),
        ])
    );
    assert_eq!(
        signed(&lockfile, checks, SignOff::Given),
        waits(vec![check("design")])
    );
    assert_eq!(
        signed(&lockfile, &["signoff"], SignOff::Given),
        may_merge(CORE, 1, Vec::new())
    );
    assert_eq!(
        signed(&plain, checks, SignOff::NotGiven),
        waits(vec![check("signoff"), check("design")])
    );
    assert_eq!(
        signed(&plain, checks, SignOff::Given),
        waits(vec![check("design")])
    );
}
