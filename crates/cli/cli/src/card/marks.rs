// SPDX-License-Identifier: Apache-2.0
//! What the commands of the marks on a card share, the tag that a line names; and, beneath, the leaves that put a tag or a link on a card and take one off it, the two of a card's pause, which is a tag too, and the one that notes a step there. The board judges who may: a leaf sends what its line says.

pub(crate) mod link;
pub(crate) mod note;
pub(crate) mod pause;
pub(crate) mod resume;
pub(crate) mod tag;
pub(crate) mod unlink;
pub(crate) mod untag;

use wire::board::TagId;

use crate::words::{Flag, Unread, Written};

/// A tag's id, as a word of a line: the one statement of its form. It is not said where one is found: `card tag` takes the id of a tag that no card and no policy holds yet. `card list`, which finds the cards that carry one, says where beside it.
pub(crate) const TAG: Written = Written {
    how: "[a-z]([a-z0-9-]{0,61}[a-z0-9])?",
    reads: |word| word.parse::<TagId>().is_ok(),
    found: None,
};

/// `--tag`, the tag to add or to take away, by its id, as [`tag_of`] reads it.
const NAMING_A_TAG: Flag = Flag::written("--tag", TAG).required();

/// Returns the tag that `word`, the value of `--tag`, names by its id.
///
/// # Errors
///
/// Why the form does not take a value that is no tag's id, which the program said before the leaf ran.
fn tag_of(word: &str) -> Result<TagId, Unread> {
    word.parse().map_err(|_| TAG.unread(NAMING_A_TAG.name))
}
