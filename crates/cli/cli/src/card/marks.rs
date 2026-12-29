// SPDX-License-Identifier: Apache-2.0
//! What the commands of the marks on a card share, the tag that a line names; and, beneath, the leaves that put a tag or a link on a card and take one off it. The board judges who may: a leaf sends what its line says.

pub(crate) mod link;
pub(crate) mod tag;
pub(crate) mod unlink;
pub(crate) mod untag;

use wire::board::TagName;

use crate::Refused;
use crate::card::refusing;
use crate::words::Flag;

/// `--name`, the name of the tag to add or to take away.
const NAMED: Flag = Flag::valued("--name").required();

/// Returns the name of a tag that `word`, the value of `--name`, gives, as the board reads one.
///
/// # Errors
///
/// The refusal of an empty name, `bad_ref`, with what to do about it.
fn tag_named(word: &str) -> Result<TagName, Box<Refused>> {
    word.parse().map_err(refusing(
        "Give `--name` the name of a tag, as `needs-data`.",
    ))
}
