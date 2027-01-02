// SPDX-License-Identifier: Apache-2.0
//! What the tests give the board's application: a store on an empty database of the board's shape, with a policy kept; the same policy as a caller holds it; a person who sends commands; the commands; and a stand-in for access's store, which holds the grants that the check reads.

use std::collections::BTreeMap;
use std::future::{Future, ready};
use std::num::{NonZeroU16, NonZeroU32};
use std::str::FromStr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use board_infrastructure::PostgresStore;
use board_infrastructure::testing::{DatabaseRole, Empty, bound_to};
use firstorder_board_application::{
    Addressed, Declared, Judging, MayRead, Sender, Sent, Store, access, follow, keep_policy_files,
};
use wire::Refusal;
use wire::access::{
    At, Caller, Classification, GrantGiven, GrantId, OrganisationId, Role, Surface, To,
};
use wire::board::{
    ActorId, BoardId, CardId, CardView, Command, CommandKey, Comment, CommentId, Committed, Create,
    Pass, PolicyNumber, Seq, TagId,
};
use wire::policy::{Hold, Policy, Stops, default_board};

/// The organisation of every caller of the tests.
pub(crate) const ORGANISATION: &str = "acme";

/// A stand-in for access's store, which no crate of the board's reaches: the grants of the organisation [`ORGANISATION`], given and revoked by the test, at once, whatever unit reads them.
#[derive(Debug, Default)]
pub(crate) struct Granted {
    /// The live grants of each person who holds some.
    live: Mutex<BTreeMap<ActorId, Vec<GrantGiven>>>,
    /// How many times the grants of a person were read.
    asked: AtomicUsize,
}

impl Granted {
    /// Gives `member` the role `role` at `at`.
    pub(crate) fn give(&self, member: ActorId, role: &str, at: At) {
        let given = GrantGiven {
            grant: GrantId::numbered(0xa0),
            to: To::Member(member).into(),
            role: role.parse().unwrap(),
            at: at.into(),
        };
        let mut live = self.live.lock().unwrap();
        live.entry(member).or_default().push(given);
    }

    /// Revokes every grant of `member`.
    pub(crate) fn revoke(&self, member: ActorId) {
        self.live.lock().unwrap().remove(&member);
    }

    /// Returns how many times the grants of a person were read so far, as each asking of the check reads them.
    pub(crate) fn asked(&self) -> usize {
        self.asked.load(Ordering::Relaxed)
    }
}

impl<Unit: Send> access::Grants<Unit> for Granted {
    fn is_of(&self, organisation: &OrganisationId) -> bool {
        organisation.as_str() == ORGANISATION
    }

    fn grants(
        &self,
        unit: Unit,
        member: ActorId,
    ) -> impl Future<Output = Result<(Unit, Vec<GrantGiven>), access::Failure>> + Send {
        self.asked.fetch_add(1, Ordering::Relaxed);
        let live = self.live.lock().unwrap().get(&member).cloned();
        ready(Ok((unit, live.unwrap_or_default())))
    }
}

/// The roles of a board's columns, one column each, as `board.toml` writes them.
const ROLES: [&str; 9] = [
    "intake",
    "waiting_for_yes",
    "waiting_to_start",
    "working",
    "needs_person",
    "awaiting_signoff",
    "landing",
    "done",
    "dropped",
];

/// Returns the files of a policy that states the boards `boards`, each with a column of each role and a prefix of its own, no type, no person and no tag.
pub(crate) fn files(boards: &[&str]) -> BTreeMap<String, String> {
    let columns = ROLES
        .iter()
        .map(|role| format!("{{ name = \"{role}\", role = \"{role}\" }}"))
        .collect::<Vec<_>>()
        .join(", ");
    let board_toml = boards
        .iter()
        .zip('A'..='Z')
        .map(|(id, prefix)| {
            format!(
                "[[board]]\nid = \"{id}\"\nprefix = \"P{prefix}\"\nreopen_within_days = 14\ncolumns = [{columns}]\ntypes = {{}}\n\n"
            )
        })
        .collect::<Vec<_>>()
        .concat();
    BTreeMap::from([
        ("board.toml".to_owned(), board_toml),
        ("people.toml".to_owned(), "person = []\n".to_owned()),
        ("tags.toml".to_owned(), "[tag]\n".to_owned()),
    ])
}

/// Returns an empty database of the board's shape, whose store keeps the policy that states `boards`, as its first.
pub(crate) async fn kept(boards: &[&str]) -> Empty {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let unit = store.begin().await.unwrap();
    let unit = store.lock_policy(unit).await.unwrap();
    let (unit, _) = store.keep_policy(unit, &files(boards)).await.unwrap();
    store.finish(unit).await.unwrap();
    empty
}

/// What the turns of a team may read whose policy lets an investigation read internal data alone, as a build does: none of its words is held.
const INTERNAL_ALONE: MayRead = MayRead {
    build: Classification::Internal,
    investigate: Classification::Internal,
};

/// Returns the policy that states `boards`, the first that the store keeps, as its caller holds it: the person of [`person`] an engineer, and the one of [`first_owner`] its owner; and every turn one that reads internal data alone, so that none of its words is held.
pub(crate) fn judging(boards: &[&str]) -> Judging {
    let policy = Policy::read(&files(boards)).unwrap();
    Judging {
        policy: PolicyNumber::new(NonZeroU32::MIN),
        people: policy.people,
        has_repository: false,
        names: BTreeMap::new(),
        boards: policy.boards.in_force(default_board()),
        tags: BTreeMap::new(),
        engineers: Vec::new(),
        may_read: INTERNAL_ALONE,
        listed: BTreeMap::from([(person(), Role::Engineer), (first_owner(), Role::Owner)]),
        roles: BTreeMap::from([(person(), Role::Engineer), (first_owner(), Role::Owner)]),
        first_owner: Some(first_owner()),
    }
}

/// Returns the tag `paused` as a policy declares it, by its id: a hold of turns and nothing else.
pub(crate) fn paused_tag() -> (TagId, Declared) {
    let declared = Declared {
        group: None,
        setters: Vec::new(),
        route: None,
        card_type: None,
        acceptance: None,
        hold: Some(Hold { what: Stops::Turns }),
        runner: None,
        requires: Vec::new(),
    };
    ("paused".parse().unwrap(), declared)
}

/// Returns `judging` with its board `closed` closed, and every other open: where it states no such board, every one is open.
pub(crate) fn closing(mut judging: Judging, closed: &str) -> Judging {
    for stated in &mut judging.boards {
        stated.open = stated.id != board(closed);
    }
    judging
}

/// Returns an empty database whose store keeps the policy that states `boards` and closes `closed`, one of them, with that policy as its caller holds it.
pub(crate) async fn closed_board(boards: &[&str], closed: &str) -> (Empty, Judging) {
    let mut files = files(boards);
    let id = format!("id = \"{closed}\"\n");
    let stated = files.remove("board.toml").unwrap();
    let (before, entry) = stated.split_once(&id).unwrap();
    let (prefix, rest) = entry.split_once('\n').unwrap();
    let stated = format!("{before}{id}{prefix}\nopen = false\n{rest}");
    files.insert("board.toml".to_owned(), stated);
    let empty = Empty::create().await.unwrap();
    keep_policy_files(&empty.store(), &files).await.unwrap();
    (empty, closing(judging(boards), closed))
}

/// Returns the first owner of the policy, who sends nothing in any test.
pub(crate) fn first_owner() -> ActorId {
    ActorId::numbered(0xe000)
}

/// Returns the person who sends the tests' commands.
pub(crate) fn person() -> ActorId {
    ActorId::numbered(0xe001)
}

/// Returns the person of [`person`], an engineer, on the page.
pub(crate) fn caller() -> Caller {
    Caller::Person {
        actor: person(),
        role: Role::Engineer,
        surface: Surface::Page,
    }
}

/// Returns the card's id numbered `n`.
pub(crate) fn card(n: u8) -> CardId {
    CardId::numbered(n.into())
}

/// Returns the board's id `name`.
pub(crate) fn board(name: &str) -> BoardId {
    BoardId::from_str(name).unwrap()
}

/// Returns the command's key `text`.
pub(crate) fn key(text: &str) -> CommandKey {
    CommandKey::from_str(text).unwrap()
}

/// Returns a create of the card numbered `n` on `board`, or on the policy's one board, which its creator takes at once.
pub(crate) fn create(n: u8, board: Option<&str>) -> Command {
    creation(n, board, Some(true))
}

/// Returns a create of the card numbered `n` on the policy's one board, which its creator does not take.
pub(crate) fn untaken(n: u8) -> Command {
    creation(n, None, None)
}

/// Returns a create of the card numbered `n` on `board`, taken by its creator where `take` says so.
fn creation(n: u8, board: Option<&str>, take: Option<bool>) -> Command {
    Command::Create(Create {
        board: board.map(self::board),
        take,
        ..asked(n)
    })
}

/// Returns what a create of the card numbered `n` says where it leaves out all that it may. It is the one whole create of the tests, which every other changes by its fields.
pub(crate) fn asked(n: u8) -> Create {
    Create {
        id: card(n),
        title: format!("The card {n}"),
        body: None,
        r#type: None,
        priority: None,
        tags: Vec::new(),
        board: None,
        from: None,
        take: None,
        channel: None,
    }
}

/// Returns a comment numbered `n`, for everyone on the card, of the words `body`.
pub(crate) fn comment(n: u8, body: &str) -> Command {
    Command::Comment(Comment {
        comment: comment_id(n),
        body: body.to_owned(),
        to: None,
        private: None,
        reply_to: None,
    })
}

/// Returns the comment numbered `n` that passes the held comment numbered `held` on, in the words `body`, for whom its agent meant them.
pub(crate) fn pass(n: u8, held: u8, body: &str) -> Command {
    Command::Pass(Pass {
        comment: comment_id(n),
        passes: comment_id(held),
        body: body.to_owned(),
        to: None,
        private: None,
    })
}

/// The number past which the comments' ids are numbered, so that a comment's id never meets a card's.
const COMMENTS: u128 = 0xc000;

/// Returns the comment's id numbered `n`, past [`COMMENTS`].
pub(crate) fn comment_id(n: u8) -> CommentId {
    CommentId::numbered(COMMENTS + u128::from(n))
}

/// Commits `command` to `card` under `key`, sent by `caller`, who expects the revision `expect` where it is given, judged by `judging`, where nobody holds a grant but the one that the policy implies.
pub(crate) async fn commit<S: Store>(
    store: &S,
    judging: &Judging,
    card: CardId,
    command: &Command,
    caller: &Caller,
    key: &CommandKey,
    expect: Option<NonZeroU32>,
) -> Result<Committed, Box<Refusal>> {
    let sender = Sender {
        organisation: &ORGANISATION.parse().unwrap(),
        caller,
    };
    let sent = Sent {
        card: &Addressed::Id(card),
        command,
        key,
        expect,
    };
    firstorder_board_application::commit(store, &Granted::default(), judging, &sender, &sent).await
}

/// Commits `command` to `card` under the key `text`, by the person of [`person`], under the policy that states the board `main`, expecting no revision.
pub(crate) async fn sent(
    store: &PostgresStore,
    card: CardId,
    command: &Command,
    text: &str,
) -> Result<Committed, Box<Refusal>> {
    commit(
        store,
        &judging(&["main"]),
        card,
        command,
        &caller(),
        &key(text),
        None,
    )
    .await
}

/// Returns the view of the card that `named` names, by its id or its key, as `caller` reads it under `judging`, where `access` holds the grants.
pub(crate) async fn viewed<S: Store>(
    store: &S,
    (access, judging): (&Granted, &Judging),
    named: &str,
    caller: &Caller,
) -> Result<CardView, Box<Refusal>> {
    let sender = Sender {
        organisation: &ORGANISATION.parse().unwrap(),
        caller,
    };
    firstorder_board_application::view(store, access, judging, &sender, named).await
}

/// Returns the store of `empty` run as the platform's database role.
pub(crate) fn platforms(empty: &Empty) -> PostgresStore {
    PostgresStore::new(bound_to(
        empty.as_role(DatabaseRole::Platform),
        &"test".parse().unwrap(),
    ))
}

/// Returns the log's head, as a follower reads it.
pub(crate) async fn head(store: &PostgresStore) -> Option<Seq> {
    follow(store, None, NonZeroU16::MIN).await.unwrap().head
}
