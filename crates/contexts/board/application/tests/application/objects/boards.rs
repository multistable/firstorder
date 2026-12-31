// SPDX-License-Identifier: Apache-2.0
//! An organisation's boards as objects, as a door reads them from the store: who reads which, by the role that they hold and where they hold it, or by being an automation; what is told of a board that is hidden from its reader, which is nothing; and what a board says of itself.

use firstorder_board_application::{Judging, Store, keep_policy_files};
use serde_json::{Value, json};
use wire::access::{At, Caller, Role};
use wire::board::ActorId;
use wire::object::{BoardSpec, Object};
use wire::{Code, Page, Refusal};

use crate::commit::code;
use crate::given::{
    Granted, board, caller, card, closed_board, closing, commit, create, files, first_owner,
    judging, kept, key, viewed,
};
use crate::objects::reading::{page_by, read_by, stranger};
use crate::objects::written::owner;

/// What a list that holds no board says, whether or not its reader named one to begin after.
const NONE: &str = "No board that the caller may read stands here.";

/// Returns the list of the boards of `store` that `caller` is answered under `judging`, where `access` holds the grants, as JSON writes it.
async fn listed<S: Store>(
    store: &S,
    access: &Granted,
    judging: &Judging,
    caller: &Caller,
) -> Value {
    let page: Result<Page<Object<BoardSpec>>, _> =
        page_by(store, access, judging, caller, None, None).await;
    serde_json::to_value(page.unwrap()).unwrap()
}

/// Returns the board `id` of `store` that `caller` is answered under `judging`, where `access` holds the grants, as JSON writes it, or the refusal.
async fn read<S: Store>(
    store: &S,
    access: &Granted,
    judging: &Judging,
    caller: &Caller,
    id: &str,
) -> Result<Value, Box<Refusal>> {
    let board: Object<BoardSpec> = read_by(store, access, judging, caller, id).await?;
    Ok(serde_json::to_value(board).unwrap())
}

/// Returns the ids of the boards that `page` lists.
fn ids(page: &Value) -> Vec<&str> {
    let boards = page["items"].as_array().unwrap().iter();
    boards.map(|board| board["id"].as_str().unwrap()).collect()
}

/// How a read of one board is answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Told {
    /// With the board.
    Read,
    /// By `not_permitted`, for want of a grant of `board.read` on it, which its maintainer or an admin gives.
    Refused,
    /// By `no_object`.
    Absent,
}

/// Returns which of the three `answer`, to a read of the board `id`, is.
fn told(id: &str, answer: &Result<Value, Box<Refusal>>) -> Told {
    let refusal = match answer {
        Ok(read) => {
            assert_eq!(read["id"], id);
            return Told::Read;
        }
        Err(refusal) => json!(refusal),
    };
    if refusal["code"] == "no_object" {
        return Told::Absent;
    }
    assert_eq!(
        refusal,
        json!({
            "code": "not_permitted",
            "class": "forbidden",
            "message": "This caller may not do this: no grant or relation of theirs gives `board.read` here.",
            "retryable": false,
            "details": {"step": "given", "permission": "board.read", "missing": "grant", "ask": ["maintainer", "admin"]},
        })
    );
    Told::Refused
}

/// A closed board tells whoever holds nothing on it nothing, by a word, a code or a count: a read of it is answered as one of a board that the policy does not state, and the list holds the boards that its reader reads, counts those alone, and says of none that it is left out. Whoever reads no board is listed none, and is not told that there are none.
///
/// Scenario: the policy states the open board `main` and the closed board `vault`. A person whom it does not list is listed the boards, from the first and after `a`, an id that no board has and that stands before both, and reads `main`, `vault`, and `nowhere`, which the policy does not state, once for each default role, which they are given alone at the organisation, and once for each default role that is a board's, which they are given alone at `main` and then at `vault`.
///
/// Expected behavior:
/// - each is listed the boards that this test's own table says, reads those and no other, and is refused `not_permitted` of each other that they see: a guest of each open board, and of the one at which they are a guest; and whoever holds a role at `vault` of `main`;
/// - `vault` is `no_object` to each other, in every byte as `nowhere` is, and what they are listed holds neither its id nor its prefix;
/// - each list counts what it holds and was not cut, and one that holds none says that no board stands there that its reader may read;
/// - the list after `a` is, in every byte, the one from the first: whoever reads no board is not told by it either that there are 0 in all.
#[tokio::test]
async fn a_closed_board_is_answered_as_one_that_is_not_there() {
    use Told::{Absent, Read, Refused};
    let (all, main) = (At::Organisation, At::Board(board("main")));
    let vault = At::Board(board("vault"));
    let table: [(&str, &At, &[&str], Told, Told); 17] = [
        ("admin", &all, &["main", "vault"], Read, Read),
        ("maintainer", &all, &["main", "vault"], Read, Read),
        ("engineer", &all, &["main", "vault"], Read, Read),
        ("reporter", &all, &["main", "vault"], Read, Read),
        ("viewer", &all, &["main", "vault"], Read, Read),
        ("member", &all, &["main"], Read, Absent),
        ("guest", &all, &[], Refused, Absent),
        ("maintainer", &main, &["main"], Read, Absent),
        ("engineer", &main, &["main"], Read, Absent),
        ("reporter", &main, &["main"], Read, Absent),
        ("viewer", &main, &["main"], Read, Absent),
        ("guest", &main, &[], Refused, Absent),
        ("maintainer", &vault, &["vault"], Refused, Read),
        ("engineer", &vault, &["vault"], Refused, Read),
        ("reporter", &vault, &["vault"], Refused, Read),
        ("viewer", &vault, &["vault"], Refused, Read),
        ("guest", &vault, &[], Refused, Refused),
    ];
    let (empty, judging) = closed_board(&["main", "vault"], "vault").await;
    let (store, person) = (empty.store(), stranger());

    let mut met = Vec::new();
    for (role, at, ..) in &table {
        let access = Granted::default();
        access.give(*person.actor(), role, (*at).clone());
        let list = listed(&store, &access, &judging, &person).await;
        let after: Result<Page<Object<BoardSpec>>, _> =
            page_by(&store, &access, &judging, &person, Some("a"), None).await;
        let mut reads = Vec::new();
        for id in ["main", "vault", "nowhere"] {
            reads.push(read(&store, &access, &judging, &person, id).await);
        }
        met.push((list, json!(after.unwrap()), reads));
    }
    empty.remove().await.unwrap();

    for ((role, at, boards, open, closed), (list, after, reads)) in table.iter().zip(&met) {
        let who = format!("{role} at {at:?}");
        let [of_main, of_vault, of_nowhere] = reads.as_slice() else {
            panic!("three reads: {reads:?}");
        };
        assert_eq!(ids(list), *boards, "{who}");
        assert_eq!(
            [&list["count"], &list["total"], &list["truncated"]],
            [&json!(boards.len()), &json!(boards.len()), &json!(false)],
            "{who}"
        );
        let said = boards.is_empty().then(|| json!(NONE));
        assert_eq!(list.get("guidance"), said.as_ref(), "{who}");
        assert_eq!(after, list, "{who}");
        assert_eq!(told("main", of_main), *open, "{who}");
        assert_eq!(told("vault", of_vault), *closed, "{who}");
        assert_eq!(told("nowhere", of_nowhere), Absent, "{who}");
        if *closed == Absent {
            assert_eq!(json!(of_vault), json!(of_nowhere), "{who}");
            let list = list.to_string();
            assert!(!list.contains("vault") && !list.contains("PB"), "{list}");
        }
    }
}

/// Whoever the policy lists reads every board, a closed one among them, by the grant that their role there implies.
///
/// Scenario: the policy states the open board `main` and the closed board `vault`, and lists an owner, an engineer and a reporter; each is listed the boards and reads `vault`, with no grant kept.
///
/// Expected behavior:
/// - each is listed both boards, and reads `vault`.
#[tokio::test]
async fn whoever_the_policy_lists_reads_every_board() {
    let (empty, mut judging) = closed_board(&["main", "vault"], "vault").await;
    let (store, access) = (empty.store(), Granted::default());
    let reporter = ActorId::numbered(0xe002);
    judging.listed.insert(reporter, Role::Reporter);
    judging.roles.insert(reporter, Role::Reporter);
    let reporter = Caller::Laptop {
        actor: reporter,
        role: Role::Reporter,
    };

    let mut met = Vec::new();
    for person in [&owner(), &caller(), &reporter] {
        let list = listed(&store, &access, &judging, person).await;
        let vault = read(&store, &access, &judging, person, "vault").await;
        met.push((list, told("vault", &vault)));
    }
    empty.remove().await.unwrap();

    for (list, vault) in &met {
        assert_eq!((ids(list), *vault), (vec!["main", "vault"], Told::Read));
    }
}

/// An automation reads every board as it is configured, a closed one among them, since it may change what a board is, and by that it is given no card of one.
///
/// Scenario: the policy states the open board `main` and the closed board `vault`; an engineer creates a card on `main`; and an automation, which the policy does not list and to which no grant is kept, is listed the boards, reads `vault` and `nowhere`, which the policy does not state, and reads the card.
///
/// Expected behavior:
/// - it is listed both boards, two in all, and reads `vault`, which says that it is closed;
/// - `nowhere` is `no_object`;
/// - the card is `no_card`.
#[tokio::test]
async fn an_automation_reads_every_board_as_it_is_configured_and_no_card() {
    let (empty, judging) = closed_board(&["main", "vault"], "vault").await;
    let (store, access) = (empty.store(), Granted::default());
    let automation = Caller::Automation {
        actor: ActorId::numbered(0xa001),
    };
    let creates = create(1, Some("main"));
    let sent = key("create-1");
    commit(&store, &judging, card(1), &creates, &caller(), &sent, None)
        .await
        .unwrap();

    let list = listed(&store, &access, &judging, &automation).await;
    let vault = read(&store, &access, &judging, &automation, "vault").await;
    let nowhere = read(&store, &access, &judging, &automation, "nowhere").await;
    let seen = viewed(&store, (&access, &judging), "PA-1", &automation).await;
    empty.remove().await.unwrap();

    assert_eq!(ids(&list), ["main", "vault"]);
    assert_eq!(list["total"], 2);
    assert_eq!(vault.unwrap()["spec"]["open"], false);
    assert_eq!(told("nowhere", &nowhere), Told::Absent);
    assert_eq!(code(&seen), Some(Code::NoCard));
}

/// A page tells of the boards that its reader reads as though there were no other: in what it holds, in how many there are in all, and in where the next begins.
///
/// Scenario: the policy states the boards `alpha`, `vault` and `web`, of which `vault` is closed; a person who holds the role `member` at the organisation is listed them one at a time: from the first, after `alpha`, and after `vault`, whose id they guess; and then all after `web`.
///
/// Expected behavior:
/// - the first page holds `alpha`, and was cut: its `after` is `alpha`, and more of the 2 stand after it;
/// - the page after `alpha` holds `web`, and so does the one after `vault`, each of 2 in all, neither cut;
/// - the last holds none, and says that of the 2 none stands after `web`.
#[tokio::test]
async fn a_page_of_the_boards_counts_those_that_its_reader_reads_alone() {
    let (empty, judging) = closed_board(&["alpha", "vault", "web"], "vault").await;
    let (store, access, person) = (empty.store(), Granted::default(), stranger());
    access.give(*person.actor(), "member", At::Organisation);

    let mut pages = Vec::new();
    for after in [None, Some("alpha"), Some("vault"), Some("web")] {
        let page: Result<Page<Object<BoardSpec>>, _> =
            page_by(&store, &access, &judging, &person, after, Some(1)).await;
        pages.push(serde_json::to_value(page.unwrap()).unwrap());
    }
    empty.remove().await.unwrap();

    let said: Vec<Value> = pages
        .iter()
        .map(|page| {
            json!([
                ids(page),
                page["total"],
                page["truncated"],
                page["after"],
                page["guidance"]
            ])
        })
        .collect();
    assert_eq!(
        said,
        [
            json!([
                ["alpha"],
                2,
                true,
                "alpha",
                "More of the 2 stand after these."
            ]),
            json!([["web"], 2, false, null, null]),
            json!([["web"], 2, false, null, null]),
            json!([
                [],
                2,
                false,
                null,
                "Of the 2 in all, none stands after `web`."
            ]),
        ]
    );
}

/// A board is read as its entry of the policy says it, and never as more than that: each value that the entry leaves out is in the defaults, with where it comes from, and not in the spec. One that the policy hides is listed as any other, since the list is the configuration.
///
/// Scenario: the policy states `ops`, whose entry gives its name, `Operations`, and that it is hidden, and `web`, whose entry gives its id alone; the first owner reads each, and is listed them.
///
/// Expected behavior:
/// - `ops` is what this test writes out: an etag that is the digest of the object's canonical text, as `shasum` works it out, generation 1, no manager, a spec of its name and that it is hidden, the five other values in force as defaults from `binary`, its prefix the letters of its id, and a status that observed generation 1;
/// - `web` has an empty spec, and its name in force is its id, `web`, as it is;
/// - the list holds the two as they are read.
#[tokio::test]
async fn a_board_is_read_as_its_entry_says_it() {
    let mut files = files(&["main"]);
    let boards = "[[board]]\nid = \"ops\"\nname = \"Operations\"\nhidden = true\n\n[[board]]\nid = \"web\"\n";
    files.insert("board.toml".to_owned(), boards.to_owned());
    let empty = kept(&["main"]).await;
    let (store, access, judging) = (empty.store(), Granted::default(), judging(&["ops", "web"]));
    keep_policy_files(&store, &files).await.unwrap();

    let ops = read(&store, &access, &judging, &owner(), "ops").await;
    let web = read(&store, &access, &judging, &owner(), "web").await;
    let list = listed(&store, &access, &judging, &owner()).await;
    empty.remove().await.unwrap();

    let (ops, web) = (ops.unwrap(), web.unwrap());
    let from_binary = |value: Value| json!({"value": value, "from": "binary"});
    assert_eq!(
        ops,
        json!({
            "id": "ops",
            "etag": "1cfd1c65b36384719df3d6899d169e60bc9c0282fb7b12293978ae8d78bef35a",
            "generation": 1,
            "spec": {"name": "Operations", "hidden": true},
            "defaults": {
                "prefix": from_binary(json!("OPS")),
                "open": from_binary(json!(true)),
                "columns": from_binary(json!([
                    {"name": "Triage", "role": "intake"},
                    {"name": "Backlog", "role": "waiting_for_yes"},
                    {"name": "Todo", "role": "waiting_to_start"},
                    {"name": "In Progress", "role": "working"},
                    {"name": "Needs Input", "role": "needs_person"},
                    {"name": "Awaiting Sign-off", "role": "awaiting_signoff"},
                    {"name": "Releasing", "role": "landing"},
                    {"name": "Done", "role": "done"},
                    {"name": "Canceled", "role": "dropped"},
                ])),
                "types": from_binary(json!({
                    "change": {"gated": true},
                    "question": {"gated": false},
                })),
                "reopen_within_days": from_binary(json!(14)),
            },
            "status": {"observed": 1, "conditions": []},
        })
    );
    assert_eq!(web["spec"], json!({}));
    assert_eq!(web["defaults"]["name"], from_binary(json!("web")));
    assert_eq!(list["items"], json!([ops, web]));
}

/// A board that the policy which judges a request does not state is closed to its caller, though the policy that is answered, kept since, states it and leaves it open.
///
/// Scenario: a policy of the boards `main` and `side`, both open, is kept, and the callers are judged by one that states `main` alone: a member at the organisation, and the first owner. Each is listed the boards and reads `side`.
///
/// Expected behavior:
/// - the member is listed `main` alone, one in all, and `side` is `no_object`;
/// - the first owner is listed both, and reads `side`.
#[tokio::test]
async fn a_board_that_the_judging_policy_does_not_state_is_closed_to_its_caller() {
    let empty = kept(&["main", "side"]).await;
    let (store, access, person) = (empty.store(), Granted::default(), stranger());
    let judging = closing(judging(&["main"]), "none");
    access.give(*person.actor(), "member", At::Organisation);

    let mut met = Vec::new();
    for reader in [&person, &owner()] {
        let list = listed(&store, &access, &judging, reader).await;
        let side = read(&store, &access, &judging, reader, "side").await;
        met.push((list, told("side", &side)));
    }
    empty.remove().await.unwrap();

    let said: Vec<_> = met
        .iter()
        .map(|(list, side)| (ids(list), &list["total"], *side))
        .collect();
    assert_eq!(
        said,
        [
            (vec!["main"], &json!(1), Told::Absent),
            (vec!["main", "side"], &json!(2), Told::Read),
        ]
    );
}

/// An address that names no board is refused in one text, whatever it is that it names.
///
/// Scenario: the first owner, who reads every board, reads `missing`, which no board is, a text that is no id, the prefix of a board, and the empty text.
///
/// Expected behavior:
/// - each is refused `no_object`, in the one sentence that this test writes out, and with nothing more.
#[tokio::test]
async fn an_address_that_names_no_board_is_refused_in_one_text() {
    let empty = kept(&["main"]).await;
    let (store, access, judging) = (empty.store(), Granted::default(), judging(&["main"]));
    let reader = owner();
    assert_eq!(*reader.actor(), first_owner());

    let mut refused = Vec::new();
    for id in ["missing", "No Id", "PA", ""] {
        let answer = read(&store, &access, &judging, &reader, id).await;
        refused.push(json!(answer.unwrap_err()));
    }
    empty.remove().await.unwrap();

    let one = json!({
        "code": "no_object",
        "class": "not_found",
        "message": "The address names no object of its collection that the caller may see.",
        "retryable": false,
    });
    assert_eq!(refused, vec![one; 4]);
}
