// SPDX-License-Identifier: Apache-2.0
//! A pool made for a caller who asks for it: who may, what is kept with it, and what its maker is shown. Callers are given here by their kind, a person signed in as themselves among them, whom no endpoint knows yet; what a request is answered is in the test target `firstorder`, in `endpoints/pools.rs`.

use access_domain::Email;
use access_ports::Store as _;
use board_ports::Store as _;
use flow_application::{MakingAsked, PoolCalls as _, pool_token_at};
use serde_json::{Value, json};
use wire::Refusal;
use wire::access::{Caller, Role, Surface};
use wire::board::ActorId;
use wire::object::{PoolMade, PoolSlots, PoolSpec};
use wire::policy;

use super::{Both, kept, pool};
use crate::captured::Captured;
use crate::engine::LeaseNumber;
use crate::engine::claims::answered::{Given, calls};
use crate::policy::policy;

/// Grace, whom the policy lists as an owner, who holds `pool.manage`.
const GRACE: u128 = 1;

/// Alan, whom it lists as a reporter, who does not.
const ALAN: u128 = 2;

/// Fails unless one transaction wrote the one pool and the one token.
const ONE_UNIT: &str = "DO $$ BEGIN
    ASSERT (SELECT pools.xmin = tokens.xmin FROM pools, tokens);
END $$";

/// Returns the program's database, whose organisation `local` lists Grace and Alan, and the engine's lease, claimed at 0 s.
async fn peopled() -> (Both, LeaseNumber) {
    let both = Both::create().await;
    let person = |address: &str, name: &str, role: &str| {
        format!("[[person]]\nemail = \"{address}\"\nname = \"{name}\"\nrole = \"{role}\"\n\n")
    };
    let people = [
        ("grace@example.com", "Grace", "owner", GRACE),
        ("alan@example.com", "Alan", "reporter", ALAN),
    ];
    let mut files = policy();
    let listed = people.map(|(address, name, role, _)| person(address, name, role));
    files.insert("people.toml".to_owned(), listed.concat());
    both.keep(&files).await;
    let (board, access) = (both.board(0), both.access());
    let addresses = people.map(|(address, ..)| {
        let address: policy::Email = address.parse().unwrap();
        Email::read(&address)
    });
    let unit = board.begin().await.unwrap();
    let (mut unit, _) = access.live(unit, &addresses).await.unwrap();
    for (address, (.., id)) in addresses.iter().zip(people) {
        let actor = access.actor(unit, address, ActorId::numbered(id)).await;
        unit = actor.unwrap().0;
    }
    board.finish(unit).await.unwrap();
    let lease = both.hold(0, None).await.unwrap().number;
    (both, lease)
}

/// Returns the person `id`, signed in as themselves at the command line.
fn person(id: u128, role: Role) -> Caller {
    Caller::Person {
        actor: ActorId::numbered(id),
        role,
        surface: Surface::CommandLine,
    }
}

/// Returns the laptop of the person `id`.
fn laptop(id: u128, role: Role) -> Caller {
    Caller::Laptop {
        actor: ActorId::numbered(id),
        role,
    }
}

/// Makes the pool `id` with `build` slots of a build, for `caller`, in a unit at `seconds`.
async fn asked(given: &Given<'_>, seconds: u32, by: Caller, id: &str, build: u16) -> MakingAsked {
    let slots = PoolSlots {
        build,
        investigate: 1,
    };
    let spec = PoolSpec { slots: Some(slots) };
    let parts = calls(given.both(), seconds, given);
    let made = parts.make_as(|_| by, &id.parse().unwrap(), spec).await;
    made.unwrap()
}

/// Returns what `asked` made.
fn made(asked: MakingAsked) -> PoolMade {
    match asked {
        MakingAsked::Made(made) => *made,
        MakingAsked::Kept | MakingAsked::NotPermitted(_) => panic!("no pool was made: {asked:?}"),
    }
}

/// Returns the word for what `asked` came to: that the pool was made, or kept already, or what its caller lacks.
fn word(asked: &MakingAsked) -> String {
    let lacks = |refusal: &Refusal| json!(refusal)["details"]["missing"].clone();
    match asked {
        MakingAsked::Made(_) => "made".to_owned(),
        MakingAsked::Kept => "kept".to_owned(),
        MakingAsked::NotPermitted(refusal) => lacks(refusal).as_str().unwrap().to_owned(),
    }
}

/// Only a caller who holds `pool.manage` makes a pool, a laptop the organisation's first alone; and a pool that is there stays as it was, whoever asks for one of its id.
///
/// Scenario: the organisation has no pool, and lists Grace as an owner and Alan as a reporter. Alan asks for the pool `main`, by his laptop and as himself; Grace makes it by her laptop, with 2 slots of a build, and asks by it for `spare`; Alan asks for `spare` as himself; Grace makes it as herself, and asks as herself for `main` again, with 5.
///
/// Expected behavior:
/// - Alan is refused each time, for want of a grant, and Grace's laptop at the second pool, by its ceiling;
/// - Grace makes the first by her laptop and the second as herself, and is answered that `main` is there already;
/// - `main` has its 2 slots still, and the store keeps two tokens, one for each pool made.
#[tokio::test]
async fn a_pool_is_made_once_and_by_whoever_may_alone() {
    let (both, lease) = peopled().await;
    let given = Given::new(&both, lease);
    let asks = [
        (laptop(ALAN, Role::Reporter), "main", 2),
        (person(ALAN, Role::Reporter), "main", 2),
        (laptop(GRACE, Role::Owner), "main", 2),
        (laptop(GRACE, Role::Owner), "spare", 1),
        (person(ALAN, Role::Reporter), "spare", 1),
        (person(GRACE, Role::Owner), "spare", 1),
        (person(GRACE, Role::Owner), "main", 5),
    ];

    let mut answers = Vec::new();
    for (by, id, build) in asks {
        answers.push(word(&asked(&given, 1, by, id, build).await));
    }
    let main = kept(&both, "main").await.unwrap().pool;
    let tokens = "DO $$ BEGIN ASSERT (SELECT count(*) = 2 FROM tokens); END $$";
    let two = both.empty.kept(tokens).await;
    both.remove().await;

    assert_eq!(
        answers,
        ["grant", "grant", "made", "ceiling", "grant", "made", "kept"]
    );
    assert_eq!(main, pool("main", 2));
    assert_eq!(two, Ok(()));
}

/// A pool and its token are kept by one unit, so that there is neither without the other; and its maker is shown the pool as an object, and beside it the token, which proves that pool.
///
/// Scenario: Grace's laptop makes the pool `main`, with 2 slots of a build. Then Grace asks as herself for the pool `spare`, with a token made of the same bytes as `main`'s, which the store cannot keep twice.
///
/// Expected behavior:
/// - the answer holds `main` at its first generation, with the slots that were written, and the token beside it, whose text is nowhere in the object;
/// - one transaction wrote the pool and its token, and the token is `main`'s;
/// - the second fails, and there is no pool `spare`.
#[tokio::test]
async fn a_pool_and_its_token_are_kept_by_one_unit_or_neither_is() {
    let (both, lease) = peopled().await;
    let given = Given::new(&both, lease);

    let main = made(asked(&given, 1, laptop(GRACE, Role::Owner), "main", 2).await);
    let wrote = both.empty.kept(ONE_UNIT).await;
    let shown = pool_token_at("local", Some(main.token.as_str())).unwrap();
    let whose = calls(&both, 2, &given).pool_of(&shown).await;
    let same = Given::new(&both, lease);
    let parts = calls(&both, 3, &same);
    let grace = |_: &_| person(GRACE, Role::Owner);
    let id = "spare".parse().unwrap();
    let failed = parts.make_as(grace, &id, PoolSpec::default()).await;
    let spare = kept(&both, "spare").await;
    both.remove().await;

    let object = json!(main.pool);
    let slots = json!({ "slots": { "build": 2, "investigate": 1 } });
    assert_eq!(
        (&object["id"], &object["generation"], &object["spec"]),
        (&json!("main"), &json!(1), &slots),
        "{object}"
    );
    assert!(!object.to_string().contains(main.token.as_str()));
    assert_eq!(wrote, Ok(()));
    assert_eq!(whose, Ok(Ok("main".parse().unwrap())));
    assert!(failed.is_err(), "{failed:?}");
    assert_eq!(spare, None);
}

/// The making of a pool is one log line, which says whose the pool is, its id and who made it, and nothing of its token.
///
/// Scenario: Grace's laptop makes the pool `main` while every log line is kept.
///
/// Expected behavior:
/// - one line is of the event `flow.pool`, at `info`, with the organisation, the pool and Grace;
/// - no line holds the token.
#[tokio::test]
async fn a_pool_made_is_one_log_line_that_holds_no_token() {
    let (both, lease) = peopled().await;
    let given = Given::new(&both, lease);
    let logged = Captured::by(|kept| {
        let logger = tracing_subscriber::fmt().json().flatten_event(true);
        logger.with_writer(kept).finish()
    });

    let main = made(asked(&given, 1, laptop(GRACE, Role::Owner), "main", 2).await);
    let lines = logged.lines();
    drop(logged);
    both.remove().await;

    let said: Vec<Value> = lines
        .iter()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|line| line["event"] == "flow.pool")
        .map(|mut line| {
            line.as_object_mut().unwrap().remove("timestamp").unwrap();
            line
        })
        .collect();
    assert_eq!(
        said,
        [json!({
            "level": "INFO",
            "event": "flow.pool",
            "outcome": "made",
            "org": "local",
            "pool": "main",
            "actor": ActorId::numbered(GRACE).to_string(),
            "target": "firstorder_flow_application::pool::making",
        })]
    );
    let token = main.token.as_str();
    assert!(lines.iter().all(|line| !line.contains(token)), "{lines:?}");
}
