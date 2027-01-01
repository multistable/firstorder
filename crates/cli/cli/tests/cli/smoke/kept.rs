// SPDX-License-Identifier: Apache-2.0
//! What a walk does with its card where its create was sent and nobody knows whether it was kept.

use firstorder_cli::testing;
use wire::Code;

use super::server::{CARD, Server};
use super::{LINE, walked};

/// A create that may have been kept has its card closed, though the walk ends by a refusal of the create.
///
/// Scenario: a server does not answer a create, and refuses it as not allowed when it is asked again: once it answers the close, once it refuses that too, and once it says that there is no such card; another's first answer to the create does not read, which the client says as `usage`; and a walk is asked to end after a create that was not answered.
///
/// Expected behavior:
/// - each walk ends by the create's refusal, or as `interrupted`, and sent one close of the card;
/// - the one whose close was refused offers first to close the card; none of the others offers it.
#[test]
fn a_create_that_may_have_been_kept_has_its_card_closed() {
    let twice = || Server::giving([]).creating([Code::Away, Code::NotPermitted]);
    let close = format!("firstorder card close {} --how answer", *CARD);
    let runs = [
        (twice(), None, "not_permitted", false),
        (
            twice().closing([Code::NotPermitted]),
            None,
            "not_permitted",
            true,
        ),
        (
            twice().closing([Code::NoCard]),
            None,
            "not_permitted",
            false,
        ),
        (
            Server::giving([]).creating([Code::Usage]),
            None,
            "usage",
            false,
        ),
        (twice(), Some(0), "smoke_failed", false),
    ];

    for (server, before, code, open) in runs {
        let (_, _, answer) = walked(LINE, &server, before);

        assert_eq!(answer["error"]["code"], code);
        assert_eq!(server.closes().len(), 1, "{answer}");
        let next = testing::next_lines(&answer);
        assert_eq!(next[0] == close, open, "{answer}");
        assert_eq!(next.contains(&close.as_str()), open, "{answer}");
    }
}
