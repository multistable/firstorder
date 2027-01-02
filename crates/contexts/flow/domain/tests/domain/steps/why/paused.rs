// SPDX-License-Identifier: Apache-2.0
//! What is told of a card while its organisation is paused: that it is, where the pause keeps its next turn back, and else what is so of the card anywhere.

use wire::access::Kind;
use wire::board::{ConsultId, Role, Via};
use wire::flow::{Ending, Loss, Since, StateCode, WaitsOn};

use super::{Card, NOW, answer_held, building, going, heard, line, new, offered, over, took};
use crate::fixtures::{declined, lost, passed, sample};

/// Returns `card` in an organisation that was paused since `since`.
fn paused_since(mut card: Card, since: Since) -> Card {
    card.situation.organisation_paused = since.line;
    card.unlogged.paused_since = Some(since);
    card
}

/// A pause of the organisation is told of a card whose next turn it keeps back, whatever turn that is and wherever it would go, since the later of the pause and of the card's own lines; a turn that runs has to stop by it, and of a card that owes no turn now nothing is told of it.
///
/// Scenario: an hour after noon, in an organisation that was paused 50 seconds after noon, by its line 9: a card that owes its first turn, where there is a pool and where there is none; one that was declined, looked at and dropped; and one whose consult waits for an investigation, for which the pool has no slot. A card that was commented on 60 seconds after noon, by its fourth line, in an organisation that was paused before that, by its line 2; and the same card five seconds after the comment, and where an attempt of its last turn is not known to be gone. A turn that is offered, one whose next attempt is to be, and one that is claimed, each in the first organisation. A card of its that a person took, and one that has nothing new. One whose build waits for an answer that is held, and the same card once an engineer passed the answer on, 60 seconds after noon, each in the organisation that was paused first of all.
///
/// Expected behavior:
/// - the first four are told that the organisation is paused, which waits on an admin, since the pause; and the one that was commented on, since the comment;
/// - its news gathers, or its last agent is not known to be gone, where that is so;
/// - each of the three turns has to stop, since the line that paused the organisation;
/// - the next two are told as anywhere: taken, and with nothing new;
/// - and so is the one whose answer is held, which owes no turn yet; once it was passed on, the organisation is paused, since then.
#[test]
fn a_pause_of_the_organisation_is_told_of_a_card_whose_turn_it_keeps_back() {
    let owes = || Card::new(new(), Role::Intake);
    let mut nowhere = owes();
    nowhere.unlogged.pool = None;
    let no = over(Kind::Investigate, Ending::Completed).person(40, sample("card.declined"));
    let mut told_no = Card::new(no, Role::Dropped);
    told_no.situation = declined(Role::Dropped);
    let mut consults = Card::new(over(Kind::Build, Ending::Completed), Role::Working);
    consults.situation.consult = Some(ConsultId::numbered(70));
    consults.unlogged.pool.as_mut().unwrap().slots.investigate = 0;
    let commented = |s| {
        let log = over(Kind::Investigate, Ending::Completed).person(s, sample("comment.added"));
        paused_since(Card::new(log, Role::Intake), line(15, 2))
    };
    let lost_one = building().by(Via::Engine, 50, lost(1, 1, Loss::Crashed));
    let at_work = Card::new(building(), Role::Working).keeping(heard(NOW - 10));
    let in_line = Card::new(going(Kind::Build), Role::WaitingToStart).keeping(offered());
    let stopping = [in_line, Card::new(lost_one, Role::Working), at_work];
    let others = [
        Card::new(took(new()), Role::Intake).taken(),
        Card::new(over(Kind::Build, Ending::Completed), Role::Working),
    ];
    let told = |card: &Card, now| {
        let why = card.why_at(now).unwrap();
        (why.state.code(), why.state.waits_on(), why.since)
    };
    let paused = |since| (StateCode::OrganisationPaused, Some(WaitsOn::Admin), since);
    let by_the_program = |code, since| (code, Some(WaitsOn::Program), since);

    for card in [owes(), nowhere, told_no, consults] {
        let card = card.in_a_paused_organisation();
        assert_eq!(told(&card, NOW), paused(line(50, 9)));
    }
    assert_eq!(told(&commented(60), NOW), paused(line(60, 4)));
    assert_eq!(
        told(&commented(60), 65),
        by_the_program(StateCode::Gathering, line(60, 4))
    );
    assert_eq!(
        told(&commented(60).keeping(heard(NOW - 10)), NOW),
        by_the_program(StateCode::LastNotGone, line(60, 4))
    );
    for card in stopping {
        let card = card.in_a_paused_organisation();
        assert_eq!(
            told(&card, NOW),
            by_the_program(StateCode::Stopping, line(50, 9))
        );
    }
    assert_eq!(
        others.map(|card| told(&card.in_a_paused_organisation(), NOW)),
        [
            (StateCode::Taken, Some(WaitsOn::Engineer), line(70, 2)),
            (StateCode::NothingNew, Some(WaitsOn::Anyone), line(30, 3)),
        ]
    );
    let held = paused_since(answer_held(Ending::Completed), line(15, 2));
    let mut goes_on = held.clone();
    goes_on.log = goes_on.log.person(60, passed());
    goes_on.situation.held_answers.clear();
    let waits = (StateCode::AnswerHeld, Some(WaitsOn::Engineer), line(50, 7));
    assert_eq!(told(&held, NOW), waits);
    assert_eq!(told(&goes_on, NOW), paused(line(60, 8)));
}
