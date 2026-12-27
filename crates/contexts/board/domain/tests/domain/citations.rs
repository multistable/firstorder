// SPDX-License-Identifier: Apache-2.0
//! A citation of a person's words, judged in its own order before the move that it allows.

use firstorder_board_domain::{
    Author, Cited, Withdrawers, citable, judge_citation, judge_waiver_citation,
};
use wire::Code;
use wire::access::Role as PersonRole;
use wire::board::Role;

use crate::fixtures::{ada, at, reporter, steward};

/// Returns words that an actor of the sort `by` wrote at noon of 19 December 2026, as the reporter where `by` is a reporter, else as the present engineer.
fn words(by: Author) -> Cited {
    let author = if by == Author::Person(PersonRole::Reporter) {
        reporter()
    } else {
        ada()
    };
    Cited {
        author,
        by,
        at: at("2026-12-19T12:00:00Z"),
    }
}

/// Only a move into waiting to start or dropped takes a citation.
///
/// Scenario: whether a move may cite is asked of every role.
///
/// Expected behavior:
/// - waiting to start and dropped may, and no other role.
#[test]
fn only_a_move_into_waiting_to_start_or_dropped_may_cite() {
    let citing: Vec<Role> = firstorder_board_domain::ROLES
        .into_iter()
        .filter(|role| citable(*role))
        .collect();

    assert_eq!(citing, [Role::WaitingToStart, Role::Dropped]);
}

/// A citation is refused in its own order: the move takes none, the words are not on the card, they are no person's, they came before the brief, and then they are not the author whom the move needs.
///
/// Scenario: citations are judged, on a card that the reporter reported and the steward owns, that fail one step each, and some that fail two, where the earlier step must win.
///
/// Expected behavior:
/// - a move into working is refused `not_citable`, even citing nothing;
/// - words not on the card are refused `not_on_card`;
/// - an agent's words are refused `not_a_person`, even before the brief;
/// - a person's words written at the brief or before are refused `before_brief`, even a reporter's for an acceptance;
/// - the reporter's words, or the steward's, for an acceptance are refused `not_an_engineer`, and an engineer's for a drop `not_the_reporter`;
/// - the words of a person whose role is engineer or owner accept, and the reporter's and the steward's drop.
#[test]
fn a_citation_is_refused_in_its_own_order() {
    let engineer = words(Author::Person(PersonRole::Engineer));
    let owner = words(Author::Person(PersonRole::Owner));
    let reporters = words(Author::Person(PersonRole::Reporter));
    let agents = words(Author::Agent);
    let after = Some(at("2026-12-19T11:00:00Z"));
    let at_noon = Some(at("2026-12-19T12:00:00Z"));
    let owners = Cited {
        author: steward(),
        ..reporters
    };
    let withdrawers = Withdrawers {
        reporter: reporter(),
        owner: steward(),
    };
    let judge =
        |to, cited: Option<&Cited>, brief_at| judge_citation(to, cited, &withdrawers, brief_at);

    assert_eq!(judge(Role::Working, None, None), Err(Code::NotCitable));
    assert_eq!(
        judge(Role::WaitingToStart, None, None),
        Err(Code::NotOnCard)
    );
    assert_eq!(
        judge(Role::WaitingToStart, Some(&agents), at_noon),
        Err(Code::NotAPerson)
    );
    assert_eq!(
        judge(Role::WaitingToStart, Some(&reporters), at_noon),
        Err(Code::BeforeBrief)
    );
    assert_eq!(
        judge(Role::WaitingToStart, Some(&reporters), after),
        Err(Code::NotAnEngineer)
    );
    assert_eq!(
        judge(Role::Dropped, Some(&engineer), after),
        Err(Code::NotTheReporter)
    );
    assert_eq!(judge(Role::WaitingToStart, Some(&engineer), after), Ok(()));
    assert_eq!(judge(Role::WaitingToStart, Some(&owner), None), Ok(()));
    assert_eq!(judge(Role::Dropped, Some(&reporters), after), Ok(()));
    assert_eq!(judge(Role::Dropped, Some(&owners), after), Ok(()));
    assert_eq!(
        judge(Role::WaitingToStart, Some(&owners), after),
        Err(Code::NotAnEngineer)
    );
}

/// A waiver's citation needs an engineer's words on the card, whenever they were written.
///
/// Scenario: a waiver cites nothing on the card, an extension's words, a reporter's and an engineer's.
///
/// Expected behavior:
/// - nothing on the card is refused `not_on_card`, the extension's words `not_a_person`, the reporter's `not_an_engineer`;
/// - the engineer's words allow it.
#[test]
fn a_waivers_citation_needs_an_engineers_words_on_the_card() {
    assert_eq!(judge_waiver_citation(None), Err(Code::NotOnCard));
    assert_eq!(
        judge_waiver_citation(Some(&words(Author::Extension))),
        Err(Code::NotAPerson)
    );
    assert_eq!(
        judge_waiver_citation(Some(&words(Author::Person(PersonRole::Reporter)))),
        Err(Code::NotAnEngineer)
    );
    assert_eq!(
        judge_waiver_citation(Some(&words(Author::Person(PersonRole::Engineer)))),
        Ok(())
    );
}
