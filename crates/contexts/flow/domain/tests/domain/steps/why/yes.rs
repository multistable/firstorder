// SPDX-License-Identifier: Apache-2.0
//! What is told of a card that carries its yes and stands short of the gate again, since the board keeps a yes there: that it has its yes, and never that it waits for one.

use firstorder_flow_domain::Gate;
use wire::access::Kind;
use wire::board::{Grounds, Role, Via, Why as Code};
use wire::flow::{Ending, Occasion, Since, StateCode, WaitsOn};
use wire::log::Event;

use super::{Card, line, over};
use crate::fixtures::{begun, ended, moved, platform, sample};

/// Returns a card in `role` that an agent looked at, an engineer accepted, and the program moved on to wait for its start; to which `back` then happened, by a person; and at which an agent then looked again, for `occasion`; with its last line (of the log), which ends that look.
fn accepted_then(back: Vec<Event>, occasion: Occasion, role: Role) -> (Card, Since) {
    let on = platform(Role::Intake, Role::WaitingToStart, Code::Accepted);
    let mut log = over(Kind::Investigate, Ending::Completed)
        .person(40, sample("card.accepted"))
        .by(Via::Engine, 41, on);
    let lines = 7 + u64::try_from(back.len()).unwrap();
    for event in back {
        log = log.person(60, event);
    }
    let log = log
        .by(Via::Engine, 80, begun(2, 1, Kind::Investigate, occasion))
        .by(Via::Engine, 90, ended(2, 1, Ending::Completed));
    (Card::new(log, role), line(90, lines))
}

/// Returns the cards that carry their yes and stand short of the gate again: in intake and waiting for a yes, by each of the two ways there.
fn back_with_their_yes() -> [(Card, Since); 4] {
    let reopened = || vec![sample("card.closed"), sample("card.reopened")];
    let to = |from, role| moved(from, role, Grounds::Own);
    let closed_and_moved = || {
        let mut back = reopened();
        back.push(to(Role::Intake, Role::WaitingForYes));
        back
    };
    let moved_back = |role| {
        vec![
            to(Role::WaitingToStart, Role::Working),
            to(Role::Working, role),
        ]
    };
    let (intake, waiting) = (Role::Intake, Role::WaitingForYes);
    [
        accepted_then(reopened(), Occasion::Reopened, intake),
        accepted_then(closed_and_moved(), Occasion::Reopened, waiting),
        accepted_then(moved_back(intake), Occasion::News, intake),
        accepted_then(moved_back(waiting), Occasion::News, waiting),
    ]
}

/// A card that carries its yes is never told that it waits for one, or that nobody accepts it, wherever it stands: an engineer who then accepted it would be refused, since it is accepted already.
///
/// Scenario: a card was looked at, accepted, and moved on to wait for its start. It was closed and opened again, into intake, and in a second case moved from there to wait for a yes; or it was moved on into working, and back into intake, and in a last case back to wait for a yes. Each time an agent looked at it once more, and nothing new came. Its type asks a yes, or the policy does not know the type. Each is asked about as it stands, with the tag `frozen` on it, which says that nobody accepts it, and as if it carried no yes; and as it stands once more, where its type asks none.
///
/// Expected behavior:
/// - with its yes, each is told that it has it and stands before the work, since that last look ended, waiting on an engineer, with nothing of the policy's;
/// - with the tag `frozen`, or where its type asks no yes, each is told that nothing new has come, since then too, waiting on anyone;
/// - with no yes, each waits for one, and with the tag it is told that nobody accepts it.
#[test]
fn a_card_that_has_its_yes_is_never_told_that_it_waits_for_one() {
    let code = |card: &Card| card.why().unwrap().state.code();
    for (mut card, looked) in back_with_their_yes() {
        for gate in [Gate::Gated, Gate::Untyped] {
            card.situation.gate = gate;
            let mut barred = card.clone();
            barred.detail.barred_by = Some("frozen".parse().unwrap());

            let mut ungated = card.clone();
            ungated.situation.gate = Gate::Ungated;

            let told = [&card, &barred, &ungated].map(|card| {
                let why = card.why().unwrap();
                (why.state.code(), why.state.waits_on(), why.key, why.since)
            });
            let has = (StateCode::HasItsYes, Some(WaitsOn::Engineer), None, looked);
            let new = || (StateCode::NothingNew, Some(WaitsOn::Anyone), None, looked);
            assert_eq!(told, [has, new(), new()]);
            assert_eq!(code(&card.clone().undecided()), StateCode::AwaitsYes);
            assert_eq!(code(&barred.undecided()), StateCode::NobodyAccepts);
        }
    }
}
