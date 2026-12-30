// SPDX-License-Identifier: Apache-2.0
//! Two organisations' commands on one database, in any order: each organisation's are answered, and leave its log, its cards and its policy, as they do where it runs alone.
//!
//! The commands are drawn, from a seed that is the same in every run, over ids, keys, addresses and a capped tag that the two organisations share, so that what one keeps has the name of what the other keeps. An organisation runs alone on a database that holds no row of the other's: on one that held some, what one reads of the other's would show in both runs, and compare equal.

use std::collections::{BTreeMap, BTreeSet};
use std::num::{NonZeroU16, NonZeroU32};

use board_domain::Route;
use board_infrastructure::PostgresStore;
use board_infrastructure::testing::{DatabaseRole, Empty};
use board_ports::KeptPolicy;
use board_ports::suite::Stores;
use firstorder_board_application::{
    Declared, Failure, Followed, Judging, Read, Replay, Store, follow, linked,
};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;
use proptest::strategy::ValueTree;
use proptest::test_runner::TestRunner;
use serde_json::json;
use wire::access::{Caller, OrganisationId, Role as PersonRole, Surface};
use wire::board::{
    ActorId, CardId, Command, Committed, Create, Link, LinkId, Move, Role, Target, Unlink,
};
use wire::{Refusal, Time};

use crate::act::split;
use crate::given::{asked, board, card, comment, commit, files, first_owner, judging, key, person};

/// How many cases each test draws and runs.
const CASES: usize = 2;

/// The kinds of command that a case draws, by their names.
const KINDS: [&str; 6] = ["create", "comment", "move", "split", "link", "unlink"];

/// The tag that brings one card a day at most.
pub(super) const CAPPED: &str = "import";

/// The address that a link points at, where it points at one.
const ADDRESS: &str = "https://example.com/threads/1";

/// The greatest number that a card's id has in a case, of a card created or of a split's piece.
const LAST_CARD: u8 = 4;

/// What empties the board's tables, but its history of migrations, before a run: a table whose rows name another's comes before it. It deletes the few rows that a run keeps, which takes less time than to truncate the tables.
const EMPTIED: &str = "DELETE FROM links; DELETE FROM events; DELETE FROM cards; DELETE FROM boards; DELETE FROM head; DELETE FROM policies; DELETE FROM keys; DELETE FROM inbox; DELETE FROM arrivals";

/// Which of the two organisations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Whose {
    /// The first, `alpha`.
    First,
    /// The other, `beta`.
    Other,
}

impl Whose {
    /// Both.
    const BOTH: [Self; 2] = [Self::First, Self::Other];

    /// Returns the organisation's id.
    fn id(self) -> OrganisationId {
        match self {
            Self::First => "alpha",
            Self::Other => "beta",
        }
        .parse()
        .unwrap()
    }

    /// Returns the boards that each of the organisation's policies states, in the order that it keeps them, the last in force: the two organisations' first policies differ, and the other keeps a second.
    const fn policies(self) -> &'static [&'static [&'static str]] {
        match self {
            Self::First => &[&["main"]],
            Self::Other => &[&["main", "side"], &["side", "main"]],
        }
    }
}

/// A command of a case, before it is known which organisation sends it.
#[derive(Clone, Debug)]
struct Sent {
    /// Its kind, one of [`KINDS`].
    kind: &'static str,
    /// The number of its key among those of its kind.
    key: u8,
    /// Who sends it, an engineer.
    actor: ActorId,
    /// The number of the card that it is sent to.
    card: u8,
    /// The command.
    command: Command,
}

/// A step of a case: an organisation, and the command that it sends.
type Step = (Whose, Sent);

/// What an organisation's commands were answered, and what they left, as its store reads it.
#[derive(Debug)]
struct Left {
    /// The answer of each of its commands, in order.
    answers: Vec<Result<Committed, Box<Refusal>>>,
    /// Its log's lines, and its head.
    followed: Followed,
    /// Each card, by its id.
    cards: Vec<Option<Read>>,
    /// The cards of the board `main` numbered 1 to 3.
    numbered: Vec<Option<Read>>,
    /// The cards that hold a link to [`ADDRESS`].
    linked: Vec<CardId>,
    /// Its policy in force.
    policy: Option<KeptPolicy>,
    /// What a replay of its log finds.
    replay: Replay,
}

/// A case as it ran.
struct Ran {
    /// Its steps, in order.
    steps: Vec<Step>,
    /// What each organisation was left where both ran on one database.
    together: BTreeMap<Whose, Left>,
    /// What each was left where it ran alone.
    alone: BTreeMap<Whose, Left>,
}

/// An organisation's commands are answered, and its log, its cards and its policy in force stand, as they do where it runs alone, in whatever order another organisation's commands fall between them.
///
/// Scenario: some cases, drawn from one seed, each of two organisations whose first policies differ and of which the other keeps a second. Each creates its card 1, and then sends commands of six kinds, creates (some with a tag that brings one card a day at most, and some grown out of the card 1), comments, moves, splits, links and unlinks, by one of two engineers; the two organisations share the cards' ids, the links' ids, the keys, the engineers and the tag, and their commands fall in a drawn order. Each case runs three times, all by one fixed clock: both organisations together on one database, and each of them alone on another, which is emptied before each; with the store run as the callers' database role, one that a row rule binds.
///
/// Expected behavior:
/// - each organisation's commands are answered together as they are alone, each commit and each refusal;
/// - its log's lines and its head, each card by its id and by its number, the cards linked to an address and its policy in force are together as they are alone;
/// - a replay of its log together finds what it finds alone, and no card that drifted;
/// - over all cases, each organisation commits a command of each kind, a command is refused, and in one case each organisation holds a card 1.
#[tokio::test]
async fn a_commands_answer_and_its_organisations_log_are_as_where_it_runs_alone() {
    assert_each_is_as_where_it_runs_alone(DatabaseRole::Callers).await;
}

/// An organisation's commands are answered, and its log, its cards and its policy in force stand, as they do where it runs alone, by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the cases of the test above, each run three times as there, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each organisation's commands are answered together as they are alone, each commit and each refusal;
/// - its log's lines and its head, each card by its id and by its number, the cards linked to an address and its policy in force are together as they are alone;
/// - a replay of its log together finds what it finds alone, and no card that drifted;
/// - over all cases, each organisation commits a command of each kind, a command is refused, and in one case each organisation holds a card 1.
#[tokio::test]
async fn a_commands_answer_and_its_organisations_log_are_as_where_it_runs_alone_as_the_migrations_database_role()
 {
    assert_each_is_as_where_it_runs_alone(DatabaseRole::Migrations).await;
}

/// Draws the cases, runs each with both organisations together and with each alone, the store run as `role`, and asserts that each organisation is answered and left the same, and that the cases hold what they are drawn for.
async fn assert_each_is_as_where_it_runs_alone(role: DatabaseRole) {
    let made = || Box::pin(Empty::create_as(role));
    let (shared, apart) = tokio::try_join!(made(), made()).unwrap();
    let mut runner = TestRunner::deterministic();
    let mut ran = Vec::new();
    for _ in 0..CASES {
        let steps = steps().new_tree(&mut runner).unwrap().current();
        let each_alone = async {
            let mut alone = run(&apart, &[Whose::First], &steps).await;
            alone.extend(run(&apart, &[Whose::Other], &steps).await);
            alone
        };
        // The two are databases of their own, so the runs are at once, for the time that it saves.
        let (together, alone) = tokio::join!(run(&shared, &Whose::BOTH, &steps), each_alone);
        ran.push(Ran {
            steps,
            together,
            alone,
        });
    }
    let gone = |empty: Empty| Box::pin(empty.remove());
    tokio::try_join!(gone(shared), gone(apart)).unwrap();

    for case in &ran {
        for whose in Whose::BOTH {
            let (together, alone) = (&case.together[&whose], &case.alone[&whose]);
            assert_same(whose, together, alone, &told(&case.steps));
        }
    }
    assert_cases_are_not_empty(&ran);
}

/// Asserts that the organisation `whose` was answered and left `together` as it was `alone`, in the case that `case` tells.
fn assert_same(whose: Whose, together: &Left, alone: &Left, case: &str) {
    let of = |what: &str| format!("{what} of {whose:?}, together and alone, in the case:\n{case}");
    assert_eq!(together.answers, alone.answers, "{}", of("the answers"));
    assert_eq!(together.followed, alone.followed, "{}", of("the log"));
    assert_eq!(together.cards, alone.cards, "{}", of("the cards"));
    assert_eq!(
        together.numbered,
        alone.numbered,
        "{}",
        of("the cards by number")
    );
    assert_eq!(together.linked, alone.linked, "{}", of("the linked cards"));
    assert_eq!(together.policy, alone.policy, "{}", of("the policy"));
    assert_eq!(together.replay, alone.replay, "{}", of("the replay"));
    assert_eq!(
        together.replay.drifted,
        Vec::new(),
        "{}",
        of("the drifted cards")
    );
}

/// Asserts that the cases `ran`, each with what its organisations were left together, hold what they are drawn for, since two runs that keep nothing compare equal: over them all, each organisation committed a command of each kind, and a command was refused; and in one of them, each organisation holds a card 1.
fn assert_cases_are_not_empty(ran: &[Ran]) {
    let mut committed = BTreeSet::new();
    let mut refused = 0;
    let mut both_hold_the_card_1 = 0;
    for case in ran {
        for (whose, left) in &case.together {
            let sent = case.steps.iter().filter(|(sender, _)| sender == whose);
            for ((_, sent), answer) in sent.zip(&left.answers) {
                match answer {
                    Ok(_) => {
                        committed.insert((*whose, sent.kind));
                    }
                    Err(_) => refused += 1,
                }
            }
        }
        if case.together.values().all(|left| left.cards[0].is_some()) {
            both_hold_the_card_1 += 1;
        }
    }
    let every: BTreeSet<_> = Whose::BOTH
        .into_iter()
        .flat_map(|whose| KINDS.map(|kind| (whose, kind)))
        .collect();
    assert_eq!(committed, every, "the kinds that each organisation commits");
    assert!(refused > 0, "no command is refused");
    assert!(both_hold_the_card_1 > 0, "no case has two cards 1");
}

/// Returns `steps`, in order, one to a line, as a failure tells its case.
fn told(steps: &[Step]) -> String {
    steps.iter().fold(String::new(), |told, step| {
        let (whose, sent) = step;
        format!("{told}{whose:?}: {sent:?}\n")
    })
}

/// Runs those of `steps` that `organisations` send, in order, on `empty`, emptied first, each organisation's policies kept before them, and returns what each organisation was answered and left. Every unit takes one fixed time, so that whole lines compare.
async fn run(empty: &Empty, organisations: &[Whose], steps: &[Step]) -> BTreeMap<Whose, Left> {
    empty.kept(EMPTIED).await.unwrap();
    let at: Time = serde_json::from_value(json!("2026-12-21T00:00:00Z")).unwrap();
    let mut left = BTreeMap::new();
    let mut running = BTreeMap::new();
    for whose in organisations {
        let store = empty.fixed_of(&whose.id(), at);
        let judging = policies_kept(&store, *whose).await;
        running.insert(*whose, (store, judging, Vec::new()));
    }
    for (whose, sent) in steps {
        let Some((store, judging, answers)) = running.get_mut(whose) else {
            continue;
        };
        let caller = Caller::Person {
            actor: sent.actor,
            role: PersonRole::Engineer,
            surface: Surface::Page,
        };
        let key = key(&format!("{}-{}", sent.kind, sent.key));
        answers.push(
            commit(
                store,
                judging,
                card(sent.card),
                &sent.command,
                &caller,
                &key,
                None,
            )
            .await,
        );
    }
    for (whose, (store, _, answers)) in running {
        let read = read(&store, answers).await.unwrap_or_else(|failure| {
            panic!("{whose:?} is not read, {failure:?}:\n{}", told(steps))
        });
        left.insert(whose, read);
    }
    left
}

/// Keeps the policies of the organisation `whose` in its `store`, and returns the last as its caller holds it, with the tag [`CAPPED`] declared and the two engineers.
async fn policies_kept(store: &PostgresStore, whose: Whose) -> Judging {
    let mut last = None;
    for boards in whose.policies() {
        let unit = store.begin().await.unwrap();
        let unit = store.lock_policy(unit).await.unwrap();
        let (unit, number) = store.keep_policy(unit, &files(boards)).await.unwrap();
        store.finish(unit).await.unwrap();
        last = Some((number, boards));
    }
    let (policy, boards) = last.unwrap();
    let mut judging = judging(boards);
    judging.policy = policy;
    judging.roles.insert(second(), PersonRole::Engineer);
    judging.listed.insert(second(), PersonRole::Engineer);
    judging.tags.insert(CAPPED.parse().unwrap(), capped());
    judging
}

/// Returns what the organisation of `store` was left by the commands that `answers` answered, or the first failure of the store that reads it.
async fn read(
    store: &PostgresStore,
    answers: Vec<Result<Committed, Box<Refusal>>>,
) -> Result<Left, Failure> {
    let mut cards = Vec::new();
    for n in 1..=LAST_CARD {
        cards.push(store.read_card(card(n)).await?);
    }
    let mut numbered = Vec::new();
    for n in 1..=3 {
        let number = NonZeroU32::new(n).unwrap();
        numbered.push(store.read_numbered(&board("main"), number).await?);
    }
    let (_, policy) = store.policy(store.begin().await?).await?;
    Ok(Left {
        answers,
        followed: follow(store, None, NonZeroU16::MAX).await?,
        cards,
        numbered,
        linked: linked(store, ADDRESS).await?,
        policy,
        replay: store.replay().await?,
    })
}

/// Returns the engineer who sends some of the commands, beside [`person`], so that a card's reporter is not the same in each organisation.
fn second() -> ActorId {
    ActorId::numbered(0xe002)
}

/// Returns what the policy declares of the tag [`CAPPED`]: a cap that each organisation's own cards reach with one, so that one card in each passes it where the two are counted together.
pub(super) fn capped() -> Declared {
    Declared {
        group: None,
        setters: Vec::new(),
        route: Some(Route {
            lead: first_owner(),
            cap_per_day: Some(NonZeroU32::MIN),
        }),
        card_type: None,
        acceptance: None,
        hold: None,
        runner: None,
        requires: Vec::new(),
    }
}

/// Draws the steps of a case: each organisation's commands in their order, the two organisations' in any order between them.
fn steps() -> impl Strategy<Value = Vec<Step>> {
    (commands(person()), commands(second())).prop_flat_map(|(first, other)| {
        let turns = [
            vec![Whose::First; first.len()],
            vec![Whose::Other; other.len()],
        ]
        .concat();
        Just(turns).prop_shuffle().prop_map(move |turns| {
            let (mut first, mut other) = (first.iter(), other.iter());
            turns
                .into_iter()
                .filter_map(|whose| {
                    let next = match whose {
                        Whose::First => first.next(),
                        Whose::Other => other.next(),
                    };
                    next.map(|sent| (whose, sent.clone()))
                })
                .collect()
        })
    })
}

/// Draws the commands of one organisation: a create of its card 1 on `main`, by `reporter` and with no tag, which leaves the cap to the later creates, a move of it past the gate, without which no split of it is committed, the link 1 of it, without which no unlink is, and then a few of the kinds but a move, in any order.
fn commands(reporter: ActorId) -> impl Strategy<Value = Vec<Sent>> {
    let first = Just((1, creation(1, "main", None, None)));
    let first = sent("create", first).prop_map(move |sent| Sent {
        actor: reporter,
        ..sent
    });
    let later = (
        vec(sent("create", creations()), 3),
        vec(sent("comment", comments()), 1),
        vec(sent("split", splits()), 1),
        vec(sent("link", links(cards(), link_ids())), 1),
        vec(sent("unlink", unlinks()), 2),
    )
        .prop_map(|(a, b, c, d, e)| [a, b, c, d, e].concat())
        .prop_shuffle();
    let opening = (
        first,
        sent("move", moves()),
        sent("link", links(Just(1), Just(1))),
    );
    (opening, later)
        .prop_map(|((first, moved, linked), later)| [vec![first, moved, linked], later].concat())
}

/// Draws a command of the kind `kind`, from `command`, which draws it with the number of its card: under one of four keys of its kind, so that a key comes twice in an organisation and lives in both, by one of the two engineers.
fn sent(
    kind: &'static str,
    command: impl Strategy<Value = (u8, Command)>,
) -> impl Strategy<Value = Sent> {
    (0_u8..4, select(vec![person(), second()]), command).prop_map(
        move |(key, actor, (card, command))| Sent {
            kind,
            key,
            actor,
            card,
            command,
        },
    )
}

/// Draws a create of the card 2 or 3, on `main` or on `side`, which one organisation's policy states alone, and which grows out of the card 1 or out of none.
fn creations() -> impl Strategy<Value = (u8, Command)> {
    (
        2_u8..=3,
        select(vec!["main", "main", "main", "side"]),
        tagged(),
        select(vec![None, Some(1), Some(1)]),
    )
        .prop_map(|(n, on, tagged, from)| (n, creation(n, on, tagged, from)))
}

/// Draws whether a create carries the tag [`CAPPED`], as most do.
fn tagged() -> impl Strategy<Value = Option<&'static str>> {
    select(vec![None, Some(CAPPED), Some(CAPPED), Some(CAPPED)])
}

/// Draws the number of the card that a command is sent to: the card 1, which every organisation has, more often than another.
fn cards() -> impl Strategy<Value = u8> {
    select(vec![1, 1, 1, 1, 2])
}

/// Draws a comment, of one of three ids.
fn comments() -> impl Strategy<Value = (u8, Command)> {
    (cards(), 1_u8..=3).prop_map(|(card, n)| (card, comment(n, "Go ahead.")))
}

/// Draws a move past the gate of the card 1.
fn moves() -> impl Strategy<Value = (u8, Command)> {
    select(vec![Role::WaitingToStart, Role::Working])
        .prop_map(|to| (1, Command::Move(Move { to, cites: None })))
}

/// Draws a split of the card 1 into the card 3, which a create may make too, the card 4, which none does, or both.
fn splits() -> impl Strategy<Value = (u8, Command)> {
    select(vec![vec![3], vec![4], vec![4], vec![3, 4]]).prop_map(|pieces| (1, split(&pieces)))
}

/// Draws a link of a card that `cards` draws, of an id that `ids` draws, to [`ADDRESS`] or to the card 2.
fn links(
    cards: impl Strategy<Value = u8>,
    ids: impl Strategy<Value = u8>,
) -> impl Strategy<Value = (u8, Command)> {
    let targets = vec![Target::Address(ADDRESS.to_owned()), Target::Card(card(2))];
    (cards, ids, select(targets)).prop_map(|(card, id, target)| {
        let link = LinkId::numbered(id.into());
        let kind = "related".parse().unwrap();
        (card, Command::Link(Link { link, kind, target }))
    })
}

/// Draws an unlink of one of the ids that [`links`] draws.
fn unlinks() -> impl Strategy<Value = (u8, Command)> {
    (cards(), link_ids()).prop_map(|(card, id)| {
        let link = LinkId::numbered(id.into());
        let reason = "It is about another card.".to_owned();
        (card, Command::Unlink(Unlink { link, reason }))
    })
}

/// Draws a link's id, one of two, the one more often than the other, so that both organisations often hold it at once.
fn link_ids() -> impl Strategy<Value = u8> {
    select(vec![1, 1, 1, 1, 2])
}

/// Returns a create of the card numbered `n` on the board `on`, with the tag `tagged`, grown out of the card numbered `from`, each where it is given.
fn creation(n: u8, on: &str, tagged: Option<&str>, from: Option<u8>) -> Command {
    Command::Create(Create {
        board: Some(board(on)),
        tags: tagged.into_iter().map(|tag| tag.parse().unwrap()).collect(),
        from: from.map(card),
        ..asked(n)
    })
}
