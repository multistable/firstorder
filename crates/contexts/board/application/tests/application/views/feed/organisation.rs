// SPDX-License-Identifier: Apache-2.0
//! The feed of an organisation's own lines, which are about no card: who reads which of them.

use std::num::NonZeroU32;

use board_infrastructure::testing::{DatabaseRole, Empty};
use board_ports::Line;
use firstorder_board_application::Store as _;
use wire::Sample as _;
use wire::access::{
    GrantGiven, GrantRevoked, IdentityBound, IdentityUnbound, InstallationBound, OrgCreated, Role,
    TokenEnded,
};
use wire::board::{PolicyNumber, Via};
use wire::flow::{OrgPaused, OrgResumed};
use wire::log::Event;
use wire::policy::PolicyChanged;

use super::{ENGINEER, OTHER, REPORTER, WRITER, gone, listing, log, on_main, on_page, read, told};
use crate::given::first_owner;

/// The organisation's own lines are its administrators' to read, but its making, its pause and its resuming, which every member reads, and no guest.
///
/// Scenario: a log holds the making of the organisation, a grant given at the board `main`, its revocation, a change of the policy, a member's binding to an identity, their unbinding, the end of an engineer's own token, an installation that was bound, and the organisation's pause and its resuming, each with its reason, none on a card. The feed is read by the administrator; by an engineer; by a reporter; by a guest who is granted an engineer's role on `main`, the board that the grant names; and by a guest who is granted nothing.
///
/// Expected behavior:
/// - the administrator reads the ten lines whole;
/// - the engineer, whose token it was, and the reporter read the making, the pause and the resuming alone, each whole;
/// - neither guest reads any, and each is told that the log was read to its tenth line.
#[tokio::test]
async fn the_organisations_own_lines_are_its_administrators_but_its_making_and_its_pause() {
    // The board's own commands write no line of an organisation's making, so the store runs
    // here as the database role that may write any.
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    let store = empty.store();
    let given = GrantGiven::samples().remove(0);
    let revoked = GrantRevoked { grant: given.grant };
    let lines = [
        Event::OrgCreated(OrgCreated::samples().remove(0)),
        Event::GrantGiven(given),
        Event::GrantRevoked(revoked),
        Event::PolicyChanged(PolicyChanged::samples().remove(0)),
        Event::IdentityBound(IdentityBound::samples().remove(0)),
        Event::IdentityUnbound(IdentityUnbound::samples().remove(0)),
        Event::TokenEnded(TokenEnded {
            actor: Some(WRITER),
            ..TokenEnded::sample()
        }),
        Event::InstallationBound(InstallationBound::samples().remove(0)),
        Event::OrgPaused(OrgPaused::samples().remove(0)),
        Event::OrgResumed(OrgResumed::samples().remove(0)),
    ]
    .map(|event| Line {
        card: None,
        event,
        actor: WRITER,
        via: Via::Laptop,
        policy: PolicyNumber::new(NonZeroU32::MIN),
        cause: None,
    });
    let (unit, _) = store.now(store.begin().await.unwrap()).await.unwrap();
    let (unit, _) = store.append(unit, &lines).await.unwrap();
    store.finish(unit).await.unwrap();
    let judging = listing(&[WRITER]);
    let on_main = on_main();
    let mut pages = Vec::new();
    for caller in [
        on_page(first_owner(), Role::Owner),
        on_page(WRITER, Role::Engineer),
        on_page(REPORTER, Role::Reporter),
        on_page(OTHER, Role::Guest),
        on_page(ENGINEER, Role::Guest),
    ] {
        let page = read(&store, (&on_main, &judging), &caller, None, None);
        pages.push(page.await.unwrap());
    }
    let whole = log(&store).await;
    empty.remove().await.unwrap();

    assert_eq!(whole.len(), 10);
    assert_eq!(pages[0][..10], whole);
    for page in &pages[1..3] {
        assert_eq!((&page[..1], &page[1..3]), (&whole[..1], &whole[8..]));
        assert_eq!(told(page), (vec![1, 9, 10], "closed"));
    }
    for page in &pages[3..] {
        assert_eq!(told(page), (vec![], "closed"));
    }
    assert!(pages.iter().all(|page| gone(page) == Some(10)), "{pages:?}");
}
