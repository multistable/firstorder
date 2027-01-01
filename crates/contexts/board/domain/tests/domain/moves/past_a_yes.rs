// SPDX-License-Identifier: Apache-2.0
//! No move carries a card past a yes that it lacks, its acceptance or its sign-off, whoever sends it: every role into every other, by each sort of caller and for each code of the platform's.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use firstorder_board_domain::{
    Attempt, Card, Closed, Decision, PLATFORM_MOVES, ROLES, decide, decide_platform,
};
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{
    Accept, CardAccepted, CheckState, Close, Closing, Command, HandBack, Holder, Move,
    PlatformCommand, Reopen, Role, Take,
};
use wire::log::Event;
use wire::{Code, Open};

use super::signoff::by_signoff;
use crate::fixtures::{
    ada, bug, code_of, decided, engineer, folded, given, grace, id, in_role, now, stop, turn,
};
use crate::table::asked::{NAMES, senders};

/// Who carries a card into waiting to start, working, landing or done, past no yes that it lacks: the callers by their names in the golden file of what each command asks, and the platform by its codes.
const MOVERS: [&str; 18] = [
    "accepted",
    "all_merged",
    "answered",
    "begun",
    "build",
    "build_owed",
    "changes_asked",
    "connector",
    "engineer",
    "engineer_at_a_page",
    "engineers_laptop",
    "investigation",
    "last_merged",
    "owner",
    "pull_opened",
    "reverted",
    "signed_off",
    "signoff_voided",
];

/// Returns every card that a move is judged of: the bug in each role, of a type that waits for a yes, of one that does not, and of none; with nothing decided, a yes and a no; held by the program, by no one and by grace; and with no sign-off, one that is open and one that passed. Ada closed each that stands in done or dropped, now.
pub(super) fn cards() -> Vec<Card> {
    let closed = Closed {
        stop: stop(&engineer(), now(), None),
        how: None,
    };
    let yes = Decision::Accepted {
        brief_revision: None,
    };
    let holders = [
        Holder::Program,
        Holder::NoOne,
        Holder::Person { actor: grace() },
    ];
    let mut cards = Vec::new();
    for signed in by_signoff() {
        for card_type in [Some("bug"), Some("question"), None] {
            for decision in [Decision::Awaited, yes, Decision::Declined] {
                for holder in holders {
                    cards.extend(ROLES.map(|role| {
                        Card {
                            card_type: card_type.map(|name| name.parse().unwrap()),
                            decision,
                            holder: Open::Known(holder),
                            closed: [Role::Done, Role::Dropped]
                                .contains(&role)
                                .then(|| closed.clone()),
                            ..in_role(&signed, role)
                        }
                    }));
                }
            }
        }
    }
    cards
}

/// Returns whether `role` is one that works, waits to start, lands or is done.
const fn goes_on(role: Role) -> bool {
    match role {
        Role::WaitingToStart | Role::Working | Role::Landing | Role::Done => true,
        Role::Intake
        | Role::WaitingForYes
        | Role::NeedsPerson
        | Role::AwaitingSignoff
        | Role::Dropped => false,
    }
}

/// Returns the code of the refusal that keeps `card` out of `role`, as the page's law 4 says it: `before_acceptance` of a bug that goes on with no yes and that no person holds, and `person_signoff` of a card that lands, or is done, with its sign-off open; none where it lacks neither.
fn lacking(card: &Card, role: Role) -> Option<Code> {
    let waits = card
        .card_type
        .as_ref()
        .is_some_and(|is| is.as_str() == "bug");
    let accepted = match card.decision {
        Decision::Accepted { brief_revision: _ } => true,
        Decision::Awaited | Decision::Declined => false,
    };
    let held = match card.holder {
        Open::Known(Holder::Person { actor: _ }) => true,
        Open::Known(Holder::Program | Holder::NoOne) | Open::Unknown(_) => false,
    };
    let open = card
        .checks
        .iter()
        .any(|check| check.set.state == Open::Known(CheckState::Pending));
    if goes_on(role) && waits && !accepted && !held {
        Some(Code::BeforeAcceptance)
    } else if [Role::Landing, Role::Done].contains(&role) && open {
        Some(Code::PersonSignoff)
    } else {
        None
    }
}

/// Returns a move into `to`.
const fn into(to: Role) -> Command {
    Command::Move(Move { to })
}

/// Returns an engineer's yes, of a card that has no brief.
const fn accept() -> Command {
    Command::Accept(Accept {
        brief_revision: NonZeroU32::MIN,
    })
}

/// No move carries a card past a yes that it lacks, whoever sends it: a card whose type waits for a yes, that has none and that no person holds, goes into none of waiting to start, working, landing and done; and a card whose sign-off is open goes into neither landing nor done.
///
/// Scenario: each card of [`cards`] is moved into every role but its own by each of the thirteen callers of the golden file, and by the platform for each code of its table. What is written is folded, and the card that it gives is held to what it lacks where it then stands.
///
/// Expected behavior:
/// - no mover leaves a card where it stands past a yes that it lacks; a failure names each mover, the role and the code that was owed, with the roles that the card came from;
/// - each of [`MOVERS`], and nobody else, carries some card into one of those four roles, so that the first holds of moves that are made.
#[test]
fn no_move_carries_a_card_past_a_yes_that_it_lacks_whoever_sends_it() {
    let (given, senders, at) = (given(), senders(), now());
    let platform = Caller::Platform { actor: id(70) };
    let mut past: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    let mut movers = BTreeSet::new();

    for card in cards() {
        let from = card.known_role().unwrap();
        for to in ROLES.into_iter().filter(|to| *to != from) {
            let theirs = NAMES.into_iter().zip(&senders).map(|(name, caller)| {
                let met = decide(Some(&card), &into(to), caller, &given, at);
                (name, caller, met)
            });
            let codes = PLATFORM_MOVES.iter().flat_map(|row| row.why);
            let platforms = codes.map(|why| {
                let command = PlatformCommand::Move { to, why: *why };
                let met = decide_platform(&card, &command, &given);
                (why.name(), &platform, met)
            });
            for (name, caller, met) in theirs.chain(platforms) {
                let Ok(lines) = met else { continue };
                let moved = folded(&card, caller, lines).1;
                let stands = moved.known_role().unwrap();
                if goes_on(stands) {
                    movers.insert(name);
                }
                if let Some(code) = lacking(&moved, stands) {
                    let what = format!("{name} into {}, owed {code:?}", stands.name());
                    past.entry(what).or_default().insert(from.name());
                }
            }
        }
    }

    assert_eq!(past, BTreeMap::new());
    assert_eq!(movers, BTreeSet::from(MOVERS));
}

/// An engineer's move is refused for a yes that the card lacks, and for nothing else: they move a card anywhere, and their own move into waiting to start out of a role that waits for a yes gives it.
///
/// Scenario: ada moves each card of [`cards`] into every role but its own.
///
/// Expected behavior:
/// - her move into waiting to start from intake and from waiting for a yes is made, whatever the card lacks;
/// - every other is refused `before_acceptance` where the card would go on with no yes, and nobody holds it; else `person_signoff` where it would land, or be done, with its sign-off open; and else is made, of a card that grace holds among them.
#[test]
fn an_engineers_move_is_refused_for_a_yes_that_the_card_lacks_and_for_nothing_else() {
    let (given, ada, at) = (given(), engineer(), now());
    let mut wrong = Vec::new();

    for card in cards() {
        let from = card.known_role().unwrap();
        for to in ROLES.into_iter().filter(|to| *to != from) {
            let met = decide(Some(&card), &into(to), &ada, &given, at);
            let met = met.err().map(|refusal| code_of(&refusal));
            let waited = [Role::Intake, Role::WaitingForYes].contains(&from);
            let accepts = waited && to == Role::WaitingToStart;
            let owed = lacking(&card, to).filter(|_| !accepts);
            if met != owed {
                wrong.push((from, to, card.decision, card.holder.clone(), met, owed));
            }
        }
    }

    assert_eq!(wrong, []);
}

/// A card that a person hands back with no yes waits for one where it stands: it goes on by nobody's move, it is sent back, or put where a person is asked, as before, and an engineer's `accept` lets it go on from there. A closed card is accepted by nobody.
///
/// Scenario: ada takes the bug in intake, moves it into working, and hands it back; nobody has decided on it. She, her laptop and a build's turn each move it into landing, and her laptop moves it into needs a person and back into waiting for a yes. Her laptop accepts it, and then she does, twice; and the turn moves it into landing. Last she closes the card that she handed back, as answered, and accepts it.
///
/// Expected behavior:
/// - while she holds it, her move into working is made;
/// - handed back, each of the three moves into landing is refused `before_acceptance`, in the sentence that this test writes out, and the two others are made;
/// - the laptop's `accept` is refused `person_only`, hers leaves the card accepted in working, and her second is refused `duplicate`;
/// - the turn's move is then made;
/// - of the closed card, `accept` is refused `no_such_move`, in the sentence that this test writes out.
#[test]
fn a_card_that_is_handed_back_with_no_yes_waits_for_one_where_it_stands() {
    let (laptop, build) = (
        Caller::Laptop {
            actor: ada(),
            role: PersonRole::Engineer,
        },
        turn(Kind::Build, Attempt::Live),
    );
    let hers = |card: &Card, command: &Command| decided(card, command, &engineer()).unwrap().1;
    let met = |card: &Card, command: &Command, caller: &Caller| {
        decide(Some(card), command, caller, &given(), now())
            .map(|_| ())
            .map_err(|refusal| (code_of(&refusal), refusal.to_string()))
    };
    let accept = accept();
    let close = Command::Close(Close {
        how: Closing::Answer,
        words: None,
    });

    let taken = hers(&bug().0, &Command::Take(Take {}));
    let working = hers(&taken, &into(Role::Working));
    let back = hers(&working, &Command::HandBack(HandBack {}));
    let on = [&engineer(), &laptop, &build].map(|by| met(&back, &into(Role::Landing), by));
    let aside = [Role::NeedsPerson, Role::WaitingForYes].map(|to| met(&back, &into(to), &laptop));
    let laptops = met(&back, &accept, &laptop).map_err(|(code, _)| code);
    let accepted = hers(&back, &accept);
    let again = met(&accepted, &accept, &engineer()).map_err(|(code, _)| code);
    let lands = met(&accepted, &into(Role::Landing), &build);
    let closed = met(&hers(&back, &close), &accept, &engineer());

    let waits = Err((
        Code::BeforeAcceptance,
        "No person has said yes to this card, so no move takes it into landing: an engineer says it, by `accept`.".to_owned(),
    ));
    assert_eq!(on, [waits.clone(), waits.clone(), waits]);
    assert_eq!(aside, [Ok(()), Ok(())]);
    assert_eq!(laptops, Err(Code::PersonOnly));
    let yes = Decision::Accepted {
        brief_revision: None,
    };
    assert_eq!(
        (accepted.known_role(), accepted.decision),
        (Some(Role::Working), yes)
    );
    assert_eq!(again, Err(Code::Duplicate));
    assert_eq!(lands, Ok(()));
    assert_eq!(
        closed,
        Err((
            Code::NoSuchMove,
            "The card is closed: only an open card is accepted, so reopen it first.".to_owned()
        ))
    );
}

/// An engineer accepts an open card in whatever role it stands, and it stays there.
///
/// Scenario: ada accepts the bug, with nothing decided, in each role but done and dropped.
///
/// Expected behavior:
/// - each of the seven yeses writes `card.accepted` and nothing else, and leaves the card accepted in the role that it stood in.
#[test]
fn an_engineer_accepts_an_open_card_in_every_role_and_it_stays_there() {
    let open = ROLES.map(|role| {
        let closed = [Role::Done, Role::Dropped].contains(&role);
        (!closed).then_some(role)
    });
    let roles: Vec<Role> = open.into_iter().flatten().collect();

    let met = roles.iter().map(|role| {
        let (events, card) = decided(&in_role(&bug().0, *role), &accept(), &engineer()).unwrap();
        (events, card.known_role(), card.decision)
    });

    let written = Event::CardAccepted(CardAccepted {
        brief_revision: None,
        cites: None,
    });
    let yes = Decision::Accepted {
        brief_revision: None,
    };
    let expected = roles
        .iter()
        .map(|role| (vec![written.clone()], Some(*role), yes));
    assert_eq!(roles.len(), 7);
    assert_eq!(met.collect::<Vec<_>>(), expected.collect::<Vec<_>>());
}

/// The refusal of a closed card that lacks its yes names what works: the card is opened again, or moved into waiting for a yes, and then accepted.
///
/// Scenario: ada closes the bug in working, with nothing decided, as answered, into done, and as not planned, into dropped. She moves each into waiting to start; then she reopens it, or moves it into waiting for a yes, accepts it, and moves it there again.
///
/// Expected behavior:
/// - from done and from dropped, the first move is refused `before_acceptance`, in the sentence that this test writes out;
/// - either way, the card is then accepted, and her second move is made.
#[test]
fn a_closed_card_with_no_yes_is_told_to_be_opened_before_it_is_accepted() {
    let starts = into(Role::WaitingToStart);
    let hers = |card: &Card, command: &Command| decided(card, command, &engineer()).unwrap().1;
    let reopen = Command::Reopen(Reopen {
        reason: "It came back.".to_owned(),
    });
    let working = in_role(&bug().0, Role::Working);

    for (how, role) in [
        (Closing::Answer, Role::Done),
        (Closing::NotPlanned, Role::Dropped),
    ] {
        let closed = hers(&working, &Command::Close(Close { how, words: None }));
        let refusal = decide(Some(&closed), &starts, &engineer(), &given(), now()).unwrap_err();
        let on = [&reopen, &into(Role::WaitingForYes)].map(|first| {
            let accepted = hers(&hers(&closed, first), &accept());
            hers(&accepted, &starts).known_role()
        });

        assert_eq!(closed.known_role(), Some(role));
        assert_eq!(
            (code_of(&refusal), refusal.to_string()),
            (
                Code::BeforeAcceptance,
                "No person has said yes to this card, and it is closed, so no move takes it into waiting to start: an engineer reopens it, or moves it into waiting for a yes, and then accepts it, by `accept`.".to_owned()
            ),
            "{role:?}"
        );
        assert_eq!(on, [Some(Role::WaitingToStart); 2], "{role:?}");
    }
}
