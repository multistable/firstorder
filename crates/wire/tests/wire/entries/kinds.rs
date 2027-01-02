// SPDX-License-Identifier: Apache-2.0
//! The program's list of the log's kinds against the cases of an event.

use std::num::NonZeroU16;

use firstorder_wire::Sample;
use firstorder_wire::log::Event;

/// The program's list of kinds names each case of an event once, with the kind and the `v` that the case gives, and nothing else.
///
/// Scenario: each sample event is placed by a match over every case of an event, and asked its kind and its `v`.
///
/// Expected behavior:
/// - the samples hold every case;
/// - the list holds, at each case's place, that case's kind and `v`, and is as long as the cases are many.
#[test]
fn the_list_of_kinds_names_each_case_once_and_nothing_else() {
    let mut given: Vec<(usize, (&str, NonZeroU16))> = Event::samples()
        .iter()
        .map(|event| (placed(event), (event.kind(), event.v())))
        .collect();
    given.sort_unstable_by_key(|(place, _)| *place);
    given.dedup();
    let places: Vec<usize> = given.iter().map(|(place, _)| *place).collect();
    let named: Vec<(&str, NonZeroU16)> = given.into_iter().map(|(_, kind)| kind).collect();

    assert_eq!(places, (0..Event::KINDS.len()).collect::<Vec<_>>());
    assert_eq!(named, Event::KINDS);
}

/// Returns the place of `event`'s case among the cases, in the order of the kinds: a new case has no place until it is given one.
const fn placed(event: &Event) -> usize {
    match event {
        Event::CardCreated(_) => 0,
        Event::CardEdited(_) => 1,
        Event::CardMoved(_) => 2,
        Event::CardAccepted(_) => 3,
        Event::CardDeclined(_) => 4,
        Event::CardClosed(_) => 5,
        Event::CardReopened(_) => 6,
        Event::CardSplit(_) => 7,
        Event::CardTaken(_) => 8,
        Event::CardHandedBack(_) => 9,
        Event::CardAssigned(_) => 10,
        Event::CommentAdded(_) => 11,
        Event::CommentEdited(_) => 12,
        Event::CommentWithdrawn(_) => 13,
        Event::NoteAdded(_) => 14,
        Event::TagAdded(_) => 15,
        Event::TagRemoved(_) => 16,
        Event::LinkAdded(_) => 17,
        Event::LinkRemoved(_) => 18,
        Event::FileAttached(_) => 19,
        Event::AskPut(_) => 20,
        Event::AskShown(_) => 21,
        Event::AskAnswered(_) => 22,
        Event::AskWithdrawn(_) => 23,
        Event::CheckSet(_) => 24,
        Event::CheckWaived(_) => 25,
        Event::TurnStarted(_) => 26,
        Event::AttemptLost(_) => 27,
        Event::TurnStopping(_) => 28,
        Event::TurnEnded(_) => 29,
        Event::CardHandedOn(_) => 30,
        Event::PullOpened(_) => 31,
        Event::PullMerged(_) => 32,
        Event::PullClosed(_) => 33,
        Event::AttemptClaimed(_) => 34,
        Event::AttemptStarted(_) => 35,
        Event::GrantGiven(_) => 36,
        Event::GrantRevoked(_) => 37,
        Event::CardOwnerSet(_) => 38,
        Event::OrgCreated(_) => 39,
        Event::PolicyChanged(_) => 40,
        Event::IdentityBound(_) => 41,
        Event::IdentityUnbound(_) => 42,
        Event::EffectFailed(_) => 43,
        Event::ProofGiven(_) => 44,
        Event::TokenEnded(_) => 45,
        Event::ConsultAsked(_) => 46,
        Event::ConsultUnanswered(_) => 47,
        Event::InstallationBound(_) => 48,
        Event::OrgPaused(_) => 49,
        Event::OrgResumed(_) => 50,
        Event::HandoverGiven(_) => 51,
    }
}
