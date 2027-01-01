// SPDX-License-Identifier: Apache-2.0
//! The platform's moves that a held card's pulls call for, from the roles from which the board's table opens them, and the one move owed under each of law 10's two holders.

use firstorder_flow_domain::{Begin, Situation, Step};
use serde_json::json;
use wire::Open;
use wire::access::Kind;
use wire::board::{Grounds, Holder, Role, Why};
use wire::flow::Occasion;

use super::{Case, investigated, linked, moving, no, second, yes};
use crate::fixtures::{
    Log, at, duplicate, into, moved, next_step, person, platform, pull, sample, session, situation,
    turn, unlinked,
};

/// A line (of the log) takes the place of a move owed by a line of its own kind alone: the move that a yes, a no or a duplicate link calls for, and the move that a pull's opening calls for, are each kept until the card next moves, closes or opens again, and a last merge's through a move into awaiting sign-off or landing too.
///
/// Scenario: an investigated card in waiting for a yes is accepted, or declined, and then the engine finds the pull of link 1 open; a card in intake that no turn worked is linked as a duplicate by link 2, and then the pull of link 1 is found open; each while the program holds the card, and while no one does. Last, the pull of link 1 is found open on a card in intake that a person holds, and the person then accepts the card. Each is asked its step a minute after noon.
///
/// Expected behavior:
/// - the accepted cards move into waiting to start, for `accepted`; the declined ones into dropped, for `declined`; the linked ones into dropped, for `duplicate`: the pull's opening took the place of none of theirs;
/// - the card that a person holds moves into working, for `pull_opened`: the yes took no place of the opening's.
#[test]
fn a_line_takes_the_place_of_an_owed_move_of_its_own_kind_alone() {
    let opened = || pull("pull.opened", 1);
    let after_a_yes = investigated()
        .person(0, sample("card.accepted"))
        .program(opened());
    let after_a_no = investigated()
        .person(0, sample("card.declined"))
        .program(opened());
    let after_a_link = Log::default().person(0, duplicate(2)).program(opened());
    let no_one = |card: Situation| Situation {
        holder: Open::Known(Holder::NoOne),
        ..card
    };
    let yes_move = moving(Role::WaitingToStart, Why::Accepted);
    let no_move = moving(Role::Dropped, Why::Declined);
    let link_move = moving(Role::Dropped, Why::Duplicate);
    let cases: [Case; 7] = [
        (
            "a yes, then an opening, the program holding it",
            after_a_yes.clone(),
            yes(Role::WaitingForYes),
            yes_move,
        ),
        (
            "a yes, then an opening, no one holding it",
            after_a_yes,
            no_one(yes(Role::WaitingForYes)),
            yes_move,
        ),
        (
            "a no, then an opening, the program holding it",
            after_a_no.clone(),
            no(Role::WaitingForYes),
            no_move,
        ),
        (
            "a no, then an opening, no one holding it",
            after_a_no,
            no_one(no(Role::WaitingForYes)),
            no_move,
        ),
        (
            "a duplicate link, then an opening, the program holding it",
            after_a_link.clone(),
            linked(Role::Intake),
            link_move,
        ),
        (
            "a duplicate link, then an opening, no one holding it",
            after_a_link,
            no_one(linked(Role::Intake)),
            link_move,
        ),
        (
            "an opening, then a yes, a person holding it",
            Log::default()
                .program(opened())
                .person(0, sample("card.accepted")),
            taken(Role::Intake),
            moving(Role::Working, Why::PullOpened),
        ),
    ];

    for (name, log, card, expected) in cases {
        assert_eq!(next_step(&log.run(), &card, at(60)), expected, "{name}");
    }
}

/// A card that a person holds moves into working, for `pull_opened`, once a pull of it opens before its work begins, and into done, for `last_merged`, once a merge leaves none of its pulls open, each from the roles from which the board's table of the platform's moves opens it; each follows its line (of the log) once.
///
/// Scenario: on a card that a person holds, in each role of the closed set and in a role that the program does not know, the engine finds the pull of link 1 open, and, on another card, finds it open and then merged. On a card in intake, the pull is found open while the program holds the card, or no one does; it is found open, the platform moves the card into working, and the person moves it back into waiting to start; on a held card in waiting to start, it is found open and merged, and then the pull of link 2 is found open; the pulls of links 1 and 2 are found open, and then the first merged; it is found open, and then closed. The pull is found merged with none found open before; a card that the platform moved into done for the merge is opened again by a person; a card whose pull was found open is closed, the pull is found merged, and a person opens the card again; and an investigated card that the program holds, in working, has its pull opened and merged. Last, a held card in working whose pull of link 2 was found open has the pull of link 1 found merged: with link 2's pull still open; closed, or its link removed, before the merge; or closed after it. Each is asked its step a minute after noon.
///
/// Expected behavior:
/// - after the opening, the held card moves into working, for `pull_opened`, from intake, waiting for a yes and waiting to start alone; after the merge, it moves into done, for `last_merged`, from each open role; in every other role it waits for no time where the role is open or not known, and is retired where it is closed;
/// - in intake, the card that the program holds begins its investigation's first turn, as turn 1 in session 1, and the one that no one holds waits: neither moves;
/// - the card moved and moved back waits: the move followed its line (of the log) once;
/// - the opening after a merge takes the merge's place, and the card moves into working; so does the card whose first pull merged while the second stood open, and the one whose pull closed after it opened: neither line calls for a move, so neither takes the opening's place;
/// - after the merge, the held card moves into done where the other pull closed or its link was removed before the merge, and where no pull was found open before;
/// - with the other pull open at the merge, and with the other pull closed only after the merge, the card waits: no merge left it with no pull open;
/// - each card opened again waits: its opening again owes the merge's move no more; the card that the program holds begins a build's first session, as turn 2 in session 2: neither moves.
#[test]
fn a_held_card_moves_with_its_pull_requests() {
    for (name, log, card, expected) in in_every_role() {
        assert_eq!(next_step(&log.run(), &card, at(60)), expected, "{name}");
    }
    let cases = openings().into_iter().chain(merges()).chain(second_pulls());
    for (name, log, card, expected) in cases {
        assert_eq!(next_step(&log.run(), &card, at(60)), expected, "{name}");
    }
}

/// Returns the log of a card on which the engine found the pull of link 1 open.
fn opened() -> Log {
    Log::default().program(pull("pull.opened", 1))
}

/// Which of the platform's moves for a person's pulls the board offers on a card that a person holds in one role of the closed set, and the role that the list gives after it.
struct Row {
    /// Whether a pull's opening moves the card out of the role, for `pull_opened`.
    opens: bool,
    /// Whether the last merge moves the card out of the role, for `last_merged`: whether the role is open.
    merges: bool,
    /// The role after it in the list, none after the last.
    next: Option<Role>,
}

/// Returns the row of `role`. The match names every role of the closed set, so a role added to the set stops the build until it is given a row and a place in the list.
const fn row(role: Role) -> Row {
    match role {
        Role::Intake => Row {
            opens: true,
            merges: true,
            next: Some(Role::WaitingForYes),
        },
        Role::WaitingForYes => Row {
            opens: true,
            merges: true,
            next: Some(Role::WaitingToStart),
        },
        Role::WaitingToStart => Row {
            opens: true,
            merges: true,
            next: Some(Role::Working),
        },
        Role::Working => Row {
            opens: false,
            merges: true,
            next: Some(Role::NeedsPerson),
        },
        Role::NeedsPerson => Row {
            opens: false,
            merges: true,
            next: Some(Role::AwaitingSignoff),
        },
        Role::AwaitingSignoff => Row {
            opens: false,
            merges: true,
            next: Some(Role::Landing),
        },
        Role::Landing => Row {
            opens: false,
            merges: true,
            next: Some(Role::Done),
        },
        Role::Done => Row {
            opens: false,
            merges: false,
            next: Some(Role::Dropped),
        },
        Role::Dropped => Row {
            opens: false,
            merges: false,
            next: None,
        },
    }
}

/// The published contract of the log's events, whose `Role` names every role of the closed set: what the walk of [`row`]'s list is held to.
const EVENTS: &str = include_str!("../../../../../../../contracts/events.json");

/// Returns the cases of a pull found open, and of one found open and then merged, on a card that a person holds, in each role of the list that [`row`] gives, from intake on, and in a role that the program does not know, each with its name. The list's walk passes each role that the published contract names, once, so that a role left out of the walk fails here.
fn in_every_role() -> Vec<(String, Log, Situation, Step)> {
    let merged = opened().program(pull("pull.merged", 1));
    let waits = Step::Wait { until: None };
    let mut cases = Vec::new();
    let mut walked = Vec::new();
    let mut next = Some(Role::Intake);
    while let Some(role) = next {
        walked.push(serde_json::to_value(role).unwrap());
        let Row {
            opens,
            merges,
            next: after,
        } = row(role);
        let stays = if merges { waits } else { Step::Retire };
        cases.push((
            format!("opened, in {role:?}"),
            opened(),
            taken(role),
            if opens {
                moving(Role::Working, Why::PullOpened)
            } else {
                stays
            },
        ));
        cases.push((
            format!("merged, in {role:?}"),
            merged.clone(),
            taken(role),
            if merges {
                moving(Role::Done, Why::LastMerged)
            } else {
                stays
            },
        ));
        next = after;
    }
    let contract: serde_json::Value = serde_json::from_str(EVENTS).unwrap();
    let named: Vec<serde_json::Value> = contract["$defs"]["Role"]["x-known-values"]
        .as_object()
        .unwrap()
        .keys()
        .map(|name| json!(name))
        .collect();
    walked.sort_by_key(ToString::to_string);
    let mut named = named;
    named.sort_by_key(ToString::to_string);
    assert_eq!(walked, named, "the roles that the walk passes");
    let unknown = Situation {
        role: Open::Unknown(json!("newer")),
        offered: Vec::new(),
        ..taken(Role::Working)
    };
    cases.push((
        "opened, in a role that the program does not know".to_owned(),
        opened(),
        unknown.clone(),
        waits,
    ));
    cases.push((
        "merged, in a role that the program does not know".to_owned(),
        merged,
        unknown,
        waits,
    ));
    cases
}

/// Returns the cases of a pull found open, besides the roles: on a card in intake that the program holds, or that no one holds; moved into working by the platform, then back by the person; on a held card in waiting to start, opened after a merge that left no pull open; opened twice, the first then merged; and opened, then closed.
fn openings() -> [Case; 6] {
    let starts = moving(Role::Working, Why::PullOpened);
    let waits = Step::Wait { until: None };
    [
        (
            "opened, the program holding it",
            opened(),
            situation(Role::Intake),
            Step::Begin(Begin {
                turn: turn(1),
                session: session(1),
                kind: Kind::Investigate,
                occasion: Occasion::First,
            }),
        ),
        (
            "opened, no one holding it",
            opened(),
            Situation {
                holder: Open::Known(Holder::NoOne),
                ..situation(Role::Intake)
            },
            waits,
        ),
        (
            "opened, moved, and moved back",
            opened()
                .program(platform(Role::Intake, Role::Working, Why::PullOpened))
                .person(0, moved(Role::Working, Role::WaitingToStart, Grounds::Own)),
            taken(Role::WaitingToStart),
            waits,
        ),
        (
            "merged, then another opened",
            opened()
                .program(pull("pull.merged", 1))
                .program(pull("pull.opened", 2)),
            taken(Role::WaitingToStart),
            starts,
        ),
        (
            "opened twice, the first merged",
            opened()
                .program(pull("pull.opened", 2))
                .program(pull("pull.merged", 1)),
            taken(Role::Intake),
            starts,
        ),
        (
            "opened, then closed",
            opened().program(pull("pull.closed", 1)),
            taken(Role::Intake),
            starts,
        ),
    ]
}

/// Returns the cases of the one pull of a card found merged, besides the roles: with no pull found open before; moved into done and opened again; found open, the card closed, found merged, and the card opened again; and on an investigated card that the program holds.
fn merges() -> [Case; 4] {
    let merged = opened().program(pull("pull.merged", 1));
    [
        (
            "merged, none found open before",
            Log::default().program(pull("pull.merged", 1)),
            taken(Role::Working),
            moving(Role::Done, Why::LastMerged),
        ),
        (
            "merged, moved into done, and opened again",
            merged
                .program(platform(Role::Working, Role::Done, Why::LastMerged))
                .person(0, sample("card.reopened")),
            taken(Role::Working),
            Step::Wait { until: None },
        ),
        (
            "opened, closed, merged, and opened again",
            opened()
                .person(0, sample("card.closed"))
                .program(pull("pull.merged", 1))
                .person(0, sample("card.reopened")),
            taken(Role::Working),
            Step::Wait { until: None },
        ),
        (
            "merged, the program holding it",
            investigated()
                .program(pull("pull.opened", 1))
                .program(pull("pull.merged", 1)),
            situation(Role::Working),
            second(2, Kind::Build, Occasion::First),
        ),
    ]
}

/// Returns the cases of a held card in working whose pull of link 1 is found merged, once the pull of link 2 was found open: that pull still open at the merge; closed, or its link removed, before it; or closed after it.
fn second_pulls() -> [Case; 4] {
    let two = opened().program(pull("pull.opened", 2));
    let ends = moving(Role::Done, Why::LastMerged);
    let waits = Step::Wait { until: None };
    [
        (
            "merged, another open",
            two.clone().program(pull("pull.merged", 1)),
            taken(Role::Working),
            waits,
        ),
        (
            "merged, the other closed before",
            two.clone()
                .program(pull("pull.closed", 2))
                .program(pull("pull.merged", 1)),
            taken(Role::Working),
            ends,
        ),
        (
            "merged, the other's link removed before",
            two.clone()
                .person(0, unlinked(2))
                .program(pull("pull.merged", 1)),
            taken(Role::Working),
            ends,
        ),
        (
            "merged, the other closed after",
            two.program(pull("pull.merged", 1))
                .program(pull("pull.closed", 2)),
            taken(Role::Working),
            waits,
        ),
    ]
}

/// The move that a last merge owes, and it alone, stays owed through a move of its card on, from an open role into awaiting sign-off or landing, since such a card waits for its end, which the board holds back while its sign-off is open; a card that is moved anywhere else has more to be done, and is ended by no merge before the move, whoever made it.
///
/// Scenario: the one pull of a card in working is found open and then merged. Where a person holds the card and the board does not offer `last_merged`, as where the sign-off is open, they move it into awaiting sign-off, and the board offers the move only then, as once the sign-off has passed; or they move it back first, into each role before. Another such card is moved into landing. Where the program holds the card, a person takes it with no move since the merge; or only after the program handed it on, which moved it into needs a person. The merged card moves into done, or into dropped, and a person opens it again, or moves it into awaiting sign-off. Last, a card whose pull is found open alone is moved into awaiting sign-off, and is offered that opening's move, as no board does. Each is asked its step a minute after noon.
///
/// Expected behavior:
/// - not offered its end, the card waits for no time, in working and in awaiting sign-off; offered it in awaiting sign-off or in landing, it moves into done, for `last_merged`;
/// - moved back into any role before, it waits, though it is offered its end;
/// - the card that the program held is ended where it was taken with no move since the merge, and waits with its person where it was handed on first;
/// - each card that came back from done or from dropped waits;
/// - the card whose pull opened waits: its move left the opening nothing to call for.
#[test]
fn a_last_merge_ends_a_card_that_is_moved_on_and_none_that_has_more_to_be_done() {
    let waits = Step::Wait { until: None };
    let ends = moving(Role::Done, Why::LastMerged);
    let offered = |role, offered| Situation {
        offered,
        ..taken(role)
    };
    let goes = |log: &Log, from, to| log.clone().person(0, moved(from, to, Grounds::Own));
    let takes = |log: Log| log.person(0, sample("card.taken"));
    let (working, signs, lands) = (Role::Working, Role::AwaitingSignoff, Role::Landing);
    let asks = Role::NeedsPerson;
    let merged = opened().program(pull("pull.merged", 1));
    let awaits = goes(&merged, working, signs);
    let handed_on = (merged.clone())
        .program(sample("card.handed_on"))
        .program(platform(working, asks, Why::HandedOn));
    let done = (merged.clone()).program(platform(working, Role::Done, Why::LastMerged));
    let reopened = done.clone().person(0, sample("card.reopened"));
    let dropped = goes(&merged, working, Role::Dropped);
    let starts = vec![into(working, Why::PullOpened)];
    let landing = goes(&merged, working, lands);
    let unsigned = offered(working, Vec::new());
    let unsigned_still = offered(signs, Vec::new());
    let back = goes(&done, Role::Done, signs);
    let back_too = goes(&dropped, Role::Dropped, signs);
    let opening = goes(&opened(), working, signs);
    let cases: [Case; 10] = [
        ("not signed off", merged.clone(), unsigned, waits),
        ("moved on", awaits.clone(), unsigned_still, waits),
        ("moved on, signed off", awaits.clone(), taken(signs), ends),
        ("moved into landing", landing, taken(lands), ends),
        ("the program's, taken", takes(merged), taken(working), ends),
        ("handed on, taken", takes(handed_on), taken(asks), waits),
        ("done, opened again", reopened, taken(working), waits),
        ("done, moved back", back, taken(signs), waits),
        ("dropped, moved back", back_too, taken(signs), waits),
        ("opened, moved on", opening, offered(signs, starts), waits),
    ];

    for (name, log, card, expected) in cases {
        assert_eq!(next_step(&log.run(), &card, at(60)), expected, "{name}");
    }
    let before = [Role::Intake, Role::WaitingForYes, Role::WaitingToStart];
    for role in before.into_iter().chain([working, asks]) {
        let run = goes(&awaits, signs, role).run();
        let name = format!("moved on, and back into {role:?}");
        assert_eq!(next_step(&run, &taken(role), at(60)), waits, "{name}");
    }
}

/// Returns the situation of a card in `role` that a person holds, on which the board offers the moves that its row gives: `pull_opened` where an opening moves the card out of the role, and `last_merged` where the last merge does.
fn taken(role: Role) -> Situation {
    let Row {
        opens,
        merges,
        next: _,
    } = row(role);
    let offered = [
        (opens, into(Role::Working, Why::PullOpened)),
        (merges, into(Role::Done, Why::LastMerged)),
    ]
    .into_iter()
    .filter_map(|(open, command)| open.then_some(command))
    .collect();
    Situation {
        holder: Open::Known(person()),
        offered,
        ..situation(role)
    }
}
