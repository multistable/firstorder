// SPDX-License-Identifier: Apache-2.0
//! What a page of a list that a door answers says of the rest: one sentence for every list that is read a page at a time.

use std::fmt::Display;

/// Returns what a page of a list of `total` things, asked after the one that `after` names, says where more stand after `last`, the last that it lists: that they do, since its own `after` says how the next is asked. Where it lists nothing, and so has no last, it says that nothing stands after the one that was named, or, where none was, `none`, the list's own sentence.
pub(crate) fn guidance<T>(
    total: u32,
    last: Option<&T>,
    after: Option<impl Display>,
    none: &str,
) -> String {
    match (last, after) {
        (Some(_), _) => format!("More of the {total} stand after these."),
        (None, Some(after)) => format!("Of the {total} in all, none stands after `{after}`."),
        (None, None) => none.to_owned(),
    }
}
