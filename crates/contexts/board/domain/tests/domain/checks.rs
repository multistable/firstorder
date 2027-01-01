// SPDX-License-Identifier: Apache-2.0
//! Checks: who may set a check's state and who may waive it, judged by one guard for both commands.

use firstorder_board_domain::{Attempt, Card, Given, decide, evolve};
use serde_json::json;
use wire::access::{Caller, Connector, Kind, Role as PersonRole};
use wire::board::{
    Assign, Check, CheckSet, CheckState, CheckWaived, Command, Proof, Role, Split, Subject, Waive,
};
use wire::log::Event;
use wire::{Code, Open, Sample};

use crate::fixtures::{
    ada, apply, bug, code_of, engineer, entry, given, grace, id, in_role, now, person, reporter,
    turn,
};

/// Returns a `check` of `name` in `state`, said of the card.
fn check(name: &str, state: CheckState) -> Command {
    Command::Check(Check {
        check: name.parse().unwrap(),
        subject: Subject::Card,
        state,
        detail: None,
        url: None,
    })
}

/// Returns a waiver of `name`.
fn waive(name: &str) -> Command {
    Command::Waive(Waive {
        check: name.parse().unwrap(),
        subject: Subject::Card,
        reason: "It runs in the nightly job instead.".to_owned(),
    })
}

/// Returns the platform.
fn platform() -> Caller {
    Caller::Platform { actor: id(70) }
}

/// Returns the event that sets the check `name` of the card in `state`, with no stages, url or detail.
fn set(name: &str, state: CheckState) -> Event {
    Event::CheckSet(CheckSet {
        check: name.parse().unwrap(),
        subject: Open::Known(Subject::Card),
        stages: Vec::new(),
        state: Open::Known(state),
        url: None,
        detail: None,
    })
}

/// Returns what `command` by `caller` writes on `card`, or the code of its refusal as the published language writes it.
fn met(
    card: &Card,
    command: &Command,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, String> {
    decide(Some(card), command, caller, given, now())
        .map(|written| written.into_iter().map(|line| line.event).collect())
        .map_err(|refusal| json!(refusal.code()).as_str().unwrap().to_owned())
}

/// Each sort of caller, with what the nine commands of the test meet, in their order: `ok` where the command is written, else its refusal's code.
fn table() -> [(&'static str, Caller, &'static str); 10] {
    let laptop = |actor, role| Caller::Laptop { actor, role };
    [
        (
            "an engineer",
            engineer(),
            "not_yours ok never_waivable bad_request not_yours not_yours not_yours never_waivable ok",
        ),
        (
            "an owner",
            person(id(5), PersonRole::Owner),
            "not_yours ok never_waivable bad_request not_yours not_yours not_yours never_waivable ok",
        ),
        (
            "a reporter",
            person(reporter(), PersonRole::Reporter),
            "not_yours not_yours not_yours not_yours not_yours not_yours not_yours not_yours not_yours",
        ),
        (
            "a guest",
            person(id(4), PersonRole::Guest),
            "not_yours not_yours not_yours not_yours not_yours not_yours not_yours not_yours not_yours",
        ),
        (
            "an engineer's laptop",
            laptop(ada(), PersonRole::Engineer),
            "person_only person_only never_waivable bad_request not_yours not_yours not_yours person_only person_only",
        ),
        (
            "a reporter's laptop",
            laptop(reporter(), PersonRole::Reporter),
            "not_yours not_yours not_yours not_yours not_yours not_yours not_yours person_only person_only",
        ),
        (
            "a build's turn",
            turn(Kind::Build, Attempt::Live),
            "person_only person_only never_waivable bad_request ok ok not_yours person_only person_only",
        ),
        (
            "an investigation's turn",
            turn(Kind::Investigate, Attempt::Live),
            "not_yours not_yours not_yours not_yours not_yours not_yours not_yours person_only person_only",
        ),
        (
            "an extension",
            Caller::Extension { actor: id(60) },
            "not_yours not_yours not_yours not_yours not_yours not_yours not_yours not_yours not_yours",
        ),
        (
            "the platform",
            platform(),
            "ok not_yours never_waivable bad_request not_yours not_yours ok not_yours not_yours",
        ),
    ]
}

/// Returns the bug, ada its engineer, with `ci` and `review` pending as the platform set them, and `lint` pending as a build's turn set it.
fn checked() -> Card {
    let mut seq = 1;
    let build = turn(Kind::Build, Attempt::Live);
    let (card, _) = apply(
        Some(bug().0),
        &check("ci", CheckState::Pending),
        &platform(),
        now(),
        &mut seq,
    );
    let (card, _) = apply(
        card,
        &check("lint", CheckState::Pending),
        &build,
        now(),
        &mut seq,
    );
    let (card, _) = apply(
        card,
        &check("review", CheckState::Pending),
        &platform(),
        now(),
        &mut seq,
    );
    Card {
        engineer: Some(ada()),
        ..card.unwrap()
    }
}

/// One guard judges `check` and `waive` for every sort of caller: no agent sets `ci`, `signoff` or `approval`, no one waives them or says that they are not needed, `check` never waives, and only the actor that first set a check sets its state after.
///
/// Scenario: the bug, ada its engineer, carries `ci` and `review` pending as the platform set them, and `lint` pending as a build's turn set it. Each sort of caller sends nine commands: `ci` passed, `signoff` passed, `ci` not needed, `lint` waived, `lint` not needed, `lint` passed, `review` passed, a waiver of `ci` and a waiver of `lint`.
///
/// Expected behavior:
/// - each command meets what the test's table says for its caller;
/// - the card's engineer and an owner set `signoff` passed, which no one had set, and waive `lint`, but are refused `not_yours` on `ci`, `lint` and `review`, which others first set;
/// - the platform is refused `not_yours` on `signoff`, which is the card's engineer's or an owner's alone;
/// - a laptop and a build's turn are refused `person_only` on `ci` and `signoff`, and on each waiver;
/// - everyone is refused `never_waivable` on `ci` not needed, and on a waiver of `ci` where they may waive at all;
/// - `check` of `lint` as waived is refused `bad_request`, whoever may set a check;
/// - only the build's turn, which first set `lint`, sets its state, and only the platform, which first set `ci` and `review`, sets theirs: the others who may set a check are refused `not_yours`;
/// - a reporter, a guest, an investigation's turn and an extension set no check, and only an engineer or an owner waives one;
/// - the platform's `ci` passed, the build's `lint` not needed and the engineer's waiver of `lint` each write their one event, whole.
#[test]
fn one_guard_judges_a_checks_state_and_its_waiver_for_every_sort_of_caller() {
    let card = checked();
    let given = given();
    let commands = [
        check("ci", CheckState::Passed),
        check("signoff", CheckState::Passed),
        check("ci", CheckState::NotNeeded),
        check("lint", CheckState::Waived),
        check("lint", CheckState::NotNeeded),
        check("lint", CheckState::Passed),
        check("review", CheckState::Passed),
        waive("ci"),
        waive("lint"),
    ];
    let build = turn(Kind::Build, Attempt::Live);

    for (who, caller, expected) in table() {
        let judged: Vec<String> = commands
            .iter()
            .map(|command| {
                met(&card, command, &caller, &given).map_or_else(|code| code, |_| "ok".to_owned())
            })
            .collect();

        assert_eq!(judged.join(" "), expected, "{who}");
    }
    assert_eq!(
        met(&card, &commands[0], &platform(), &given),
        Ok(vec![set("ci", CheckState::Passed)])
    );
    assert_eq!(
        met(&card, &commands[4], &build, &given),
        Ok(vec![set("lint", CheckState::NotNeeded)])
    );
    assert_eq!(
        met(&card, &commands[8], &engineer(), &given),
        Ok(vec![Event::CheckWaived(CheckWaived {
            check: "lint".parse().unwrap(),
            subject: Open::Known(Subject::Card),
            reason: "It runs in the nightly job instead.".to_owned(),
            cites: None,
        })])
    );
}

/// A change's sign-off, the check `signoff`, is set by the card's engineer or an owner alone, in any state: by no other engineer, and not by the platform.
///
/// Scenario: the bug of [`checked`], ada its engineer, meets `signoff` passed and `signoff` pending from ada at the page and at a connector, from an owner, from grace, who is another engineer, and from the platform; then the same bug with no engineer meets `signoff` passed from ada and from the owner.
///
/// Expected behavior:
/// - ada, at the page and at the connector, and the owner set it, in either state;
/// - grace and the platform are refused `not_yours`, with the sentence that only the card's engineer, or an owner, sets it;
/// - on the bug with no engineer, ada is refused `not_yours`, and the owner sets it.
#[test]
fn a_signoff_is_set_by_the_cards_engineer_or_an_owner_alone() {
    let card = checked();
    let owner = person(id(5), PersonRole::Owner);
    let at_a_connector = Caller::Connector {
        connector: Connector::Linear,
        actor: ada(),
        role: PersonRole::Engineer,
    };
    let sets = [engineer(), at_a_connector, owner.clone()];
    let refused = [person(grace(), PersonRole::Engineer), platform()];

    for state in [CheckState::Passed, CheckState::Pending] {
        let signoff = check("signoff", state);
        for caller in &sets {
            assert_eq!(
                met(&card, &signoff, caller, &given()),
                Ok(vec![set("signoff", state)]),
                "{caller:?}"
            );
        }
        for caller in &refused {
            let refusal = decide(Some(&card), &signoff, caller, &given(), now()).unwrap_err();
            assert_eq!(
                (code_of(&refusal), refusal.to_string()),
                (
                    Code::NotYours,
                    "Only the card's engineer, or an owner, sets `signoff`, in any state: a change's sign-off is theirs, and no other engineer's."
                        .to_owned()
                ),
                "{caller:?}"
            );
        }
    }
    let unassigned = Card {
        engineer: None,
        ..card
    };
    let signoff = check("signoff", CheckState::Passed);
    assert_eq!(
        met(&unassigned, &signoff, &engineer(), &given()),
        Err("not_yours".to_owned())
    );
    assert_eq!(
        met(&unassigned, &signoff, &owner, &given()),
        Ok(vec![set("signoff", CheckState::Passed)])
    );
}

/// A sign-off is settled by whoever may sign off today, the card's engineer or an owner, whoever set it first, since nobody runs it; every other check keeps its first setter, who runs it.
///
/// Scenario: ada, the bug's engineer, sets `signoff` pending, and `demo` too; grace, another engineer, sets each passed; the bug is assigned to grace, and she and then ada set each passed. On the bug with ada its engineer, an owner sets `signoff` rejected, and ada sets it passed.
///
/// Expected behavior:
/// - of `signoff`, grace is refused `not_yours` while ada is the bug's engineer, and sets it passed once she is; ada is then refused;
/// - of `demo`, grace is refused `not_yours` before and after, and ada sets it passed;
/// - ada sets passed the sign-off that the owner rejected.
#[test]
fn a_signoff_is_settled_by_whoever_may_sign_off_today_whoever_set_it_first() {
    let (hers, owner) = (
        person(grace(), PersonRole::Engineer),
        person(id(5), PersonRole::Owner),
    );
    let on = |card: Card, command: &Command, caller: &Caller| {
        let (card, _) = apply(Some(card), command, caller, now(), &mut 10);
        card.unwrap()
    };
    let passed = |name: &str, card: &Card, caller: &Caller| {
        met(card, &check(name, CheckState::Passed), caller, &given())
    };
    let assign = Command::Assign(Assign { engineer: grace() });
    let refused = || Err("not_yours".to_owned());
    let made = |name: &str| Ok(vec![set(name, CheckState::Passed)]);

    let pending = ["signoff", "demo"]
        .into_iter()
        .fold(checked(), |card, name| {
            on(card, &check(name, CheckState::Pending), &engineer())
        });
    let assigned = on(pending.clone(), &assign, &engineer());
    let rejected = check("signoff", CheckState::Rejected);
    let rejected = on(checked(), &rejected, &owner);
    let told = |name: &str| {
        [
            (&pending, &hers),
            (&assigned, &hers),
            (&assigned, &engineer()),
        ]
        .map(|(card, caller)| passed(name, card, caller))
    };

    assert_eq!(told("signoff"), [refused(), made("signoff"), refused()]);
    assert_eq!(told("demo"), [refused(), refused(), made("demo")]);
    assert_eq!(passed("signoff", &rejected, &engineer()), made("signoff"));
}

/// A `check` that would waive and a `split` with no piece are requests that the board cannot take as they are written: each is refused `bad_request`, whose sentence says what was wrong and what to send instead.
///
/// Scenario: on the bug in working, an engineer sends `check` of `lint` as waived, then a split with no piece; an engineer's laptop, which may not waive, sends the same `check`.
///
/// Expected behavior:
/// - the check is refused `bad_request`, saying that `waive` lets a check go, with its subject, its name and a reason, and who sends it;
/// - the laptop meets the same refusal, whose sentence sends it to an engineer;
/// - the split is refused `bad_request`, saying that it names no piece, and to send at least one.
#[test]
fn a_check_that_would_waive_and_a_split_without_a_piece_are_refused_bad_request() {
    let card = in_role(&bug().0, Role::Working);
    let waived = check("lint", CheckState::Waived);
    let split = Command::Split(Split { pieces: Vec::new() });
    let laptop = Caller::Laptop {
        actor: ada(),
        role: PersonRole::Engineer,
    };
    let met = |command: &Command, caller: &Caller| {
        let refusal = decide(Some(&card), command, caller, &given(), now()).unwrap_err();
        (code_of(&refusal), refusal.to_string())
    };

    let met = [
        met(&waived, &engineer()),
        met(&waived, &laptop),
        met(&split, &engineer()),
    ];

    let let_go = "`check` never sets `waived`: a check is let go by `waive`, which takes the check's subject, its name, `lint`, and a reason. An engineer sends `waive`; any other caller asks an engineer.";
    assert_eq!(
        met,
        [
            (Code::BadRequest, let_go.to_owned()),
            (Code::BadRequest, let_go.to_owned()),
            (
                Code::BadRequest,
                "The split names no piece, and a split makes one new card at least. Send it again with at least one piece, each with the id that you make for it and its title.".to_owned()
            ),
        ]
    );
}

/// No check is named `proof`, in any state and by anyone who sets checks, so that a check's state is never read as what ran on a change: each is refused, and told the command that says it.
///
/// Scenario: on the bug, an engineer, their laptop, a build's turn and the platform each set the check `proof`, passed and then pending; an investigation's turn, which sets no check, sets it too.
///
/// Expected behavior:
/// - each of the four is refused `bad_request`, in a sentence that names the command `proof` and who sends it;
/// - the investigation's is refused `not_yours`, as each check of its is.
#[test]
fn no_check_is_named_proof() {
    let card = bug().0;
    let laptop = Caller::Laptop {
        actor: ada(),
        role: PersonRole::Engineer,
    };
    let build = turn(Kind::Build, Attempt::Live);
    let sentence = "No check is named `proof`: say what ran on the card's change by the command `proof`, with one entry for each repository. An engineer's laptop sends it, or a build's turn.";

    for caller in [engineer(), laptop, build, platform()] {
        for state in [CheckState::Passed, CheckState::Pending] {
            let set = decide(
                Some(&card),
                &check("proof", state),
                &caller,
                &given(),
                now(),
            );
            let refused = set.map_err(|refusal| (code_of(&refusal), refusal.to_string()));
            assert_eq!(
                refused,
                Err((Code::BadRequest, sentence.to_owned())),
                "{caller:?} {state:?}"
            );
        }
    }
    assert_eq!(
        met(
            &card,
            &check("proof", CheckState::Passed),
            &turn(Kind::Investigate, Attempt::Live),
            &given()
        ),
        Err("not_yours".to_owned())
    );
}

/// A check named `proof` that a card holds already, from a release that took the name, stays on its card as it was: nobody sets it again, the actor that set it among them, and an engineer's waiver lets it go.
///
/// Scenario: the log of the bug holds the check `proof`, pending, as a build's turn set it, and then a proof that a laptop gave. The turn sets the check passed; and an engineer waives it.
///
/// Expected behavior:
/// - the card holds the check as its line says it, its setter the turn's actor;
/// - the turn is refused `bad_request`;
/// - the waiver writes `check.waived` and nothing else, and the card then holds the check as waived.
#[test]
fn a_check_named_proof_that_a_card_holds_already_is_let_go_by_a_waiver_alone() {
    let build = turn(Kind::Build, Attempt::Live);
    let laptop = Caller::Laptop {
        actor: ada(),
        role: PersonRole::Engineer,
    };
    let kept = set("proof", CheckState::Pending);
    let mut seq = 2;
    let card = evolve(Some(bug().0), &entry(seq, &build, now(), &kept));
    let given_one = Command::Proof(Proof::sample());
    let card = apply(card, &given_one, &laptop, now(), &mut seq).0.unwrap();
    let waiver = Command::Waive(Waive {
        check: "proof".parse().unwrap(),
        subject: Subject::Card,
        reason: "The card's proof says what ran.".to_owned(),
    });

    let again = met(&card, &check("proof", CheckState::Passed), &build, &given());
    let (after, written) = apply(Some(card.clone()), &waiver, &engineer(), now(), &mut seq);

    let on: Vec<_> = card
        .checks
        .iter()
        .map(|on| (on.setter, Event::CheckSet(on.set.clone())))
        .collect();
    assert_eq!(on, [(*build.actor(), kept)]);
    assert_eq!(again, Err("bad_request".to_owned()));
    let events: Vec<Event> = written.into_iter().map(|line| line.event).collect();
    assert_eq!(
        events,
        [Event::CheckWaived(CheckWaived {
            check: "proof".parse().unwrap(),
            subject: Open::Known(Subject::Card),
            reason: "The card's proof says what ran.".to_owned(),
            cites: None,
        })]
    );
    let states: Vec<_> = after
        .unwrap()
        .checks
        .into_iter()
        .map(|on| on.set.state)
        .collect();
    assert_eq!(states, [Open::Known(CheckState::Waived)]);
}
