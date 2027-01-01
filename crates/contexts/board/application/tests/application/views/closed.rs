// SPDX-License-Identifier: Apache-2.0
//! Who reads a card, by its id and by its key, as access's check says it for a command to it: on an open board and on one that the policy closes, where a newer program wrote on it, and where a line of it does not read. Whoever may not read it is answered in the words of a card that is not there.

use std::num::NonZeroU16;

use board_infrastructure::PostgresStore;
use board_ports::suite::{ByHand, Stores as _};
use firstorder_board_application::{Judging, Store};
use wire::access::{At, Caller, Kind, Role, Surface, Turn};
use wire::board::{ActorId, Command, Create, GREATEST_EXACT};
use wire::{Code, Refusal};

use crate::commit::code;
use crate::given::{
    self, Granted, asked, board, caller, card, closing, comment, commit, first_owner, kept, key,
    sent,
};

/// Returns a person on the page, numbered `n`, whom no policy here lists.
fn unlisted(n: u128) -> Caller {
    Caller::Person {
        actor: ActorId::numbered(n),
        role: Role::Guest,
        surface: Surface::Page,
    }
}

/// Creates the card numbered `n` on `on`, by `caller`.
async fn made(store: &PostgresStore, n: u8, on: &str, caller: &Caller) {
    let create = Command::Create(Create {
        board: Some(board(on)),
        ..asked(n)
    });
    let judging = closing(given::judging(&["main", "side"]), "none");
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
            number: wire::flow::TurnNumber::FIRST,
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

    let open = read(
        &store,
        &closing(given::judging(&["main", "side"]), "none"),
        &access,
    )
    .await;
    let closed = read(
        &store,
        &closing(given::judging(&["main", "side"]), "main"),
        &access,
    )
    .await;
    let mut unstated = closing(given::judging(&["main", "side"]), "none");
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

/// A read of a card asks the check as often of one that is hidden from its reader as of one that is not there, whichever way it is named, so that neither the answer nor the program's log of refusals tells the two apart.
///
/// Scenario: the policy closes `main`, and an engineer creates the card 1 there; the maintainer of `side` reads it by its id and by its key; then the card 9, by its id, the key `PA-9` of the closed board, and `XX-1`, whose prefix no board has.
///
/// Expected behavior:
/// - each of the five is refused `no_card`, and the grants of its reader were read once for each.
#[tokio::test]
async fn a_hidden_card_is_asked_of_the_check_as_one_that_is_not_there() {
    let empty = kept(&["main", "side"]).await;
    let store = empty.store();
    made(&store, 1, "main", &caller()).await;
    let judging = closing(given::judging(&["main", "side"]), "main");
    let access = Granted::default();
    let reader = unlisted(0xe019);
    access.give(*reader.actor(), "maintainer", At::Board(board("side")));

    let mut met = Vec::new();
    for named in [
        card(1).to_string(),
        "PA-1".to_owned(),
        card(9).to_string(),
        "PA-9".to_owned(),
        "XX-1".to_owned(),
    ] {
        let before = access.asked();
        let view = given::viewed(&store, (&access, &judging), &named, &reader).await;
        met.push((code(&view), access.asked() - before));
    }
    empty.remove().await.unwrap();

    assert_eq!(met, [(Some(Code::NoCard), 1); 5]);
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
        let judging = closing(given::judging(&["main", "side"]), closed);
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

/// A card that holds a line which does not read is a `bug` to whoever reads the cards of its board, and to anybody else as one that is not there, by its id and by its key, though they reported it: nobody is told by a card's id that it holds such a line, or that it is there, but who may read it.
///
/// Scenario: a guest whom the policy does not list creates the card 1 on `main`, and the words of its one line are spoilt by hand; it is read by each reader of the tests, by its id and by its key, while `main` is open, and once the policy closes it.
///
/// Expected behavior:
/// - while `main` is open, the member and each who holds a role there are refused `bug`, and the guest who reported it, the maintainer of `side`, the turn on another card and its own turn once its attempt has ended `no_card`, in the words of a card that is not there;
/// - once it is closed, the member is refused `no_card` too;
/// - its own turn is refused `bug` by the card's id, and `no_card` by its key, which does not say whose turn works on it.
#[tokio::test]
async fn a_card_that_holds_an_unread_line_is_a_bug_to_whoever_reads_its_boards_cards_alone() {
    let empty = kept(&["main", "side"]).await;
    let store = empty.store();
    made(&store, 1, "main", &unlisted(0xe014)).await;
    let spoilt = ByHand::Payload(1, "swordfish".to_owned());
    empty.write_by_hand(spoilt).await;
    let access = Granted::default();
    let readers = readers(&access);

    let mut met = Vec::new();
    for closed in ["none", "main"] {
        let judging = closing(given::judging(&["main", "side"]), closed);
        for (name, reader) in &readers {
            let mut told = Vec::new();
            for (named, missing) in [
                (card(1).to_string(), card(9).to_string()),
                ("PA-1".to_owned(), "PA-9".to_owned()),
            ] {
                let by = (&access, &judging);
                let none = given::viewed(&store, by, &missing, reader).await;
                let none = none.unwrap_err().to_string().replace(&missing, &named);
                let refused = given::viewed(&store, by, &named, reader).await.unwrap_err();
                told.push((refused.code() == Code::Bug, refused.to_string() == none));
            }
            met.push((closed, *name, told[0], told[1]));
        }
    }
    empty.remove().await.unwrap();

    // Whether it is a `bug`, and whether it is as a card that is not there.
    let (bug, none) = ((true, false), (false, true));
    assert_eq!(
        met,
        [
            ("none", "its reporter, a guest", none, none),
            ("none", "a member", bug, bug),
            ("none", "a maintainer of side", none, none),
            ("none", "a turn on another card", none, none),
            ("none", "its own turn, ended", none, none),
            ("none", "a viewer of main", bug, bug),
            ("none", "an admin by a grant", bug, bug),
            ("none", "an engineer", bug, bug),
            ("none", "the first owner's laptop", bug, bug),
            ("none", "its own turn", bug, none),
            ("main", "its reporter, a guest", none, none),
            ("main", "a member", none, none),
            ("main", "a maintainer of side", none, none),
            ("main", "a turn on another card", none, none),
            ("main", "its own turn, ended", none, none),
            ("main", "a viewer of main", bug, bug),
            ("main", "an admin by a grant", bug, bug),
            ("main", "an engineer", bug, bug),
            ("main", "the first owner's laptop", bug, bug),
            ("main", "its own turn", bug, none),
        ]
    );
}

/// A card that holds an unread line is judged by the board that the store keeps of it beside its lines, and by none of its lines, so that it is answered alike by its id and by its key, though the unread line is its first, or its only one, and holds no number that a line has. Where the store keeps no board's id there, no key names the card, nobody can say who reads it, and it is there to nobody.
///
/// Scenario: an engineer creates the card 3 on `side`, and then the cards 1 and 2 on `main`, and comments on the card 2; the numbers of the creations of those two, the log's second and third lines, are set by hand past the greatest. The engineer, and a guest whom the policy does not list, read each of the two by its id and by its key; then the board that the store keeps of the card 1 is set by hand to the empty text, which is no board's id, and both read that card again.
///
/// Expected behavior:
/// - of each card, by its id and by its key, the engineer is refused `bug`, and the guest `no_card`;
/// - of the card 1, once the store keeps no board's id of it, each is refused `no_card`, by its id and by its key.
#[tokio::test]
async fn a_card_that_holds_an_unread_line_is_judged_by_the_board_that_the_store_keeps_of_it() {
    let empty = kept(&["main", "side"]).await;
    let store = empty.store();
    for (n, on) in [(3, "side"), (1, "main"), (2, "main")] {
        made(&store, n, on, &caller()).await;
    }
    sent(&store, card(2), &comment(1, "Seen."), "seen")
        .await
        .unwrap();
    for (seq, past) in [(2, 1), (3, 2)] {
        let numberless = ByHand::Seq(seq, GREATEST_EXACT + past);
        empty.write_by_hand(numberless).await;
    }
    let access = Granted::default();
    let judging = closing(given::judging(&["main", "side"]), "none");
    let by = (&access, &judging);

    let mut met = Vec::new();
    for (n, key) in [(1, "PA-1"), (2, "PA-2")] {
        met.push(told_of(&store, by, n, key).await);
    }
    empty
        .kept(
            "INSERT INTO boards (org, id, next_number) VALUES ('test', '', 2);
            UPDATE cards SET board = ''
            WHERE org = 'test' AND id = '00000000-0000-0000-0000-000000000001'",
        )
        .await
        .unwrap();
    let boardless = told_of(&store, by, 1, "PA-1").await;
    empty.remove().await.unwrap();

    let (bug, none) = (Some(Code::Bug), Some(Code::NoCard));
    assert_eq!(met, [[bug, bug, none, none]; 2]);
    assert_eq!(boardless, [none; 4]);
}

/// Returns the code of what an engineer, and then a guest whom the policy does not list, is refused of the card numbered `n`, by its id and then by `key`, its key.
async fn told_of<S: Store>(
    store: &S,
    by: (&Granted, &Judging),
    n: u8,
    key: &str,
) -> [Option<Code>; 4] {
    let (engineer, guest) = (caller(), unlisted(0xe014));
    let id = card(n).to_string();
    [
        code_of(store, by, id.clone(), &engineer).await,
        code_of(store, by, key.to_owned(), &engineer).await,
        code_of(store, by, id, &guest).await,
        code_of(store, by, key.to_owned(), &guest).await,
    ]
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
