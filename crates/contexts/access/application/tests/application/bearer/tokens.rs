// SPDX-License-Identifier: Apache-2.0
//! A token ended by its id, before its time: by whoever it is given to, who asks nobody, or by whoever may end anybody's; once; and refused alike for another's and for none. And the live ones listed, to whoever may read them all and to anybody else their own.

use std::collections::BTreeMap;

use access_infrastructure::testing::Empty;
use access_ports::suite::{LONG_AGO, Stores as _};
use firstorder_access_application::{
    Bearer, DefaultRole, Ended, Failure, KeptToken, Missing, NoBearer, NotEnded, Refused, Step,
    Store as _, Token, TokenEnding, TokenType, actor_of, automation_of, end_token, live_tokens,
    pool_of,
};
use serde_json::{Value, json};
use wire::access::{Caller, OrganisationId, Permission, Role, TokenEnded, TokenId};
use wire::board::ActorId;

use crate::given::{actor, organisation, ours};
use crate::logged::Logged;
use crate::people::{ADMIN, EVERY_BOARDS, NOBODY, people, person};
use crate::permitted::asker;

/// The automation's own actor.
const AUTOMATION: u8 = 6;

/// A day, in microseconds.
const DAY: i64 = 24 * 60 * 60 * 1_000_000;

/// Returns the token of the type `type` whose 32 bytes are each `n`, of the tests' organisation.
fn made(r#type: TokenType, n: u8) -> Token {
    Token::made(r#type, &ours(), &[n; 32])
}

/// Returns the laptop of the person numbered `n`.
fn laptop(n: u8) -> Caller {
    Caller::Laptop {
        actor: actor(n),
        role: Role::Guest,
    }
}

/// Keeps the token of `bearer`'s type whose 32 bytes are each `n`, for `bearer`, in a unit of its own, and returns the id that the store drew for it. The unit's time is `at`, in microseconds since the Unix epoch, and the database's clock's where it is none, so that the token is live as it is read.
async fn kept_at(empty: &Empty, at: Option<i64>, n: u8, bearer: &Bearer) -> TokenId {
    let store = empty.store_of(&ours());
    let unit = match at {
        Some(micros) => empty.begin_at(&ours(), micros).await,
        None => empty.begin_now(&ours()).await,
    };
    let unit = store.lock_tokens(unit.unwrap()).await.unwrap();
    let hash = made(bearer.r#type(), n).hash();
    let (unit, id) = store.keep_token(unit, &hash, bearer).await.unwrap();
    empty.finish(unit).await;
    id
}

/// Keeps such a token by the database's clock, as [`kept_at`] does.
async fn kept(empty: &Empty, n: u8, bearer: &Bearer) -> TokenId {
    kept_at(empty, None, n, bearer).await
}

/// Ends the token named `named` by `caller` of `organisation`, whom no policy lists, in a unit of its own by the database's clock, which is kept where the use case hands it back.
async fn asked(
    empty: &Empty,
    organisation: &OrganisationId,
    caller: &Caller,
    named: &str,
) -> Result<Result<Ended, NotEnded>, Failure> {
    let listed = BTreeMap::new();
    let asker = asker(organisation, caller, &listed);
    let unit = empty.begin_now(&ours()).await.unwrap();
    let store = empty.store_of(&ours());
    Ok(match end_token(&store, unit, &asker, named).await? {
        Ok((unit, ended)) => {
            empty.finish(unit).await;
            Ok(ended)
        }
        Err(refused) => Err(refused),
    })
}

/// Ends the token named `named` by `caller` of the tests' organisation, as [`asked`] does.
async fn ended(empty: &Empty, caller: &Caller, named: &str) -> Result<Ended, NotEnded> {
    asked(empty, &ours(), caller, named).await.unwrap()
}

/// Returns the token that the end `answer` ended, and what it owes the log; and fails where it ended none.
fn now(answer: Result<Ended, NotEnded>) -> (KeptToken, TokenEnded) {
    match answer {
        Ok(Ended::Now { token, owed }) => (token, owed),
        Ok(Ended::Before(_)) | Err(NotEnded::Refused(_) | NotEnded::NotKept) => {
            panic!("the token was not ended: {answer:?}")
        }
    }
}

/// Returns whom a request that shows the token of `type` whose 32 bytes are each `n` is, as the endpoints that take the type ask it; or why it is nobody.
async fn shown(empty: &Empty, r#type: TokenType, n: u8) -> Result<Bearer, NoBearer> {
    let store = empty.store_of(&ours());
    let token = made(r#type, n);
    match r#type {
        TokenType::Laptop => actor_of(&store, &token).await.unwrap().map(Bearer::Laptop),
        TokenType::Pool => pool_of(&store, &token).await.unwrap().map(Bearer::Pool),
        TokenType::Automation => {
            let found = automation_of(&store, &token).await.unwrap();
            found.map(Bearer::Automation)
        }
    }
}

/// Returns the payload of the line that says that the token `id` of `type` was ended, whose it was the actor's, or the pool's.
fn line(id: TokenId, r#type: TokenType, whose: Result<ActorId, &str>) -> TokenEnded {
    TokenEnded {
        token: id,
        r#type: r#type.into(),
        actor: whose.ok(),
        pool: whose.err().map(|pool| pool.parse().unwrap()),
    }
}

/// Returns what `caller` of the tests' organisation, whom no policy lists, is told of its live tokens on 2 January 2001, as JSON.
async fn listed(empty: &Empty, caller: &Caller) -> Value {
    let (organisation, listed) = (ours(), BTreeMap::new());
    let asker = asker(&organisation, caller, &listed);
    let unit = empty.begin_at(&ours(), LONG_AGO + DAY).await.unwrap();
    let store = empty.store_of(&ours());
    json!(live_tokens(&store, unit, &asker).await.unwrap())
}

/// Whoever may read every token of the organisation is listed each live one, whoever it was given to, with its id, its type, whose it is and its two times, and nothing of its text; and anybody else is listed their own alone, with no word of any other.
///
/// Scenario: on 1 January 2001 the member who holds no grant is given the laptop's token 1, a member who holds `maintainer` the token 2, the pool `main` the token 3 and an automation the token 4; the member had the token 5 since 30 days before, so that it ends that day. The next day the tokens are listed to the administrator at the page, to their laptop, to the automation, to the member by a laptop and at the page, and to an actor who has none.
///
/// Expected behavior:
/// - the first three are told of the tokens 1 to 4, in the order of their ids, in the fields that this test writes out and no other;
/// - the member is told both times of the token 1 alone, and the last of none.
#[tokio::test]
async fn whoever_may_not_read_every_token_is_listed_their_own_alone() {
    let empty = people().await;
    empty.automation_in(&ours(), actor(AUTOMATION)).await;
    let own = Bearer::Laptop(actor(NOBODY));
    let bearers = [
        own.clone(),
        Bearer::Laptop(actor(EVERY_BOARDS)),
        Bearer::Pool("main".parse().unwrap()),
        Bearer::Automation(actor(AUTOMATION)),
    ];
    let mut ids = Vec::new();
    for (n, bearer) in (1..).zip(&bearers) {
        ids.push(kept_at(&empty, Some(LONG_AGO), n, bearer).await);
    }
    kept_at(&empty, Some(LONG_AGO - 30 * DAY), 5, &own).await;

    let itself = Caller::Automation {
        actor: actor(AUTOMATION),
    };
    let every = [
        listed(&empty, &person(ADMIN)).await,
        listed(&empty, &laptop(ADMIN)).await,
        listed(&empty, &itself).await,
    ];
    let theirs = [
        listed(&empty, &laptop(NOBODY)).await,
        listed(&empty, &person(NOBODY)).await,
    ];
    let none = listed(&empty, &laptop(8)).await;
    empty.remove().await.unwrap();

    let (made, month) = ("2001-01-01T00:00:00Z", "2001-01-31T00:00:00Z");
    let quarter = "2001-04-01T00:00:00Z";
    let all = [
        json!({"id": ids[0], "type": "laptop", "actor": actor(NOBODY), "made": made, "ends": month}),
        json!({"id": ids[1], "type": "laptop", "actor": actor(EVERY_BOARDS), "made": made, "ends": month}),
        json!({"id": ids[2], "type": "pool", "pool": "main", "made": made, "ends": quarter}),
        json!({"id": ids[3], "type": "automation", "actor": actor(AUTOMATION), "made": made, "ends": quarter}),
    ];
    let first = json!([all[0]]);
    let mut all: Vec<(TokenId, Value)> = ids.into_iter().zip(all).collect();
    all.sort_by_key(|(id, _)| *id);
    let all: Value = all.into_iter().map(|(_, told)| told).collect();
    for told in every {
        assert_eq!(told, all);
    }
    for told in theirs {
        assert_eq!(told, first);
    }
    assert_eq!(none, json!([]));
}

/// A token that was ended signs nobody in from then on, whatever its type, and its bearer's other tokens sign them in still; and the payload of the line that is owed for it says which it was, its type and whose.
///
/// Scenario: the member who holds no grant has the laptops' tokens 1 and 2, the pool `main` the token 3, and an automation the token 4, each kept by the database's clock. Each is shown by a request; the administrator, at the page, ends the tokens 1, 3 and 4, each by its id; and each is shown again.
///
/// Expected behavior:
/// - each signs its bearer in at first;
/// - after, the three are refused as ended before their time, each when it was, and the token 2 signs its person in still;
/// - each end is answered with the token, its bearer's, live no more, and with the line that is owed: the token's id, its type, and its actor or its pool.
#[tokio::test]
async fn a_token_that_was_ended_signs_nobody_in() {
    let empty = people().await;
    empty.automation_in(&ours(), actor(AUTOMATION)).await;
    let bearers = [
        Bearer::Laptop(actor(NOBODY)),
        Bearer::Laptop(actor(NOBODY)),
        Bearer::Pool("main".parse().unwrap()),
        Bearer::Automation(actor(AUTOMATION)),
    ];
    let mut ids = Vec::new();
    let mut before = Vec::new();
    for (n, bearer) in (1..).zip(&bearers) {
        ids.push(kept(&empty, n, bearer).await);
        before.push(shown(&empty, bearer.r#type(), n).await);
    }

    let (mut lines, mut ends) = (Vec::new(), Vec::new());
    for n in [0, 2, 3] {
        let answer = ended(&empty, &person(ADMIN), &ids[n].to_string()).await;
        let (token, owed) = now(answer);
        assert_eq!((token.id, &token.bearer), (ids[n], &bearers[n]));
        assert!(!token.live, "{token:?}");
        lines.push(owed);
        ends.push(token.ends);
    }
    let mut after = Vec::new();
    for (n, bearer) in (1..).zip(&bearers) {
        after.push(shown(&empty, bearer.r#type(), n).await);
    }
    empty.remove().await.unwrap();

    let whose = bearers.clone().map(Ok);
    assert_eq!(before, whose);
    let over = |n: usize| Err(NoBearer::Ended(TokenEnding::EndedSooner(ends[n])));
    assert_eq!(after, [over(0), whose[1].clone(), over(1), over(2)]);
    assert_eq!(
        lines,
        [
            line(ids[0], TokenType::Laptop, Ok(actor(NOBODY))),
            line(ids[2], TokenType::Pool, Err("main")),
            line(ids[3], TokenType::Automation, Ok(actor(AUTOMATION))),
        ]
    );
}

/// An actor ends each token of their own, whatever they may do, a person's by a laptop and at the page and an automation's by itself, and is asked for no permission.
///
/// Scenario: the member who holds no grant, whom no policy lists, has the laptops' tokens 1 and 2, and an automation the token 3. The member ends the token 1 by a laptop and the token 2 at the page, and the automation its own, each by its id, while the log lines are kept.
///
/// Expected behavior:
/// - each token is ended;
/// - no check (of a permission) refused anything: there is no log line.
#[tokio::test]
async fn a_person_ends_their_own_tokens_by_a_laptop() {
    let empty = people().await;
    empty.automation_in(&ours(), actor(AUTOMATION)).await;
    let (own, itself) = (
        Bearer::Laptop(actor(NOBODY)),
        Bearer::Automation(actor(AUTOMATION)),
    );
    let asks = [
        (kept(&empty, 1, &own).await, laptop(NOBODY)),
        (kept(&empty, 2, &own).await, person(NOBODY)),
        (
            kept(&empty, 3, &itself).await,
            Caller::Automation {
                actor: actor(AUTOMATION),
            },
        ),
    ];

    let logged = Logged::begin();
    let mut answers = Vec::new();
    for (id, caller) in &asks {
        answers.push(ended(&empty, caller, &id.to_string()).await);
    }
    let lines = logged.lines();
    drop(logged);
    empty.remove().await.unwrap();

    for ((id, _), answer) in asks.iter().zip(&answers) {
        assert!(
            matches!(answer, Ok(Ended::Now { token, .. }) if token.id == *id),
            "{answer:?}"
        );
    }
    assert!(lines.is_empty(), "{lines:?}");
}

/// Whoever may not end another's token is refused alike for another's, whether it has ended or not, for a pool's, for an id that no token has and for a text that is no id, so that they learn nothing of the tokens there; and whoever may is told that there is none.
///
/// Scenario: a member who holds `maintainer` at the organisation has the laptop's token 1, and the token 3, kept on 1 January 2001; and the pool `main` the token 2. The member who holds no grant, at the page, and the administrator's laptop each end the token 1, the token 3, the token 2, the id 9, which no token has, `none`, which is no id, and the text of the token 1; the administrator then ends the last three at the page. The log lines are kept meanwhile.
///
/// Expected behavior:
/// - the member is refused six times by one refusal, for want of a grant of `token.manage`, and the laptop six times by one, by its ceiling;
/// - each of the twelve is one log line, those of one caller alike, and none holds what was named;
/// - the administrator is told three times that no such token is kept, and no log line is written of it;
/// - both tokens sign their bearers in still.
#[tokio::test]
async fn anothers_token_and_an_unknown_one_are_refused_alike() {
    let empty = people().await;
    let theirs = Bearer::Laptop(actor(EVERY_BOARDS));
    let main = Bearer::Pool("main".parse().unwrap());
    let over = kept_at(&empty, Some(LONG_AGO), 3, &theirs).await;
    let named = [
        kept(&empty, 1, &theirs).await.to_string(),
        over.to_string(),
        kept(&empty, 2, &main).await.to_string(),
        TokenId::numbered(9).to_string(),
        "none".to_owned(),
        made(TokenType::Laptop, 1).written().to_owned(),
    ];

    let logged = Logged::begin();
    let mut refused = Vec::new();
    for caller in [person(NOBODY), laptop(ADMIN)] {
        for name in &named {
            refused.push(ended(&empty, &caller, name).await);
        }
    }
    let lines = logged.lines();
    let mut unknown = Vec::new();
    for name in &named[3..] {
        unknown.push(ended(&empty, &person(ADMIN), name).await);
    }
    let after = logged.lines().len();
    drop(logged);
    let standing = [
        shown(&empty, TokenType::Laptop, 1).await,
        shown(&empty, TokenType::Pool, 2).await,
    ];
    empty.remove().await.unwrap();

    let because = |step, missing, ask: &[DefaultRole]| {
        Err(NotEnded::Refused(Refused {
            step,
            permission: Permission::TokenManage,
            missing,
            ask: ask.to_vec(),
        }))
    };
    let member = because(Step::Given, Missing::Grant, &[DefaultRole::Admin]);
    let laptops = because(Step::Ceiling, Missing::Ceiling, &[]);
    assert_eq!(refused, [vec![member; 6], vec![laptops; 6]].concat());
    assert_eq!(lines.len(), 12, "{lines:?}");
    for of_one in lines.chunks(6) {
        assert!(of_one.iter().all(|line| *line == of_one[0]), "{of_one:?}");
        assert_eq!(of_one[0]["event"], json!("access.decision"));
        let line = of_one[0].to_string();
        assert!(!named.iter().any(|name| line.contains(name)), "{line}");
    }
    assert_eq!(unknown, vec![Err(NotEnded::NotKept); 3]);
    assert_eq!(after, 12);
    assert_eq!(standing, [Ok(theirs), Ok(main)]);
}

/// A token that has ended, before its time or by it, is answered as it stands when its end is asked again, and nothing is written of it and no line is owed.
///
/// Scenario: the member who holds no grant has the laptop's token 1, kept by the database's clock, and the token 2, kept on 1 January 2001. The member ends the token 1 by a laptop, and again; the administrator ends it at the page; and the member ends the token 2, twice.
///
/// Expected behavior:
/// - the first end is a new one, and the two after it are answered with the token as the first left it;
/// - both ends of the token 2 are answered with the token as it ran out, 30 days after it was made.
#[tokio::test]
async fn a_token_is_ended_once() {
    let empty = people().await;
    let own = Bearer::Laptop(actor(NOBODY));
    let first = kept(&empty, 1, &own).await.to_string();
    let second = kept_at(&empty, Some(LONG_AGO), 2, &own).await;

    let once = ended(&empty, &laptop(NOBODY), &first).await;
    let again = [
        ended(&empty, &laptop(NOBODY), &first).await,
        ended(&empty, &person(ADMIN), &first).await,
    ];
    let over = [
        ended(&empty, &laptop(NOBODY), &second.to_string()).await,
        ended(&empty, &laptop(NOBODY), &second.to_string()).await,
    ];
    empty.remove().await.unwrap();

    let (token, _) = now(once);
    assert_eq!(again.to_vec(), vec![Ok(Ended::Before(token)); 2]);
    let made = serde_json::from_value(json!("2001-01-01T00:00:00Z")).unwrap();
    let ends = serde_json::from_value(json!("2001-01-31T00:00:00Z")).unwrap();
    let ran_out = KeptToken {
        id: second,
        bearer: own,
        made,
        ends,
        live: false,
    };
    assert_eq!(over.to_vec(), vec![Ok(Ended::Before(ran_out)); 2]);
}

/// A caller of another organisation than the store's ends no token of it, and is a caller's mistake, whoever they are there.
///
/// Scenario: the member who holds no grant has the laptop's token 1; their laptop ends it as a caller of `beta`.
///
/// Expected behavior:
/// - the end is misused;
/// - the token signs them in still.
#[tokio::test]
async fn a_token_is_ended_by_a_caller_of_its_own_organisation_alone() {
    let empty = people().await;
    let own = Bearer::Laptop(actor(NOBODY));
    let id = kept(&empty, 1, &own).await.to_string();

    let elsewhere = asked(&empty, &organisation("beta"), &laptop(NOBODY), &id).await;
    let standing = shown(&empty, TokenType::Laptop, 1).await;
    empty.remove().await.unwrap();

    assert!(
        matches!(elsewhere, Err(Failure::Misused(_))),
        "{elsewhere:?}"
    );
    assert_eq!(standing, Ok(own));
}
