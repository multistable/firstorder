// SPDX-License-Identifier: Apache-2.0
//! The lines about an organisation, told in a unit that their caller opened: each names no card, and is the act of whoever it was told as.

use std::num::NonZeroU16;

use firstorder_board_application::{
    Fed, Followed, OrganisationLine, begin, finish, follow, tell_of_organisation,
};
use wire::Open;
use wire::access::{Caller, Role, Surface};
use wire::board::{ActorId, Via};
use wire::flow::{OrgPaused, OrgResumed};
use wire::log::{Entry, Event};

use crate::given::{judging, kept};

/// A line about the organisation is written as its caller's act, on no card, through the store run as the callers' database role, and answered by its number; one whose unit is dropped is not kept.
///
/// Scenario: on a log with no line, a unit tells that the organisation was paused, by a person on the page and for a reason, and finishes; a second tells that it was resumed, by another person at the command line and for no reason, and finishes; and a third tells the pause again, and is dropped.
///
/// Expected behavior:
/// - the log holds two lines: `org.paused` with its reason, by the first person through the page, and `org.resumed` with none, by the second through the command line, each under the policy's number, on no card and with no cause;
/// - each call that was kept answered its line's number, 1 and 2.
#[tokio::test]
async fn a_line_about_the_organisation_is_its_callers_act_on_no_card() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let judging = judging(&["main"]);
    let (first, second) = (ActorId::numbered(1), ActorId::numbered(2));
    let paused = OrgPaused {
        reason: Some("The checkout is failing.".to_owned()),
    };
    let resumed = OrgResumed { reason: None };
    let pausing = OrganisationLine::Paused(paused.clone());
    let mut told = Vec::new();

    for (caller, line) in [
        (owner(first, Surface::Page), pausing.clone()),
        (
            owner(second, Surface::CommandLine),
            OrganisationLine::Resumed(resumed.clone()),
        ),
    ] {
        let unit = begin(&store).await.unwrap();
        let telling = tell_of_organisation(&store, unit, &judging, &caller, line);
        let (unit, seq) = telling.await.unwrap();
        finish(&store, unit).await.unwrap();
        told.push(seq.get().get());
    }
    let unit = begin(&store).await.unwrap();
    let again = owner(first, Surface::Page);
    let dropped = tell_of_organisation(&store, unit, &judging, &again, pausing).await;
    drop(dropped.unwrap());
    let log = lines(follow(&store, None, NonZeroU16::MAX).await.unwrap());
    empty.remove().await.unwrap();

    assert_eq!(told, [1, 2]);
    let wrote: Vec<_> = log
        .iter()
        .map(|entry| (&entry.event, entry.actor, &entry.via, entry.policy))
        .collect();
    let (paused, resumed) = (Event::OrgPaused(paused), Event::OrgResumed(resumed));
    let (page, cli) = (Open::Known(Via::Page), Open::Known(Via::Cli));
    assert_eq!(
        wrote,
        [
            (&paused, first, &page, judging.policy),
            (&resumed, second, &cli, judging.policy),
        ]
    );
    assert!(
        log.iter()
            .all(|entry| (entry.spot, entry.cause) == (None, None)),
        "{log:?}"
    );
}

/// Returns `actor`, an owner, through `surface`.
const fn owner(actor: ActorId, surface: Surface) -> Caller {
    Caller::Person {
        actor,
        role: Role::Owner,
        surface,
    }
}

/// Returns the lines that `followed` holds, each of which this program reads.
fn lines(followed: Followed) -> Vec<Entry> {
    let read = followed.lines.into_iter().map(|line| match line {
        Fed::Line(entry) => *entry,
        Fed::Newer {
            seq: _,
            card: _,
            kind,
            v: _,
        }
        | Fed::Unread {
            seq: _,
            card: _,
            kind,
        } => panic!("a line of the kind `{kind}` does not read"),
    });
    read.collect()
}
