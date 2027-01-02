// SPDX-License-Identifier: Apache-2.0
//! The one log line of a refused check, as the giving and the revoking of a grant, and a command, ask it; and none where a caller is told what they hold.

use std::collections::BTreeMap;

use access_ports::Failure;
use access_ports::suite::Stores as _;
use firstorder_access_application::{DefaultRole, NotGiven, NotRevoked, Place, holding};
use serde_json::{Value, json};
use wire::access::{Caller, Permission, Role};

use crate::given::{actor, organisation, ours};
use crate::logged::Logged;
use crate::people::{
    ADMIN, ENGINEER, EVERY_BOARDS, MAINTAINER, NOBODY, board, gave, new, people, person, took,
};
use crate::permitted::{asker, judged, reported_by};

/// Returns the one log line of a check that refused the person numbered `n` at `step` for `permission`.
fn decision(n: u8, permission: &str, step: &str) -> Value {
    json!({
        "level": "INFO",
        "event": "access.decision",
        "outcome": "refused",
        "org": "test",
        "actor": actor(n).to_string(),
        "permission": permission,
        "step": step,
    })
}

/// A refused check writes one log line, which says who was refused which permission at which step and nothing else, and the log of work is owed nothing for it; an allowed check writes none, and nor does a grant that is not kept.
///
/// Scenario: while the log lines of access's crates are kept, at every level: `factory`'s engineer gives `viewer` at `factory`; the organisation's maintainer gives `admin` at the organisation; `factory`'s maintainer revokes the engineer's grant 3 at the board `ops`; the organisation's maintainer revokes the administrator's grant 1, which passes the check of `grant.revoke` and not the judgement of the role; then the administrator gives `viewer` at `factory` and revokes it, and revokes the grant 9, which nobody gave.
///
/// Expected behavior:
/// - each of the four refusals writes one line at `info`, `access.decision` that was `refused`, with the organisation, the actor, the permission and the step, in the order in which they were refused;
/// - each of the four answers a refusal in the place of a line of the log of work;
/// - the administrator's three write none.
#[tokio::test]
async fn a_refused_check_writes_one_decision_line_and_none_in_the_log() {
    let empty = people().await;
    let (admin, every_boards) = (person(ADMIN), person(EVERY_BOARDS));
    let (factory, everywhere) = (board("factory"), Place::Organisation);
    let viewer = new(11, "viewer", factory.clone());
    let logged = Logged::begin();

    let given = [
        gave(&empty, &person(ENGINEER), &viewer).await,
        gave(&empty, &every_boards, &new(12, "admin", everywhere.clone())).await,
    ];
    let revoked = [
        took(&empty, &person(MAINTAINER), 3, &board("ops")).await,
        took(&empty, &every_boards, 1, &everywhere).await,
    ];
    let refusals = logged.lines();
    gave(&empty, &admin, &viewer).await.unwrap();
    took(&empty, &admin, 11, &factory).await.unwrap();
    let none = took(&empty, &admin, 9, &factory).await;
    let all = logged.lines();
    drop(logged);
    empty.remove().await.unwrap();

    assert_eq!(
        refusals,
        [
            decision(ENGINEER, "grant.give", "given"),
            decision(EVERY_BOARDS, "card.signoff", "given"),
            decision(MAINTAINER, "grant.revoke", "organisation"),
            decision(EVERY_BOARDS, "card.signoff", "given"),
        ]
    );
    for given in given {
        assert!(matches!(given, Err(NotGiven::Refused(_))), "{given:?}");
    }
    for revoked in revoked {
        assert!(
            matches!(revoked, Err(NotRevoked::Refused(_))),
            "{revoked:?}"
        );
    }
    assert_eq!(none, Err(NotRevoked::NotKept));
    assert_eq!(all, refusals, "an allowed check writes no line");
}

/// A command that asks several permissions which its caller is not given is refused once, by the first, and writes one log line.
///
/// Scenario: while the log lines of access's crates are kept, at every level, a person whom the policy lists as a reporter asks to edit and to close a card, neither of which they are given.
///
/// Expected behavior:
/// - they are refused `card.edit`, the first;
/// - one line is written, of that refusal, and none of `card.close`.
#[tokio::test]
async fn a_command_refused_two_permissions_writes_one_decision_line() {
    let empty = people().await;
    let (acme, reporter) = (ours(), person(NOBODY));
    let listed = BTreeMap::from([(actor(NOBODY), Role::Reporter)]);
    let logged = Logged::begin();

    let answer = judged(
        &empty,
        &asker(&acme, &reporter, &listed),
        &[Permission::CardEdit, Permission::CardClose],
        &reported_by(ADMIN),
    )
    .await;
    let lines = logged.lines();
    drop(logged);
    empty.remove().await.unwrap();

    let refused = answer.unwrap().unwrap_err();
    assert_eq!(refused.permission, Permission::CardEdit);
    assert_eq!(lines, [decision(NOBODY, "card.edit", "given")]);
}

/// A caller is told what they hold as the check says it of a command of theirs, whatever it is, by one read of their grants; and, asked nothing and refused nothing, they write no log line.
///
/// Scenario: while the log lines of access's crates are kept, at every level, three callers are told what they hold on a card at `factory` that another reported: `factory`'s engineer, at the page and by their laptop's token, and a person whom the policy lists as a reporter, who holds no grant. Each is told of every permission of the program's list, and of their role there; and then each asks the check for each of those permissions. Last, a caller of another organisation asks what they hold.
///
/// Expected behavior:
/// - each is told that they hold exactly the permissions that the check then gives them, and the engineer's laptop fewer than the engineer;
/// - their roles are `engineer`, `engineer` and `reporter`;
/// - not one line is written while they are told, and one for each refusal of the check after it;
/// - the other organisation's caller fails as `Misused`.
#[tokio::test]
async fn what_a_caller_holds_is_what_the_check_says_and_writes_no_line() {
    let empty = people().await;
    let (acme, beta) = (ours(), organisation("beta"));
    let listed = BTreeMap::from([(actor(NOBODY), Role::Reporter)]);
    let (store, card) = (empty.store_of(&acme), reported_by(ADMIN));
    let laptop = Caller::Laptop {
        actor: actor(ENGINEER),
        role: Role::Guest,
    };
    let callers = [person(ENGINEER), laptop, person(NOBODY)];
    let logged = Logged::begin();

    let (mut told, mut roles) = (Vec::new(), Vec::new());
    for caller in &callers {
        let unit = empty.begin_now(&acme).await.unwrap();
        let asker = asker(&acme, caller, &listed);
        let (_, holding) = holding(&store, unit, &asker).await.unwrap();
        let held = Permission::ALL.iter().map(|one| holding.holds(*one, &card));
        told.push(held.collect::<Vec<_>>());
        roles.push(holding.role(&card));
    }
    let quiet = logged.lines();
    let mut given = Vec::new();
    for caller in &callers {
        let asker = asker(&acme, caller, &listed);
        let mut held = Vec::new();
        for one in Permission::ALL {
            let answer = judged(&empty, &asker, &[*one], &card).await.unwrap();
            held.push(answer.is_ok());
        }
        given.push(held);
    }
    let refusals = logged.lines().len();
    drop(logged);
    let unit = empty.begin_now(&acme).await.unwrap();
    let misused = holding(&store, unit, &asker(&beta, &callers[0], &listed)).await;
    empty.remove().await.unwrap();

    let count = |held: &Vec<bool>| held.iter().filter(|held| **held).count();
    let held: Vec<usize> = told.iter().map(count).collect();
    assert_eq!(told, given);
    assert!(held[1] < held[0], "{held:?}");
    assert_eq!(
        roles,
        [
            Some(DefaultRole::Engineer),
            Some(DefaultRole::Engineer),
            Some(DefaultRole::Reporter),
        ]
    );
    assert_eq!(quiet, Vec::<Value>::new());
    assert_eq!(
        refusals,
        3 * Permission::ALL.len() - held.iter().sum::<usize>()
    );
    assert!(matches!(misused, Err(Failure::Misused(_))));
}
