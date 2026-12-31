// SPDX-License-Identifier: Apache-2.0
//! Who reads a card, by its id and by its key, as access's check says it for a command to it: on an open board and on one that the policy closes, and where a newer program wrote on it. Whoever may not read it is answered in the words of a card that is not there.

use std::num::NonZeroU16;

use board_infrastructure::PostgresStore;
use board_ports::suite::{ByHand, Stores as _};
use firstorder_board_application::{Judging, Store};
use wire::access::{At, Caller, Kind, Role, Surface, Turn};
use wire::board::{ActorId, Command, Create};
use wire::{Code, Refusal};

use crate::commit::code;
use crate::given::{
    self, Granted, asked, board, caller, card, commit, first_owner, judging, kept, key,
};

/// Returns a person on the page, numbered `n`, whom no policy here lists.
fn unlisted(n: u128) -> Caller {
    Caller::Person {
        actor: ActorId::numbered(n),
        role: Role::Guest,
        surface: Surface::Page,
    }
}

/// Returns the tests' policy of `main` and `side`, with the board `closed`, where it is one of them, closed.
fn closing(closed: &str) -> Judging {
    let mut judging = judging(&["main", "side"]);
    for stated in &mut judging.boards {
        stated.open = stated.id != board(closed);
    }
    judging
}

/// Creates the card numbered `n` on `on`, by `caller`.
async fn made(store: &PostgresStore, n: u8, on: &str, caller: &Caller) {
    let create = Command::Create(Create {
        board: Some(board(on)),
        ..asked(n)
    });
    let judging = closing("none");
    commit(
        store,
        &judging,
        card(n),
        &create,
        caller,
        &key(&format!("create-{n}")),
        None,
    )
    .await
    .unwrap();
}

/// Returns each sort of reader of the tests, by its name, after giving in `access` what each holds by a grant: the first four hold nothing on a closed `main`, the fifth is the card 1's own turn, whose attempt has ended, and the others read the card 1 there.
fn readers(access: &Granted) -> [(&'static str, Caller); 10] {
    let [member, of_side, viewer, admin] = [0xe018, 0xe019, 0xe017, 0xe016].map(unlisted);
    for (person, role, at) in [
        (&member, "member", At::Organisation),
        (&of_side, "maintainer", At::Board(board("side"))),
        (&viewer, "viewer", At::Board(board("main"))),
        (&admin, "admin", At::Organisation),
    ] {
        access.give(*person.actor(), role, at);
    }
    let turn = |n, live| {
        Caller::Turn(Turn {
            actor: ActorId::numbered(0xd001),
            kind: Kind::Build,
            card: card(n),
            live,
        })
    };
    let owner = Caller::Laptop {
        actor: first_owner(),
        role: Role::Owner,
    };
    [
        ("its reporter, a guest", unlisted(0xe014)),
        ("a member", member),
        ("a maintainer of side", of_side),
        ("a turn on another card", turn(2, true)),
        ("its own turn, ended", turn(1, false)),
        ("a viewer of main", viewer),
        ("an admin by a grant", admin),
        ("an engineer", caller()),
        ("the first owner's laptop", owner),
        ("its own turn", turn(1, true)),
    ]
}

/// Returns, of each reader of [`readers`], whether they read the card 1, whose key is `PA-1`, under `judging`, where it is told alike by its id and by its key: the code of what they are refused, whose words are held equal to those of the card 9 and of `PA-9`, which are not there; or none where each view is of the card 1.
async fn read(
    store: &PostgresStore,
    judging: &Judging,
    access: &Granted,
) -> Vec<(&'static str, Option<Code>)> {
    let by = (access, judging);
    let mut met = Vec::new();
    for (name, reader) in readers(access) {
        let mut codes = Vec::new();
        for (named, missing) in [
            (card(1).to_string(), card(9).to_string()),
            ("PA-1".to_owned(), "PA-9".to_owned()),
        ] {
            let none = given::viewed(store, by, &missing, &reader).await;
            assert_eq!(code(&none), Some(Code::NoCard), "{name}");
            let none = none.unwrap_err().to_string().replace(&missing, &named);
            let view = given::viewed(store, by, &named, &reader).await;
            let met = code(&view);
            match view {
                Ok(view) => assert_eq!((view.id, view.key.as_str()), (card(1), "PA-1"), "{name}"),
                Err(refusal) if met == Some(Code::NoCard) => {
                    assert_eq!(refusal.to_string(), none, "{name}");
                }
                Err(_) => {}
            }
            codes.push(met);
        }
        assert_eq!(codes[0], codes[1], "{name}");
        met.push((name, codes[0]));
    }
    met
}

/// A card is read by whoever access's check lets read it, by its id and by its key alike, and on a closed board by nobody who holds nothing there, though they reported the card; to them it is as one that is not there. A turn whose attempt has ended reads no card, its own among them.
///
/// Scenario: a guest whom the policy does not list creates the card 1 on `main`, and an engineer the card 2 on `side`; the card 1 is read by each reader of the tests, while both boards are open, once the policy closes `main`, and under a policy that states `side` alone.
///
/// Expected behavior:
/// - while `main` is open, its reporter, the member and each who holds a role there read it, and so does its own turn while its attempt is live; the maintainer of `side`, who holds nothing on `main`, the turn on another card and its own turn once its attempt has ended do not;
/// - once it is closed, the reporter, the member, the maintainer of `side`, the other turn and the ended one do not, and the others do;
/// - where the policy does not state `main`, those five are told the same, and each other is told of the program's own `bug`, in the sentence that this test writes out and with no reason beside it, by the card's id; its key is no card's, since no board has its prefix;
/// - each who does not read it is told so in the words of a card that is not there.
#[tokio::test]
async fn a_card_is_read_by_whoever_may_read_it_on_a_closed_board_as_on_an_open_one() {
    let empty = kept(&["main", "side"]).await;
    let store = empty.store();
    made(&store, 1, "main", &unlisted(0xe014)).await;
    made(&store, 2, "side", &caller()).await;
    let access = Granted::default();

    let open = read(&store, &closing("none"), &access).await;
    let closed = read(&store, &closing("main"), &access).await;
    let mut unstated = closing("none");
    unstated.boards.remove(0);
    let mut by_id = Vec::new();
    for (_, reader) in readers(&access) {
        let named = card(1).to_string();
        let view = given::viewed(&store, (&access, &unstated), &named, &reader).await;
        by_id.push(view);
    }
    empty.remove().await.unwrap();

    let hidden = |read: &[(&'static str, Option<Code>)]| {
        read.iter()
            .filter(|(_, code)| code.is_some())
            .copied()
            .collect::<Vec<_>>()
    };
    let none = Some(Code::NoCard);
    assert_eq!(
        hidden(&open),
        [
            ("a maintainer of side", none),
            ("a turn on another card", none),
            ("its own turn, ended", none),
        ]
    );
    assert_eq!(
        hidden(&closed),
        [
            ("its reporter, a guest", none),
            ("a member", none),
            ("a maintainer of side", none),
            ("a turn on another card", none),
            ("its own turn, ended", none),
        ]
    );
    let codes: Vec<_> = by_id.iter().map(code).collect();
    assert_eq!(codes, [[none; 5], [Some(Code::Bug); 5]].concat());
    let sentence = format!(
        "The card `{}` is on the board `main`, which the policy in force does not state.",
        card(1)
    );
    let unstated = Refusal::new(Code::Bug, &sentence);
    for told in &by_id[5..] {
        assert_eq!(**told.as_ref().unwrap_err(), unstated);
    }
}

/// A card that a newer program wrote on is read as such by whoever reads the cards of its board, and by nobody else, since the program knows its board and nothing more of it.
///
/// Scenario: a guest whom the policy does not list creates the card 1 on `main`, and a newer program writes a line on it; it is read by an engineer, by a member, by a maintainer of `side`, by the guest who reported it, by the turn that works on it and by that turn once its attempt has ended, by its id and by its key: while `main` is open, and once the policy closes it.
///
/// Expected behavior:
/// - while `main` is open, the engineer and the member are refused `newer_card`, and the maintainer of `side` and the guest `no_card`;
/// - once it is closed, the member is refused `no_card` too;
/// - the turn is refused `newer_card` by the card's id, and `no_card` by its key, which does not say whose turn works on it; and once its attempt has ended, `no_card` by both.
#[tokio::test]
async fn a_newer_programs_card_is_read_as_newer_by_whoever_reads_its_boards_cards() {
    let empty = kept(&["main", "side"]).await;
    let store = empty.store();
    made(&store, 1, "main", &unlisted(0xe014)).await;
    empty
        .write_by_hand(ByHand::Line {
            card: Some(card(1)),
            kind: "card.weighed".to_owned(),
            v: NonZeroU16::MIN,
        })
        .await;
    let access = Granted::default();
    let every = readers(&access);
    let readers = [
        "an engineer",
        "a member",
        "a maintainer of side",
        "its reporter, a guest",
        "its own turn",
        "its own turn, ended",
    ]
    .map(|name| &every.iter().find(|(each, _)| *each == name).unwrap().1);

    let mut met = Vec::new();
    for closed in ["none", "main"] {
        let judging = closing(closed);
        let mut told = Vec::new();
        for reader in readers {
            told.push(
                [card(1).to_string(), "PA-1".to_owned()]
                    .map(|named| code_of(&store, (&access, &judging), named, reader)),
            );
        }
        let mut codes = Vec::new();
        for [by_id, by_key] in told {
            codes.push((by_id.await, by_key.await));
        }
        met.push(codes);
    }
    empty.remove().await.unwrap();

    let (newer, none) = (Some(Code::NewerCard), Some(Code::NoCard));
    let own_turn = (newer, none);
    assert_eq!(
        met[0],
        [
            (newer, newer),
            (newer, newer),
            (none, none),
            (none, none),
            own_turn,
            (none, none),
        ]
    );
    assert_eq!(
        met[1],
        [
            (newer, newer),
            (none, none),
            (none, none),
            (none, none),
            own_turn,
            (none, none),
        ]
    );
}

/// Returns the code of what `reader` is refused of the card that `named` names, or none where they read it.
async fn code_of<S: Store>(
    store: &S,
    by: (&Granted, &Judging),
    named: String,
    reader: &Caller,
) -> Option<Code> {
    code(&given::viewed(store, by, &named, reader).await)
}
