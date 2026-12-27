// SPDX-License-Identifier: Apache-2.0
//! The three tables of moves: an agent's, a person's and the platform's own, against the board's page.

#[cfg(test)]
mod offer;
mod past_the_gate;
mod signoff;

use firstorder_board_domain::{
    AgentFacts, Attempt, Author, Citing, Gate, Held, PLATFORM_MOVES, ROLES, Withdrawers,
    agent_choices, decide_platform, judge_agent_move, judge_person_move, judge_platform_move,
};
use serde_json::json;
use wire::access::Role as PersonRole;
use wire::board::{CheckState, Grounds, Holder, PlatformCommand, Role, Why};
use wire::log::Event;
use wire::{Code, Open, Time};

use crate::fixtures::{ada, at, bug, code_of, given, id, now, platform_decided, reporter, steward};

/// The agent's table as the page states it: each row's role left, role entered, and the gate that it is for, where it is for one.
const ROWS: [(Role, Role, Option<Gate>); 11] = [
    (Role::Intake, Role::WaitingForYes, Some(Gate::Gated)),
    (Role::Intake, Role::Working, Some(Gate::Ungated)),
    (Role::WaitingToStart, Role::Working, None),
    (Role::Working, Role::NeedsPerson, None),
    (Role::NeedsPerson, Role::Working, None),
    (Role::AwaitingSignoff, Role::Working, None),
    (Role::Working, Role::Landing, Some(Gate::Gated)),
    (Role::Landing, Role::Working, None),
    (Role::Done, Role::Working, None),
    (Role::Working, Role::Done, Some(Gate::Ungated)),
    (Role::NeedsPerson, Role::Done, Some(Gate::Ungated)),
];

/// The three gates.
const GATES: [Gate; 3] = [Gate::Gated, Gate::Ungated, Gate::Untyped];

/// Returns who may withdraw the card of these tests: the reporter, and the steward, who owns it.
fn withdrawers() -> Withdrawers {
    Withdrawers {
        reporter: reporter(),
        owner: steward(),
    }
}

/// Returns the facts of a card of `gate` that meets every row's condition: briefed, no sign-off open, closed a day ago, on a turn that runs and a card that the program holds.
fn met(gate: Gate) -> AgentFacts {
    AgentFacts {
        gate,
        attempt: Attempt::Live,
        holder: Open::Known(Holder::Program),
        brief: std::num::NonZeroU32::new(1),
        signoff: None,
        closed_at: Some(at("2026-12-18T12:00:00Z")),
        cited: None,
        withdrawers: withdrawers(),
        reopen_within_days: 14,
    }
}

/// Returns the name of a role as the published language writes it.
fn written(role: Role) -> String {
    json!(role).as_str().unwrap().to_owned()
}

/// Returns the name of a gate as the golden file writes it.
const fn gate_word(gate: Gate) -> &'static str {
    match gate {
        Gate::Gated => "gated",
        Gate::Ungated => "ungated",
        Gate::Untyped => "untyped",
    }
}

/// Each row of the agent's table opens its move to a turn, by the turn's own right.
///
/// Scenario: each of the eleven rows that the page states is asked of a card of the row's gate, or of every gate where the row is for all, with each condition met.
///
/// Expected behavior:
/// - each is allowed, on the turn's own grounds.
#[test]
fn each_row_of_the_agents_table_opens_its_move_to_a_turn() {
    for (from, to, only) in ROWS {
        for gate in GATES
            .into_iter()
            .filter(|gate| only.is_none_or(|only| only == *gate))
        {
            let verdict = judge_agent_move(from, to, &met(gate), now());

            assert_eq!(verdict, Ok(Grounds::Own), "{from:?} → {to:?}, {gate:?}");
        }
    }
}

/// Every move between two roles is judged as the golden file says: allowed where a row opens it, and else refused for the board's reason.
///
/// Scenario: every move from one role into another is asked, for a card of each gate that meets every row's condition, and written as the file writes a line.
///
/// Expected behavior:
/// - the lines are those of `agent-moves.txt`, in its order: 216 of them.
#[test]
fn every_move_of_an_agent_is_judged_as_the_golden_file_says() {
    let golden: Vec<&str> = include_str!("agent-moves.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect();
    let mut judged = Vec::new();
    for gate in GATES {
        for from in ROLES {
            for (to, verdict) in agent_choices(from, &met(gate), now()) {
                let verdict = match verdict {
                    Ok(_) => "allowed".to_owned(),
                    Err(code) => json!(code).as_str().unwrap().to_owned(),
                };
                judged.push(format!(
                    "{} {} {} {verdict}",
                    gate_word(gate),
                    written(from),
                    written(to)
                ));
            }
        }
    }

    assert_eq!(golden.len(), 216);
    assert_eq!(judged, golden);
}

/// A turn whose attempt ended is refused `not_live` before any other reason, and then a card that a person holds is refused `taken`.
///
/// Scenario: every move of every gate is asked by an ended attempt on a card that a person holds, then by a live one on that card.
///
/// Expected behavior:
/// - the ended attempt is refused `not_live`, every time;
/// - the live one is refused `taken`, every time.
#[test]
fn an_ended_attempt_is_refused_first_and_a_held_card_next() {
    for gate in GATES {
        for from in ROLES {
            for to in ROLES.into_iter().filter(|to| *to != from) {
                let held = AgentFacts {
                    holder: Open::Known(Holder::Person { actor: ada() }),
                    ..met(gate)
                };
                let ended = AgentFacts {
                    attempt: Attempt::Ended,
                    ..held.clone()
                };

                assert_eq!(
                    judge_agent_move(from, to, &ended, now()),
                    Err(Code::NotLive)
                );
                assert_eq!(judge_agent_move(from, to, &held, now()), Err(Code::Taken));
            }
        }
    }
}

/// A row whose condition does not hold refuses its move with the condition's code.
///
/// Scenario: a gated card with no brief is moved from intake to waiting for a yes; one whose check `signoff` stands in each state, and in one that a newer program wrote, is moved from working to landing; one closed exactly 14 days ago, and one closed a second longer, is moved from done to working.
///
/// Expected behavior:
/// - the card with no brief is refused `no_brief`;
/// - a sign-off pending, failed or rejected, or in the newer program's state, refuses `person_signoff`, and one passed, waived or not needed allows the move;
/// - the card closed 14 days ago is allowed, and the one closed a second longer is refused `reopen_window`.
#[test]
fn a_rows_condition_that_does_not_hold_refuses_its_move() {
    let briefless = AgentFacts {
        brief: None,
        ..met(Gate::Gated)
    };
    let closed = |time: Time| AgentFacts {
        closed_at: Some(time),
        ..met(Gate::Gated)
    };
    let open = [
        Open::Known(CheckState::Pending),
        Open::Known(CheckState::Failed),
        Open::Known(CheckState::Rejected),
        Open::Unknown(json!("held_for_audit")),
    ];
    let settled = [
        CheckState::Passed,
        CheckState::Waived,
        CheckState::NotNeeded,
    ]
    .map(Open::Known);
    let signoff = |state| AgentFacts {
        signoff: Some(state),
        ..met(Gate::Gated)
    };

    assert_eq!(
        judge_agent_move(Role::Intake, Role::WaitingForYes, &briefless, now()),
        Err(Code::NoBrief)
    );
    for state in open {
        assert_eq!(
            judge_agent_move(Role::Working, Role::Landing, &signoff(state.clone()), now()),
            Err(Code::PersonSignoff),
            "{state:?}"
        );
    }
    for state in settled {
        assert_eq!(
            judge_agent_move(Role::Working, Role::Landing, &signoff(state.clone()), now()),
            Ok(Grounds::Own),
            "{state:?}"
        );
    }
    assert_eq!(
        judge_agent_move(
            Role::Done,
            Role::Working,
            &closed(at("2026-12-05T12:00:00Z")),
            now()
        ),
        Ok(Grounds::Own)
    );
    assert_eq!(
        judge_agent_move(
            Role::Done,
            Role::Working,
            &closed(at("2026-12-05T11:59:59Z")),
            now()
        ),
        Err(Code::ReopenWindow)
    );
}

/// A cited comment lets a turn accept a card on the words of a person whose role is engineer or owner, or drop it on those of its reporter or of who owns it, and only from a role that waits for a yes.
///
/// Scenario: a card in intake that the reporter reported and the steward owns is moved into waiting to start citing the comment of an engineer, of a person whose role is owner, of the reporter, of the steward, whose role is reporter, and of an agent; into dropped citing the reporter's, the steward's, an engineer's, and an agent's that the reporter's id wrote; and a card that is working is moved into waiting to start citing an engineer's.
///
/// Expected behavior:
/// - the words of the engineer and of the person whose role is owner accept it, on the cited grounds, and the reporter's, the steward's and the agent's do not: `person_acceptance`;
/// - the reporter's and the steward's words drop it, on the cited grounds, and the engineer's and the agent's do not: `person_column`;
/// - the working card is refused `person_acceptance`.
#[test]
fn cited_words_allow_a_turn_to_accept_or_drop_a_card_that_waits_for_a_yes() {
    let comment = id(9);
    let citing = |author, by| AgentFacts {
        cited: Some(Citing {
            comment,
            author,
            by,
        }),
        ..met(Gate::Gated)
    };
    let judge = |from, to, author, by| judge_agent_move(from, to, &citing(author, by), now());
    let engineer = Author::Person(PersonRole::Engineer);
    let owner = Author::Person(PersonRole::Owner);
    let reporters = Author::Person(PersonRole::Reporter);
    let cited = Ok(Grounds::Cited(comment));

    assert_eq!(
        judge(Role::Intake, Role::WaitingToStart, ada(), engineer),
        cited
    );
    assert_eq!(
        judge(Role::Intake, Role::WaitingToStart, id(5), owner),
        cited
    );
    assert_eq!(
        judge(Role::Intake, Role::WaitingToStart, reporter(), reporters),
        Err(Code::PersonAcceptance)
    );
    assert_eq!(
        judge(Role::Intake, Role::WaitingToStart, steward(), reporters),
        Err(Code::PersonAcceptance)
    );
    assert_eq!(
        judge(Role::Intake, Role::Dropped, steward(), reporters),
        cited
    );
    assert_eq!(
        judge(Role::Intake, Role::WaitingToStart, ada(), Author::Agent),
        Err(Code::PersonAcceptance)
    );
    assert_eq!(
        judge(Role::Intake, Role::Dropped, reporter(), reporters),
        cited
    );
    assert_eq!(
        judge(Role::Intake, Role::Dropped, ada(), engineer),
        Err(Code::PersonColumn)
    );
    assert_eq!(
        judge(Role::Intake, Role::Dropped, reporter(), Author::Agent),
        Err(Code::PersonColumn)
    );
    assert_eq!(
        judge(Role::Working, Role::WaitingToStart, ada(), engineer),
        Err(Code::PersonAcceptance)
    );
}

/// An engineer moves a card anywhere, and a reporter only drops their own, as does a person who owns it.
///
/// Scenario: an engineer moves a card from intake into every other role and into intake again; the card's reporter, and its owner, whose role is reporter, each move it into working and into dropped; a guest who neither reported nor owns it moves it into dropped.
///
/// Expected behavior:
/// - every move of the engineer's is allowed, and the move into the role that the card is in is refused `no_such_move`;
/// - the reporter and the owner are each refused `not_yours` into working and allowed into dropped;
/// - the guest is refused `not_yours`.
#[test]
fn an_engineer_moves_a_card_anywhere_and_a_reporter_only_drops_their_own() {
    for to in ROLES.into_iter().filter(|to| *to != Role::Intake) {
        assert_eq!(
            judge_person_move(
                Role::Intake,
                to,
                PersonRole::Engineer,
                &ada(),
                &withdrawers()
            ),
            Ok(()),
            "{to:?}"
        );
    }
    let owners = |to| {
        judge_person_move(
            Role::Intake,
            to,
            PersonRole::Reporter,
            &steward(),
            &withdrawers(),
        )
    };
    assert_eq!(owners(Role::Working), Err(Code::NotYours));
    assert_eq!(owners(Role::Dropped), Ok(()));

    assert_eq!(
        judge_person_move(
            Role::Intake,
            Role::Intake,
            PersonRole::Engineer,
            &ada(),
            &withdrawers()
        ),
        Err(Code::NoSuchMove)
    );
    assert_eq!(
        judge_person_move(
            Role::Intake,
            Role::Working,
            PersonRole::Reporter,
            &reporter(),
            &withdrawers()
        ),
        Err(Code::NotYours)
    );
    assert_eq!(
        judge_person_move(
            Role::Intake,
            Role::Dropped,
            PersonRole::Reporter,
            &reporter(),
            &withdrawers()
        ),
        Ok(())
    );
    assert_eq!(
        judge_person_move(
            Role::Intake,
            Role::Dropped,
            PersonRole::Guest,
            &id(4),
            &withdrawers()
        ),
        Err(Code::NotYours)
    );
}

/// The platform's table names each of its codes, and opens a move for a card that a person holds only by its pull requests.
///
/// Scenario: the table's codes are gathered; the platform moves a card from waiting to start into working for `begun` and for `pull_opened`, from landing into done for `all_merged` and from working into done for `last_merged`, each while the program holds it and while a person does; and from working into needs a person for `answered`.
///
/// Expected behavior:
/// - the codes are the 16 of `why`, each in some row;
/// - `begun` is allowed while the program holds the card, and refused `taken` while a person does;
/// - `pull_opened` is allowed while a person holds the card, and refused `no_such_move` while the program does;
/// - `all_merged` is allowed while the program holds the card, and refused `taken` while a person does;
/// - `last_merged` is allowed while a person holds the card, and refused `no_such_move` while the program does;
/// - `answered` into needs a person is refused `no_such_move`.
#[test]
fn the_platforms_table_names_each_code_and_moves_a_held_card_only_by_its_pulls() {
    let every = [
        Why::Accepted,
        Why::Declined,
        Why::Duplicate,
        Why::Withdrawn,
        Why::Begun,
        Why::SignoffNeeded,
        Why::SignedOff,
        Why::ChangesAsked,
        Why::SignoffVoided,
        Why::BuildOwed,
        Why::HandedOn,
        Why::Answered,
        Why::AllMerged,
        Why::Reverted,
        Why::PullOpened,
        Why::LastMerged,
    ];
    let named: Vec<Why> = PLATFORM_MOVES
        .iter()
        .flat_map(|row| row.why.iter().copied())
        .collect();
    let judge = |to, why, held| judge_platform_move(Role::WaitingToStart, to, why, held);
    let merged = |from, why| {
        [Held::ByTheProgram, Held::ByAPerson]
            .map(|held| judge_platform_move(from, Role::Done, why, held))
    };

    for why in every {
        assert!(named.contains(&why), "{why:?}");
    }
    assert_eq!(named.len(), 16);
    assert_eq!(judge(Role::Working, Why::Begun, Held::ByTheProgram), Ok(()));
    assert_eq!(
        judge(Role::Working, Why::Begun, Held::ByAPerson),
        Err(Code::Taken)
    );
    assert_eq!(
        judge(Role::Working, Why::PullOpened, Held::ByAPerson),
        Ok(())
    );
    assert_eq!(
        judge(Role::Working, Why::PullOpened, Held::ByTheProgram),
        Err(Code::NoSuchMove)
    );
    assert_eq!(
        merged(Role::Landing, Why::AllMerged),
        [Ok(()), Err(Code::Taken)]
    );
    assert_eq!(
        merged(Role::Working, Why::LastMerged),
        [Err(Code::NoSuchMove), Ok(())]
    );
    assert_eq!(
        judge_platform_move(
            Role::Working,
            Role::NeedsPerson,
            Why::Answered,
            Held::ByTheProgram
        ),
        Err(Code::NoSuchMove)
    );
}

/// The platform's refused move names the code that its table has no row for, by its published name, since the table opens a move by its code: the same table moves the same card into the same role for another.
///
/// Scenario: the platform moves the reporter's bug, in intake, into dropped, for `begun`, for `signed_off` and for `withdrawn`.
///
/// Expected behavior:
/// - for `begun`, it is refused `no_such_move`: "The mover's table opens no move of this card from intake into dropped for `begun`.";
/// - for `signed_off`, it is refused `no_such_move`: "The mover's table opens no move of this card from intake into dropped for `signed_off`.";
/// - for `withdrawn`, it writes `card.moved`.
#[test]
fn the_platforms_refused_move_names_the_code_that_its_table_has_no_row_for() {
    let (card, _) = bug();
    let move_for = |why| PlatformCommand::Move {
        to: Role::Dropped,
        why,
    };

    let refused = |why| {
        decide_platform(&card, &move_for(why), &given())
            .map(|_| ())
            .map_err(|refused| (code_of(&refused), refused.to_string()))
    };
    let begun = refused(Why::Begun);
    let signed_off = refused(Why::SignedOff);
    let withdrawn = platform_decided(&card, Role::Dropped, Why::Withdrawn)
        .map(|(events, _)| events.iter().map(Event::kind).collect::<Vec<_>>());

    assert_eq!(
        begun,
        Err((
            Code::NoSuchMove,
            "The mover's table opens no move of this card from intake into dropped for `begun`."
                .to_owned()
        ))
    );
    assert_eq!(
        signed_off,
        Err((
            Code::NoSuchMove,
            "The mover's table opens no move of this card from intake into dropped for `signed_off`."
                .to_owned()
        ))
    );
    assert_eq!(withdrawn, Ok(vec!["card.moved"]));
}
