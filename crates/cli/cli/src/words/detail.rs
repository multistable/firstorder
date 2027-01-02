// SPDX-License-Identifier: Apache-2.0
//! `--detail full`, by which a line asks for what its answer leaves out without it: the one flag and the one reader of its value, so that a listing and a command that take it say it, read it and refuse it alike.

use super::{Choice, Flag, Given};

/// The one value of `--detail`.
const FULL: &str = "full";

/// `--detail full`, as [`in_full`] reads it, and which a line may leave out. The `--detail` of `card check`, which holds a person's words on a check, is another flag.
pub(crate) const DETAIL: Flag = Flag::one_of(
    "--detail",
    Choice {
        valid: || vec![FULL.to_owned()],
    },
);

/// Returns whether the line that gave `given` asks for its answer in full.
pub(crate) fn in_full(given: &Given<'_>) -> bool {
    given.value(DETAIL.name) == Some(FULL)
}
