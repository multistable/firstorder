// SPDX-License-Identifier: Apache-2.0
//! How long a walk may last, as its waits give it, beside the words of the command's own help, which no wait writes. That a walk does last so long, and no longer, is held in `tests/cli/smoke/lasting.rs`.

use std::time::Duration;

use super::super::SMOKE;
use super::{BEGUN, CALL, CLAIMED, CLOSED, ENDED, STARTED, longest, over};

/// The help says the two longest times of a walk as its waits give them, so that a wait that is changed has the help changed too.
///
/// Scenario: the two times are added up from the constants, each wait with the one call that may begin as it ends: for a walk whose `--within` is past, a call and the two waits of the close; for one with no `--within`, the create, the five steps that the log shows and the two waits of the close.
///
/// Expected behavior:
/// - the times that the walk says of itself are those;
/// - the help of `smoke` holds the first in seconds, and the second in minutes begun.
#[test]
fn the_help_says_how_long_a_walk_may_last_by_its_waits() {
    let add = |waits: &[Duration]| waits.iter().map(|wait| *wait + CALL).sum::<Duration>();
    let past = CALL + add(&[CLOSED, CLOSED]);
    let whole = add(&[CALL, CALL, BEGUN, CLAIMED, STARTED, ENDED, CLOSED, CLOSED]);

    assert_eq!((over(), longest()), (past, whole));
    for said in [
        format!("up to {} seconds longer than `--within`", past.as_secs()),
        format!(
            "up to {} minutes with no `--within`",
            whole.as_secs().div_ceil(60)
        ),
    ] {
        assert!(SMOKE.says.contains(&said), "{said}");
    }
}
