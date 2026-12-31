// SPDX-License-Identifier: Apache-2.0
//! The skill that the program carries, whose text stands beside this file, and its stamp: the line of its opening that says which version of the program wrote it, and by which the program tells a page that it may write over from one that somebody changed.

use sha2::{Digest as _, Sha256};

/// The skill's name, which its page and its folder have too.
pub(crate) const NAME: &str = "using-the-board";

/// The skill's page, its stamp empty.
const PAGE: &str = include_str!("using-the-board.md");

/// What stands before a stamp in a page, its line's opening.
const OPENS: &str = "\nmetadata: {firstorder: \"";

/// What stands after a stamp in a page, its line's end.
const CLOSES: &str = "\"}\n";

/// Returns the skill's page as the program of `version` writes it: stamped with that version, a space and the digest of the page as it stands with the version alone in its stamp.
pub(crate) fn page(version: &str) -> String {
    let stamped = |stamp: &str| {
        PAGE.replacen(
            &format!("{OPENS}{CLOSES}"),
            &format!("{OPENS}{stamp}{CLOSES}"),
            1,
        )
    };
    stamped(&format!("{version} {}", digest(&stamped(version))))
}

/// Returns the version of the program that wrote `text`, where it stands as that program wrote it, whichever words its page then held; none where it was changed since, its version among the rest, or no program wrote it.
pub(crate) fn version_of(text: &str) -> Option<&str> {
    let (before, rest) = text.split_once(OPENS)?;
    let (stamp, after) = rest.split_once(CLOSES)?;
    let (version, written) = stamp.split_once(' ')?;
    let undigested = format!("{before}{OPENS}{version}{CLOSES}{after}");
    (digest(&undigested) == written).then_some(version)
}

/// Returns the digest that a stamp holds of `page`: the first 12 digits of its SHA-256, written in hexadecimal.
fn digest(page: &str) -> String {
    let digest = hex::encode(Sha256::digest(page));
    digest.chars().take(12).collect()
}
