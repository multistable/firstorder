// SPDX-License-Identifier: Apache-2.0
//! The one role by which whoever asks is told what they are at a place: the widest that their grants give them there.

use firstorder_access_domain::DefaultRole;
use firstorder_access_domain::check::{At, Target, widest};

use super::{asking, at_board, card, closed, grant, in_acme, open, organisation, person};

/// A caller is told the widest role that a grant of theirs gives them on the board of what they ask about, and none of one that gives them nothing there.
///
/// Scenario: a person holds the role `member` and a guest's at the organisation, a reporter's and an engineer's at the board `main`, and a maintainer's at `ops`. They are told their role on a card of `main` that is nothing to them, on `main`, `other` and `ops` while each is open and once each is closed, at the organisation, and on `main` of another organisation.
///
/// Expected behavior:
/// - on `main` and its card it is `engineer`, and on `ops` `maintainer`, open or closed;
/// - on `other` it is `member` while it is open, and none once it is closed;
/// - at the organisation it is `member`, and in another organisation none.
#[test]
fn a_caller_is_told_the_widest_role_that_counts_on_the_board() {
    let asker = asking(
        person(2),
        vec![
            grant(DefaultRole::Member, At::Organisation),
            grant(DefaultRole::Guest, At::Organisation),
            at_board(DefaultRole::Reporter, "main"),
            at_board(DefaultRole::Engineer, "main"),
            at_board(DefaultRole::Maintainer, "ops"),
        ],
    );
    let told = |board| widest(&asker, &in_acme(Target::Board(board)));
    let mut elsewhere = in_acme(Target::Board(open("main")));
    elsewhere.organisation = organisation("other");

    for (id, when_open, when_closed) in [
        (
            "main",
            Some(DefaultRole::Engineer),
            Some(DefaultRole::Engineer),
        ),
        ("other", Some(DefaultRole::Member), None),
        (
            "ops",
            Some(DefaultRole::Maintainer),
            Some(DefaultRole::Maintainer),
        ),
    ] {
        assert_eq!(
            (told(open(id)), told(closed(id))),
            (when_open, when_closed),
            "{id}"
        );
    }
    assert_eq!(
        widest(&asker, &card(open("main"), Vec::new())),
        Some(DefaultRole::Engineer)
    );
    assert_eq!(
        widest(&asker, &in_acme(Target::Organisation)),
        Some(DefaultRole::Member)
    );
    assert_eq!(widest(&asker, &elsewhere), None);
}

/// A role that holds all that another does, and more, is the wider of the two, whichever grant comes first.
///
/// Scenario: for each two default roles of which the first holds every permission of the second and one that the second lacks, a person holds both, the first's grant before the second's and then after it, each at the organisation, and is told their role on an open board.
///
/// Expected behavior:
/// - it is the first's, each time;
/// - there are sixteen such pairs: `admin` with each of the six others, a maintainer with each of five, an engineer with each of four, and a reporter with a guest.
#[test]
fn a_role_that_holds_more_than_another_is_the_wider() {
    let mut pairs = 0;
    for wide in DefaultRole::ALL {
        for narrow in DefaultRole::ALL {
            if !wide.permissions().is_superset(&narrow.permissions())
                || wide.permissions() == narrow.permissions()
            {
                continue;
            }
            pairs += 1;
            for both in [[wide, narrow], [narrow, wide]] {
                let grants = both.map(|role| grant(*role, At::Organisation));
                let asker = asking(person(2), grants.to_vec());

                let told = widest(&asker, &in_acme(Target::Board(open("main"))));

                assert_eq!(told, Some(*wide), "{both:?}");
            }
        }
    }
    assert_eq!(pairs, 16);
}
