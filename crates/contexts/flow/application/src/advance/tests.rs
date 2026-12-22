// SPDX-License-Identifier: Apache-2.0
//! What the advance does with the card that its lock read, held here since the board's store keeps only lines that this program writes: a test through it cannot show a line of a newer program's.

use std::num::NonZeroU16;
use std::str::FromStr;

use board_application::Read;
use wire::board::CardId;

use super::{Advanced, Locked, locked};
use crate::Failure;

/// Returns the card whose id ends in `n`.
fn card(n: u8) -> CardId {
    CardId::from_str(&format!("00000000-0000-0000-0000-{n:012}")).unwrap()
}

/// A card that holds a line of a newer program's is left alone, answered with the line's kind and shape; a card that the board does not hold is the advance's error.
///
/// Scenario: the lock of card 1 reads a line of the kind `card.newer` in the shape 2; the lock of card 2 reads no card.
///
/// Expected behavior:
/// - card 1 is answered as newer, with the kind `card.newer` and the shape 2;
/// - card 2 fails, naming the card.
#[test]
fn a_card_of_a_newer_line_is_left_alone_and_one_that_the_board_does_not_hold_is_an_error() {
    let v = NonZeroU16::new(2).unwrap();
    let newer = Read::Newer {
        kind: "card.newer".to_owned(),
        v,
    };

    let left = locked(Some(newer), card(1));
    let missing = locked(None, card(2));

    assert_eq!(
        left,
        Ok(Locked::Left(Advanced::Newer {
            kind: "card.newer".to_owned(),
            v
        }))
    );
    assert_eq!(missing, Err(Failure::NoSuchCard(card(2))));
}
