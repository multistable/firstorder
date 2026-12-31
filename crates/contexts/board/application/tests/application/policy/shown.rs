// SPDX-License-Identifier: Apache-2.0
//! The policy in force as it is told whole: its files' texts, its number, who is told it, and what is answered where there is none to tell.

use std::collections::BTreeMap;

use access_application::{Asker, Board, Resource, Target, permitted};
use board_infrastructure::testing::Empty;
use firstorder_board_application::{Judging, Sender, Store, keep_policy_files, whole_policy};
use serde_json::{Value, json};
use wire::access::{At, Caller, OrganisationId, Permission, Role};
use wire::board::{ActorId, BoardId};
use wire::policy::{Policy, PolicyWhole, default_board};
use wire::{Code, Refusal};

use crate::commit::code;
use crate::given::{
    Granted, ORGANISATION, board, caller, card, commit, create, files, first_owner, judging, key,
    viewed,
};

/// Returns the organisation of the tests.
fn organisation() -> OrganisationId {
    ORGANISATION.parse().unwrap()
}

/// Returns the laptop of the policy's first owner.
fn owner() -> Caller {
    Caller::Laptop {
        actor: first_owner(),
        role: Role::Owner,
    }
}

/// Returns the whole policy of `store`, as `caller` is answered it under `judging`, where `access` holds the grants.
async fn shown_to<S: Store>(
    store: &S,
    access: &Granted,
    judging: &Judging,
    caller: &Caller,
) -> Result<PolicyWhole, Box<Refusal>> {
    let sender = Sender {
        organisation: &organisation(),
        caller,
    };
    whole_policy(store, access, judging, &sender).await
}

/// Returns the number of the policy that the first owner is answered of `store`, with its files.
async fn told<S: Store>(store: &S) -> (u32, BTreeMap<String, String>) {
    let judging = judging(&["main"]);
    let whole = shown_to(store, &Granted::default(), &judging, &owner()).await;
    let PolicyWhole { number, files } = whole.unwrap();
    (number.get().get(), files)
}

/// The files of the policy are answered as they were written, to the byte, and a file that was never given is not among them.
///
/// Scenario: a policy of four files is kept, whose texts hold a comment above a table and one after a value, white space that means nothing, lines that end with a carriage return too, and a last line that no line feed ends; and the first owner is answered it.
///
/// Expected behavior:
/// - the answer holds the four names, each with the text that was kept, and neither `repositories.toml` nor `limits.toml`.
#[tokio::test]
async fn a_policys_files_are_answered_as_they_were_written() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let boards = files(&["main"]).remove("board.toml").unwrap();
    let written = BTreeMap::from(
        [
            (
                "board.toml",
                format!("# Our one board.\n\n{boards}\n# No line ends here"),
            ),
            (
                "people.toml",
                "# Nobody yet.\r\nperson   =   [ ]\r\n".into(),
            ),
            ("tags.toml", "\t# None.\n[tag]\n\n\n".into()),
            (
                "settings.toml",
                "name = \"Acme\"   # For now, until we agree on one.\n".into(),
            ),
        ]
        .map(|(name, text)| (name.to_owned(), text)),
    );

    keep_policy_files(&store, &written).await.unwrap();
    let (_, answered) = told(&store).await;
    empty.remove().await.unwrap();

    assert_eq!(answered, written);
}

/// The number that is answered is that of the policy kept last, whose files stand beside it, though the caller was read under the policy before it.
///
/// Scenario: the files of the board `main` are kept, then those of the boards `main` and `side`, then the same again; after each, the first owner, judged by the policy 1, is answered the policy.
///
/// Expected behavior:
/// - the first answer is the policy 1 with the first files, and the next two the policy 2 with the second.
#[tokio::test]
async fn the_number_shown_is_the_last_kept() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let (one, two) = (files(&["main"]), files(&["main", "side"]));

    let mut answered = Vec::new();
    for kept in [&one, &two, &two] {
        keep_policy_files(&store, kept).await.unwrap();
        answered.push(told(&store).await);
    }
    empty.remove().await.unwrap();

    assert_eq!(answered, [(1, one), (2, two.clone()), (2, two)]);
}

/// Returns a store that keeps the policy of the open board `main` and the closed board `vault`, with that policy as its callers are judged by it.
async fn closing_vault() -> (Empty, Judging) {
    let mut files = files(&["main", "vault"]);
    let boards = files.remove("board.toml").unwrap();
    assert_eq!(boards.matches("prefix = \"PB\"\n").count(), 1);
    let boards = boards.replace("prefix = \"PB\"\n", "prefix = \"PB\"\nopen = false\n");
    files.insert("board.toml".to_owned(), boards);
    let judging = Judging {
        boards: Policy::read(&files)
            .unwrap()
            .boards
            .in_force(default_board()),
        ..judging(&["main"])
    };
    let empty = Empty::create().await.unwrap();
    keep_policy_files(&empty.store(), &files).await.unwrap();
    (empty, judging)
}

/// Returns the boards of `judging` that `caller` reads: those on which access's check gives them `board.read`, on the grants that `access` holds.
async fn boards_read(access: &Granted, judging: &Judging, caller: &Caller) -> Vec<BoardId> {
    let organisation = organisation();
    let asker = Asker {
        organisation: &organisation,
        caller,
        listed: &judging.listed,
        cites: None,
        board: None,
    };
    let mut read = Vec::new();
    for stated in &judging.boards {
        let resource = Resource {
            organisation: organisation.clone(),
            target: Target::Board(Board {
                id: stated.id.clone(),
                open: stated.open,
            }),
        };
        let judged = permitted(access, (), &asker, &[Permission::BoardRead], &resource).await;
        if judged.unwrap().1.is_ok() {
            read.push(stated.id.clone());
        }
    }
    read
}

/// Whoever is answered the whole policy, of all the default roles, could read each of its files alone, and each board that `board.toml` names, a closed one among them; and anyone else is refused by the name of the first permission that they lack.
///
/// Scenario: the policy states the open board `main` and the closed board `vault`. A person whom it does not list asks for it on their laptop, once for each default role, which they are given alone at the organisation, and once for each default role that is a board's, which they are given alone at `vault`; and each time access's check is asked which boards they read.
///
/// Expected behavior:
/// - each who is answered reads both boards;
/// - `admin` at the organisation is answered, and no other;
/// - `member`, `maintainer`, `engineer` and `viewer` at the organisation are refused `not_permitted` for `member.read`, since `policy.read` they hold; and `reporter` and `guest` there, and each role at `vault`, for `policy.read`.
#[tokio::test]
async fn the_policy_is_shown_to_whoever_reads_each_of_its_files() {
    let vault = At::Board(board("vault"));
    let table = [
        ("admin", At::Organisation, None),
        ("member", At::Organisation, Some("member.read")),
        ("maintainer", At::Organisation, Some("member.read")),
        ("engineer", At::Organisation, Some("member.read")),
        ("viewer", At::Organisation, Some("member.read")),
        ("reporter", At::Organisation, Some("policy.read")),
        ("guest", At::Organisation, Some("policy.read")),
        ("maintainer", vault.clone(), Some("policy.read")),
        ("engineer", vault.clone(), Some("policy.read")),
        ("viewer", vault.clone(), Some("policy.read")),
        ("reporter", vault.clone(), Some("policy.read")),
        ("guest", vault, Some("policy.read")),
    ];
    let (empty, judging) = closing_vault().await;
    let person = Caller::Laptop {
        actor: ActorId::numbered(0xe0ff),
        role: Role::Guest,
    };

    let mut met = Vec::new();
    for (role, at, _) in &table {
        let access = Granted::default();
        access.give(*person.actor(), role, at.clone());
        let answer = shown_to(&empty.store(), &access, &judging, &person).await;
        let read = boards_read(&access, &judging, &person).await;
        met.push((*role, at.clone(), answer.map(|_| read)));
    }
    empty.remove().await.unwrap();

    for (role, at, answer) in &met {
        if let Ok(read) = answer {
            assert_eq!(*read, ["main", "vault"].map(board), "{role} at {at:?}");
        }
    }
    let refused = |refusal: Box<Refusal>| -> Value {
        let refusal = json!(refusal);
        assert_eq!(refusal["code"], "not_permitted", "{refusal}");
        refusal["details"]["permission"].clone()
    };
    let met: Vec<_> = met
        .into_iter()
        .map(|(role, at, answer)| (role, at, answer.err().map(refused)))
        .collect();
    assert_eq!(
        met,
        table.map(|(role, at, lacked)| (role, at, lacked.map(Value::from)))
    );
}

/// An automation is answered the whole policy, which is configuration, a closed board's columns among it, and is given no card by it.
///
/// Scenario: the policy states the open board `main` and the closed board `vault`; an engineer creates a card on `main`; and an automation, which the policy does not list, asks for the policy and reads the card, and access's check is asked which boards it reads.
///
/// Expected behavior:
/// - it is answered the policy 1, whose `board.toml` states `vault`, closed, with its columns;
/// - it reads no board, and the card is `no_card`.
#[tokio::test]
async fn an_automation_is_shown_the_whole_policy_and_given_no_card_by_it() {
    let (empty, judging) = closing_vault().await;
    let (store, access) = (empty.store(), Granted::default());
    let automation = Caller::Automation {
        actor: ActorId::numbered(0xa001),
    };
    let creates = create(1, Some("main"));
    let sent = key("create-1");
    commit(&store, &judging, card(1), &creates, &caller(), &sent, None)
        .await
        .unwrap();

    let whole = shown_to(&store, &access, &judging, &automation).await;
    let read = boards_read(&access, &judging, &automation).await;
    let seen = viewed(&store, (&access, &judging), "PA-1", &automation).await;
    empty.remove().await.unwrap();

    let PolicyWhole { number, files } = whole.unwrap();
    let closed = "id = \"vault\"\nprefix = \"PB\"\nopen = false\nreopen_within_days = 14\ncolumns = [{ name = \"intake\", role = \"intake\" }";
    assert_eq!(number.get().get(), 1);
    assert!(files["board.toml"].contains(closed), "{files:?}");
    assert_eq!(read, Vec::<BoardId>::new());
    assert_eq!(code(&seen), Some(Code::NoCard));
}

/// Where there is no policy to tell, whoever asks for it is told so by a refusal, and never by a policy of no files.
///
/// Scenario: the first owner asks for the policy of a store that keeps none, and then of the same store after its database is removed.
///
/// Expected behavior:
/// - the first is refused `bug`, for the reason `board_corrupt`, in the sentence that every failure of the store's is refused by, and so in none of the store's own;
/// - the second is refused `busy`, for no reason of its own, in a sentence that says to ask again.
#[tokio::test]
async fn a_policy_that_is_not_there_to_tell_is_a_refusal() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let (access, judging) = (Granted::default(), judging(&["main"]));

    let none = shown_to(&store, &access, &judging, &owner()).await;
    empty.remove().await.unwrap();
    let gone = shown_to(&store, &access, &judging, &owner()).await;

    let said = [none, gone].map(|answer| {
        let refusal = json!(answer.unwrap_err());
        ["code", "reason", "message"].map(|part| refusal[part].clone())
    });
    assert_eq!(
        said,
        [
            [
                json!("bug"),
                json!("board_corrupt"),
                json!(
                    "The board's store failed in a way that sending the same again does not mend, which the refusal's `reason` names."
                )
            ],
            [
                json!("busy"),
                json!(null),
                json!(
                    "The store was busy, or its connection went, before what was asked for was read. Ask for it again."
                )
            ],
        ]
    );
}
