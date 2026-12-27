// SPDX-License-Identifier: Apache-2.0
//! What an advance leaves of a card whose lock another unit holds: the card as it was, its lines, its due time and since when it has failed.

use board_ports::Store as _;
use flow_application::Advanced;
use wire::board::{Role, Why};

use super::{Both, UNREAD, accepted};
use crate::engine::at;

/// A card whose lock another unit holds is passed over at once: the advance waits for no lock, writes nothing and keeps nothing, so that the card stays due, and failing since, as it was, and a later advance takes its step.
///
/// Scenario: an engine claims a lease at 0 s; a card that the program holds is created in intake at 5 s, and a person accepts it at 6 s; the engine follows the log at 8 s, and keeps at 10 s that the card failed. Another unit locks the card and holds it; the engine advances the card at 30 s. The other unit ends, and the engine advances the card again at 31 s.
///
/// Expected behavior:
/// - the first advance answers that the card was passed over, which is no failure;
/// - the card has failed since 10 s and is due at 20 s, before that advance and after it, and its log holds the lines that it held;
/// - the second moves the card into waiting to start, for `accepted`.
#[tokio::test]
async fn a_card_whose_lock_another_unit_holds_is_passed_over_and_stays_as_it_was() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[accepted(made)]).await;
    both.follow(8, lease, 10).await;
    both.failed(10, lease, made).await;
    let before = (both.failing(lease, made).await, both.entries(made).await);

    let held = both.locked(20, &[made]).await;
    let passed = both.advance(30, lease, made, &UNREAD).await;
    both.board(20).finish(held).await.unwrap();
    let after = (both.failing(lease, made).await, both.entries(made).await);
    let moved = both.advance(31, lease, made, &UNREAD).await;
    both.remove().await;

    assert_eq!(passed, Ok(Advanced::PassedOver));
    assert_eq!(before.0, (Some(at(10)), Some(at(20))));
    assert_eq!(after, before);
    assert_eq!(
        moved,
        Ok(Advanced::Moved {
            to: Role::WaitingToStart,
            why: Why::Accepted
        })
    );
}
