// SPDX-License-Identifier: Apache-2.0
//! Who is shown what a turn that runs on a card does: whoever reads the card, where the turn's words are not held; and where they are, its engineer, whoever holds `private.read` on its board, and a turn of the same kind. No store is asked but that of the grants.

use firstorder_board_application::{Card, Judging, MayRead, Sender, Words, shown_doing};
use tracing::Level;
use wire::Sample;
use wire::access::{At, Caller, Classification, Kind, Role, Surface, Turn};
use wire::board::ActorId;
use wire::flow::TurnNumber;
use wire::log::Entry;

use super::HOLDER;
use crate::captured::Captured;
use crate::given::{Granted, ORGANISATION, board, judging};

/// The guest who reported the card.
const GUEST: ActorId = ActorId::numbered(0xe002);

/// The card's engineer, whom the policy lists as a reporter, so that they hold no `private.read`.
const ENGINEER: ActorId = ActorId::numbered(0xe004);

/// Returns a card on the board `main`, whose reporter is [`GUEST`] and whose engineer [`ENGINEER`], and on which turns began as `began_under` says.
fn card(began_under: MayRead) -> Card {
    let lines = Entry::samples();
    let made = lines
        .iter()
        .find_map(|line| board_domain::evolve(None, line));
    Card {
        board: board("main"),
        reporter: GUEST,
        engineer: Some(ENGINEER),
        began_under,
        ..made.unwrap()
    }
}

/// Returns the policy of the tests, which states the boards `main` and `side`, and under which a build may read internal data and an investigation `investigate`.
fn policy(investigate: Classification) -> Judging {
    let mut judging = judging(&["main", "side"]);
    judging.may_read = MayRead {
        build: Classification::Internal,
        investigate,
    };
    judging
        .listed
        .extend([(HOLDER, Role::Engineer), (ENGINEER, Role::Reporter)]);
    judging
}

/// Returns `actor` on the page, with the role `role`.
const fn on_page(actor: ActorId, role: Role) -> Caller {
    Caller::Person {
        actor,
        role,
        surface: Surface::Page,
    }
}

/// Returns a live turn of `kind` on the card, each kind as an actor of its own.
fn turn(kind: Kind) -> Caller {
    let actor = match kind {
        Kind::Build => 0xd001,
        Kind::Investigate => 0xd002,
    };
    Caller::Turn(Turn {
        actor: ActorId::numbered(actor),
        kind,
        card: card(MayRead::OF_NO_TURN).id,
        number: TurnNumber::FIRST,
        live: true,
    })
}

/// Returns whether `caller` is shown what a turn of `kind` on `card` does, under `policy`, where nobody holds a grant but the one that the policy implies.
async fn shown(card: &Card, policy: &Judging, caller: &Caller, kind: Kind) -> Words {
    shown_by(&Granted::default(), card, policy, caller, kind).await
}

/// Returns what [`shown`] does, where `access` holds the grants.
async fn shown_by(
    access: &Granted,
    card: &Card,
    policy: &Judging,
    caller: &Caller,
    kind: Kind,
) -> Words {
    let sender = Sender {
        organisation: &ORGANISATION.parse().unwrap(),
        caller,
    };
    let asked = shown_doing(access, (), card, policy, &sender, kind).await;
    asked.unwrap().1
}

/// Returns whether each reader of the tests is shown what a turn of `kind` does, on a card where the turns began under what the policy in force lets them read, as the program's own policy does: in order the card's reporter, its engineer, whoever holds `private.read`, a turn of a build and one of an investigation.
async fn each_reader(kind: Kind) -> [Words; 5] {
    let card = card(MayRead::OF_THE_PROGRAM);
    let policy = policy(Classification::Restricted);
    let mut told = Vec::new();
    for caller in [
        on_page(GUEST, Role::Guest),
        on_page(ENGINEER, Role::Reporter),
        on_page(HOLDER, Role::Engineer),
        turn(Kind::Build),
        turn(Kind::Investigate),
    ] {
        told.push(shown(&card, &policy, &caller, kind).await);
    }
    told.try_into().unwrap()
}

/// What a build does is shown to whoever reads its card, since its words are not held.
///
/// Scenario: under a policy by which a build may read internal data, and an investigation restricted data, what a build that runs on a card does is asked for by the card's reporter, a guest; by its engineer, whom the policy lists as a reporter; by another engineer, who holds `private.read`; and by a turn of each kind.
///
/// Expected behavior:
/// - each of the five is shown it.
#[tokio::test]
async fn what_a_build_does_is_shown_to_whoever_reads_its_card() {
    assert_eq!(each_reader(Kind::Build).await, [Words::Shown; 5]);
}

/// What an investigation does is shown to whoever would be shown its notes, which are held for the card's engineer, and to nobody else; and nobody is refused by it, so that the program's log says nothing of who is not shown it.
///
/// Scenario: under the same policy, what an investigation that runs on the card does is asked for by the same five, while what the program logs from `info` up is kept.
///
/// Expected behavior:
/// - the card's engineer, the one who holds `private.read` and the investigation's turn are shown it;
/// - the card's reporter and the build's turn are not;
/// - the program logs nothing.
#[tokio::test]
async fn what_an_investigation_does_is_shown_to_whoever_is_shown_its_notes_and_to_nobody_else() {
    let logged = Captured::by(|kept| {
        tracing_subscriber::fmt()
            .with_max_level(Level::INFO)
            .with_writer(kept)
            .finish()
    });

    let told = each_reader(Kind::Investigate).await;

    let (shown, withheld) = (Words::Shown, Words::Withheld);
    assert_eq!(told, [withheld, shown, shown, withheld, shown]);
    assert_eq!(logged.lines(), Vec::<String>::new());
}

/// Whoever holds `private.read` holds it on a board: a role on the card's own board shows what an investigation on it does, and the same role on another board does not.
///
/// Scenario: under the same policy, two persons are reporters of the organisation, and one is given the role `engineer` on the board `main` alone, which is the card's, and the other on the board `side` alone. Each asks for what an investigation that runs on the card does.
///
/// Expected behavior:
/// - the first is shown it, and the second is not.
#[tokio::test]
async fn what_an_investigation_does_is_shown_by_a_role_on_its_cards_board_and_by_none_on_another() {
    let (card, mut policy) = (
        card(MayRead::OF_THE_PROGRAM),
        policy(Classification::Restricted),
    );
    let access = Granted::default();
    let mut told = Vec::new();
    for (number, on) in [(0xe005, "main"), (0xe006, "side")] {
        let person = ActorId::numbered(number);
        policy.listed.insert(person, Role::Reporter);
        access.give(person, "engineer", At::Board(board(on)));
        let caller = on_page(person, Role::Reporter);
        told.push(shown_by(&access, &card, &policy, &caller, Kind::Investigate).await);
    }

    assert_eq!(told, [Words::Shown, Words::Withheld]);
}

/// What an investigation does is held by what the policy in force lets its kind read, and by what it let any of them read as it began on the card: so a policy that is raised hides it from the next read, and one that is lowered shows it to nobody more on a card where one of them began while it might read private data.
///
/// Scenario: what an investigation does is asked for by the card's reporter four times, each under a policy that lets the kind read one class of data, on a card where its turns began under another: restricted data now and internal then, internal now and restricted then, internal now and confidential then, and internal both.
///
/// Expected behavior:
/// - the reporter is shown it the last time alone.
#[tokio::test]
async fn what_an_investigation_does_is_held_by_the_policy_in_force_and_by_what_its_turns_began_under()
 {
    let reporter = on_page(GUEST, Role::Guest);
    let mut told = Vec::new();
    for (now, then) in [
        (Classification::Restricted, Classification::Internal),
        (Classification::Internal, Classification::Restricted),
        (Classification::Internal, Classification::Confidential),
        (Classification::Internal, Classification::Internal),
    ] {
        let card = card(MayRead {
            build: Classification::Internal,
            investigate: then,
        });
        told.push(shown(&card, &policy(now), &reporter, Kind::Investigate).await);
    }

    let withheld = Words::Withheld;
    assert_eq!(told, [withheld, withheld, withheld, Words::Shown]);
}
