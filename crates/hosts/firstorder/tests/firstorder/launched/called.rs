// SPDX-License-Identifier: Apache-2.0
//! A runner (of a pool) whole: its loop, the launcher for a machine and the typed client, against a program that serves, called over HTTP with the token of its pool; how the loop meets each refusal that the program gives; and, by a listener of the test's own, the answers that no program that serves gives a runner. No command makes a pool or a token of one yet, so each test keeps its own on the program's database.

use std::net::SocketAddr;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Duration;

use access_ports::suite::LONG_AGO;
use board_infrastructure::PostgresStore;
use board_ports::{ArrivalKind, Inbox as _, Store as _};
use client::{Server, Stop};
use flow_application::{Attempts as _, LeaseNumber, Offering, Store as _, offer};
use flow_infrastructure::PostgresAttempts;
use pg::TestDatabase;
use runner::suite::{End, PoolUnderTest as _};
use runner::testing::LauncherInMemory;
use runner::{
    Finished, Launcher as _, Orders, ProgramCalls as _, ProgramOverHttp, Runner, Unanswered, Went,
    Word,
};
use serde_json::{Value, json};
use wire::board::Seconds;
use wire::flow::{
    Acknowledged, AttemptRef, ClaimedArrival, GoneArrival, Loss, RegisterCall, ReturnArrival,
    WorkOrder,
};
use wire::{Code, Envelope, Open, Refusal, Sample as _};

use super::pool::OnThisMachine;
use super::signing::EnginesKey;
use crate::calls::{made_up, served};
use crate::cards::http::{Canned, answer, nowhere};
use crate::cards::tls::vouched_for;
use crate::endpoints::runners::{pool, token};
use crate::policy::folder;
use crate::serve::{LOCAL, beating, engine_of, fresh, local};
use crate::served_engine::held;

/// The pool whose runner calls here.
const POOL: &str = "main";

/// Returns the runner `id` of `local`'s pool `pool`, of the build `build`, each of whose `claim`s waits for a second at most, and which was given no key to check its work orders by.
fn runner_of(id: &str, build: &str, pool: &str) -> Runner {
    Runner {
        id: id.parse().unwrap(),
        version: "1.2.3".parse().unwrap(),
        build: build.parse().unwrap(),
        org: LOCAL.parse().unwrap(),
        pool: pool.parse().unwrap(),
        waits: Seconds::new(NonZeroU32::MIN),
        orders: Orders::Unchecked,
    }
}

/// Returns the program at `address`, called for `local`'s pool `pool` with `token`.
fn program(address: &str, token: &str, pool: &str) -> ProgramOverHttp {
    let server = Server::given(address, token.to_owned(), "the pool's file").unwrap();
    ProgramOverHttp::new(server, pool.parse().unwrap())
}

/// Returns the address of the program that listens at `listen`.
fn at(listen: SocketAddr) -> String {
    format!("http://{listen}")
}

/// Makes the call `register` of `program` as `runner` does, and returns the refusal that it brought.
fn refused(program: &ProgramOverHttp, runner: &Runner) -> Stop {
    let call = RegisterCall {
        runner: runner.id.clone(),
        version: runner.version.clone(),
        build: runner.build.clone(),
    };
    match program.register(&call) {
        Err(Unanswered::Refused(stop)) => *stop,
        Err(Unanswered::Away) => panic!("nothing answered the call"),
        Ok(_) => panic!("the call was not refused"),
    }
}

/// Returns what `ended` holds of the refusal that ended a runner.
fn ending(ended: Finished) -> Stop {
    match ended {
        Finished::Refused(stop) => *stop,
        Finished::Retired | Finished::RetiredUnheard | Finished::Replaced => {
            panic!("no refusal ended the runner")
        }
    }
}

/// Runs `runner` against `program`, over a pool that holds nothing, until it has asked twice what to do next, when it is had to retire, or until something else ends it. Returns what ended it, and how each call before an ask went.
fn run(runner: &Runner, program: &ProgramOverHttp) -> (Finished, Vec<Went>) {
    let mut all = Vec::new();
    let ended = runner.run(
        program,
        &LauncherInMemory::default(),
        || WorkOrder::samples()[0].not_after,
        |went| {
            all.push(went);
            if all.len() < 2 {
                Word::GoOn
            } else {
                Word::Retire
            }
        },
    );
    (ended, all)
}

/// Offers `order`'s attempt on `test`, in a unit fenced for the lease of the engine that runs there, as that engine does, with the signature of what the store keeps of the order by a key drawn for it, which it returns.
pub(crate) async fn offered(test: &TestDatabase, order: &WorkOrder) -> EnginesKey {
    held(test).await;
    let board = PostgresStore::new(local(test));
    let attempts = PostgresAttempts::new(local(test));
    let flow = flow_infrastructure::PostgresStore::new(local(test));
    let unit = board.begin().await.unwrap();
    let (unit, _) = board.lock(unit, order.card).await.unwrap();
    let (unit, _) = attempts.lock_attempts(unit, order.card).await.unwrap();
    let unit = flow.fence(unit, LeaseNumber::FIRST).await.unwrap();
    let unit = match offer(&board, &attempts, unit, order).await.unwrap() {
        Offering::Offered(unit) => unit,
        Offering::Stands => panic!("an attempt of the turn stood already"),
    };
    let (unit, kept) = attempts.offer_of(unit, order.card).await.unwrap();
    let key = EnginesKey::drawn();
    let signed = key.signs(kept.unwrap().text);
    let unit = attempts.keep_signature(unit, order.attempt_ref(), &signed);
    board.finish(unit.await.unwrap()).await.unwrap();
    key
}

/// Returns each arrival that `local`'s inbox holds on `test` and no engine took, in order, by its kind and its body.
async fn told(test: &TestDatabase) -> Vec<(Open<ArrivalKind>, Value)> {
    let board = PostgresStore::new(local(test));
    let (mut unit, mut past, mut held) = (board.begin().await.unwrap(), None, Vec::new());
    loop {
        let (after, arrival) = board.next_arrival(unit, past).await.unwrap();
        let Some(arrival) = arrival else {
            return held;
        };
        (unit, past) = (after, Some(arrival.number));
        held.push((arrival.kind, serde_json::from_str(&arrival.body).unwrap()));
    }
}

/// A runner registers with a program that serves, claims the attempt that is offered, starts it from its order, once it knows it for the engine's by the key that it was given, and from its token, hands it back once it crashed, and retires, each by a call over HTTP with its pool's token.
///
/// Scenario: the program's front serves the organisation `local`, made on an empty test database, and its engine runs beside it; there are a pool `main` and its live token, both kept by hand, and an attempt is offered to that pool, of a card that the board does not hold, so that the engine takes nothing of what arrives for it, its order signed by a key drawn for the test. A runner that was given that key runs over the launcher for a machine; once its first round is over, the program of the attempt that it started crashes; it goes round again, and is then had to retire.
///
/// Expected behavior:
/// - the attempt was started once, from the order that was offered, and from a token;
/// - the call that registered it and both rounds went well, and it ended as retired;
/// - the pool holds nothing then, and the program was told three things of the attempt: that `runner-1` claimed it for the pool; that it was returned, crashed; and, by the `claim` after that, which names it no more, that it is gone, vanished.
#[tokio::test]
async fn a_runner_works_a_pool_of_a_program_that_serves() {
    let test = fresh().await;
    let policy = folder("runner whole", "OPS", "grace@example.com");
    let server = served(&test, &policy, "runner whole", &[]);
    let engine = beating(&mut engine_of(&test));
    let bound = local(&test);
    pool(&bound, POOL).await;
    let own = token(&bound, LOCAL, POOL, 1).await;
    let mut order = WorkOrder::samples().remove(0);
    order.org = LOCAL.parse().unwrap();
    order.pool = POOL.parse().unwrap();
    let key = offered(&test, &order).await;
    let attempt = AttemptRef {
        card: order.card,
        turn: order.turn,
        attempt: order.attempt,
    };
    let machine = OnThisMachine::staying("called");
    let mut went = Vec::new();
    let mut started = None;

    let runner = Runner {
        orders: Orders::SignedBy(Arc::new(key)),
        ..runner_of("runner-1", "1a2b3c4", POOL)
    };
    let ended = runner.run(
        &program(&at(server.listen), &own, POOL),
        machine.launcher(),
        || order.not_after,
        |how| {
            went.push(how);
            match went.len() {
                1 => Word::GoOn,
                2 => {
                    started = machine.started_from(attempt);
                    machine.end(attempt, End::Crashed);
                    Word::GoOn
                }
                _ => Word::Retire,
            }
        },
    );
    let arrived = told(&test).await;
    drop((server, engine));
    test.remove().await.unwrap();

    assert_eq!((ended, went), (Finished::Retired, vec![Went::Well; 3]));
    let (handed, attempt_token) = started.unwrap();
    assert_eq!(json!(handed), json!(order));
    assert_ne!(json!(attempt_token), json!(""));
    assert_eq!(machine.started(attempt), 1);
    assert_eq!(machine.launcher().held().unwrap(), []);
    let claimed = ClaimedArrival {
        card: order.card,
        turn: order.turn,
        attempt: order.attempt,
        pool: POOL.parse().unwrap(),
        runner: "runner-1".parse().unwrap(),
    };
    let returned = ReturnArrival {
        card: order.card,
        turn: order.turn,
        attempt: order.attempt,
        how: Open::Known(Loss::Crashed),
    };
    let gone = GoneArrival {
        card: order.card,
        turn: order.turn,
        attempt: order.attempt,
        how: Some(Open::Known(Loss::Vanished)),
    };
    assert_eq!(
        arrived,
        [
            (Open::Known(ArrivalKind::Claimed), json!(claimed)),
            (Open::Known(ArrivalKind::Return), json!(returned)),
            (Open::Known(ArrivalKind::Gone), json!(gone)),
        ]
    );
}

/// A refusal of the program's that the same call would meet again ends a runner at once, and what ended it holds the program's own code and its own fix.
///
/// Scenario: the program serves the organisation `local`, with a pool `main`, a live token of it and one that has ended, all kept by hand. A runner runs with each of these: a token that the program does not keep; the one that has ended; the live one, for the pool `other`, which nobody made; the live one, with an id of 256 characters; and the live one, with a NUL character in its build.
///
/// Expected behavior:
/// - they are refused as `not_signed_in`, `token_ended`, `no_pool`, `bad_request` and `holds_nul`, each with the fix that the program wrote;
/// - each ends its runner at its first call, before it asks what to do next, and is handed on whole.
#[tokio::test]
async fn a_refusal_that_a_person_must_mend_ends_a_runner_with_the_programs_fix() {
    let test = fresh().await;
    let policy = folder("runner refused", "OPS", "grace@example.com");
    let server = served(&test, &policy, "runner refused", &[]);
    let bound = local(&test);
    pool(&bound, POOL).await;
    let own = token(&bound, LOCAL, POOL, 1).await;
    let ended = token(&local(&test).fixed(LONG_AGO), LOCAL, POOL, 2).await;
    let address = at(server.listen);
    let long = "r".repeat(256);
    let cases = [
        (
            (made_up(LOCAL), "runner-1", "1a2b3c4", POOL),
            Code::NotSignedIn,
            "Make the call with the token of the pool that the address names, whose text begins with `fo_pool_`.",
        ),
        (
            (ended, "runner-1", "1a2b3c4", POOL),
            Code::TokenEnded,
            "Ask whoever runs the server for a new token of the pool's, since no request gives one yet, and make the call with it.",
        ),
        (
            (own.clone(), "runner-1", "1a2b3c4", "other"),
            Code::NoPool,
            "Call with the id of the pool whose token the call shows.",
        ),
        (
            (own.clone(), &long, "1a2b3c4", POOL),
            Code::BadRequest,
            "Give the runner an id of 255 characters at most, and make the call with it.",
        ),
        (
            (own, "runner-1", "1a2b\0c4", POOL),
            Code::HoldsNul,
            "Send the request with no NUL character in any text of its body.",
        ),
    ];

    let met = cases.map(|((token, id, build, pool), code, fix)| {
        let runner = runner_of(id, build, pool);
        let program = program(&address, &token, pool);
        (
            refused(&program, &runner),
            run(&runner, &program),
            code,
            fix,
        )
    });
    drop(server);
    test.remove().await.unwrap();

    for (stop, ended, code, fix) in met {
        assert_eq!(stop.refusal.code(), code, "{stop:?}");
        assert_eq!(stop.fix.as_deref(), Some(fix), "{code:?}");
        assert_eq!(ended, (Finished::Refused(Box::new(stop)), Vec::new()));
    }
}

/// Refuses each runner that registers, as a lock that was not given in time does.
const BUSY: &str = "CREATE FUNCTION refused() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
        RAISE EXCEPTION 'refused' USING ERRCODE = '55P03';
    END $$;
    CREATE TRIGGER refused BEFORE INSERT ON runners FOR EACH ROW EXECUTE FUNCTION refused()";

/// Refuses each runner that registers from now on, as no failure that the program knows does.
const BUG: &str =
    "CREATE OR REPLACE FUNCTION refused() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
        RAISE EXCEPTION 'refused';
    END $$";

/// A program that is busy, or that fails at a call, ends no runner: the call is made again after a rest.
///
/// Scenario: the program serves the organisation `local`, with a pool `main` and its live token, both kept by hand, on a database that refuses each runner that registers: first as a lock that was not given in time, and then as a failure that the program does not know. Each time, a runner runs until it has asked twice what to do next, and is then had to retire.
///
/// Expected behavior:
/// - the calls are refused as `busy` and as a `bug`, each with the fix that the program wrote;
/// - each time, the runner registers twice, and each of the two calls went amiss;
/// - each time, it ended as retired, since a `retire` registers nobody.
#[tokio::test]
async fn a_program_that_is_busy_or_fails_is_called_again() {
    let test = fresh().await;
    let policy = folder("runner again", "OPS", "grace@example.com");
    let server = served(&test, &policy, "runner again", &[]);
    let bound = local(&test);
    pool(&bound, POOL).await;
    let own = token(&bound, LOCAL, POOL, 1).await;
    let program = program(&at(server.listen), &own, POOL);
    let runner = runner_of("runner-1", "1a2b3c4", POOL);

    let mut met = Vec::new();
    for fault in [BUSY, BUG] {
        test.kept(fault).await.unwrap();
        met.push((refused(&program, &runner), run(&runner, &program)));
    }
    drop(server);
    test.remove().await.unwrap();

    let expected = [
        (
            Code::Busy,
            "Make the same call again once the store answers: nothing is kept of it twice.",
        ),
        (
            Code::Bug,
            "Report the refusal, with the request that met it.",
        ),
    ];
    for ((stop, ended), (code, fix)) in met.into_iter().zip(expected) {
        assert_eq!(stop.refusal.code(), code, "{stop:?}");
        assert_eq!(stop.fix.as_deref(), Some(fix), "{code:?}");
        assert_eq!(ended, (Finished::Retired, vec![Went::Amiss; 2]), "{code:?}");
    }
}

/// What no program that serves answers a runner is met by its kind: a gateway's page and no answer at all are met by the same call after a rest; a refusal by the organisation, which a runner's own token always names, and a page that does not read each end it.
///
/// Scenario: a runner runs against three listeners that each answer its first call with a gateway's page, at 502, at 408 and at 429, and then listen no more; against an address where nothing listens; against a listener that answers `no_organisation`, with a fix; and against one that answers a page at 200. It is had to retire once it has asked twice what to do next.
///
/// Expected behavior:
/// - the first four went amiss twice, and ended as retired and unheard;
/// - the fifth ended with the refusal and its fix as they were written, and the last as `usage`, with the fix to give the place of the address the server's, each at the first call.
#[test]
fn what_no_program_answers_is_met_by_its_kind() {
    let token = made_up(LOCAL);
    let runner = runner_of("runner-1", "1a2b3c4", POOL);
    let runs = |address: &str| run(&runner, &program(address, &token, POOL));
    let refusal = Refusal::new(
        Code::NoOrganisation,
        "The token names another organisation.",
    );
    let written = Envelope::<()>::refused("register", refusal.clone(), "Mend it.", Vec::new());
    let written = serde_json::to_string(&written).unwrap();

    let gateways = [
        "502 Bad Gateway",
        "408 Request Timeout",
        "429 Too Many Requests",
    ]
    .map(|status| Canned::answering(answer(status, "<html>A gateway</html>")));
    let elsewhere = Canned::answering(answer("404 Not Found", &written));
    let page = Canned::answering(answer("200 OK", "<html>Welcome</html>"));
    let mut unheard: Vec<_> = gateways.iter().map(|one| runs(&one.address)).collect();
    unheard.push(runs(&nowhere()));
    let ended = [runs(&elsewhere.address), runs(&page.address)];

    assert_eq!(
        unheard,
        vec![(Finished::RetiredUnheard, vec![Went::Amiss; 2]); 4]
    );
    let [by_the_program, by_the_client] = ended.map(|(ended, went)| {
        assert_eq!(went, []);
        ending(ended)
    });
    assert_eq!(by_the_program, Stop::of(refusal, "Mend it."));
    assert_eq!(by_the_client.refusal.code(), Code::Usage);
    assert_eq!(
        by_the_client.fix.as_deref(),
        Some(
            "Give the pool's file the server's address, as `https://<host>`, or, where it runs on this machine, as `http://127.0.0.1:7171`: ask whoever runs the server for it."
        )
    );
    for listener in gateways.into_iter().chain([elsewhere, page]) {
        let asked = listener.asked();
        assert!(
            asked.starts_with("post /v1/orgs/local/pools/main/runner/register http/1.1\r\n"),
            "{asked}"
        );
    }
}

/// A server over TLS that is not believed ends a runner at its first call, since a person must mend it, and is sent nothing.
///
/// Scenario: a runner runs against a server over TLS whose certificate is signed by an authority that the test made, which the machine does not trust, and which would answer that the call was taken.
///
/// Expected behavior:
/// - the server hears nothing;
/// - the runner ended, before it asked what to do next, with a refusal, `usage`, for the certificate that was shown, and not for a machine where no authority is found.
#[test]
fn a_server_that_is_not_believed_ends_a_runner() {
    let taken = Envelope::answered("register", Acknowledged::default(), Vec::new());
    let taken = serde_json::to_string(&taken).unwrap();
    let (server, _) = vouched_for(answer("200 OK", &taken));
    let runner = runner_of("runner-1", "1a2b3c4", POOL);
    let address = server.address.clone();

    let (ended, went) = run(&runner, &program(&address, &made_up(LOCAL), POOL));

    assert_eq!(server.heard(), "");
    assert_eq!(went, []);
    assert_eq!(
        *ending(ended).refusal,
        Refusal::new(
            Code::Usage,
            &format!(
                "What answered at `{address}`, the address that the pool's file holds, showed a certificate that no authority trusted by this machine vouches for, so nothing was sent to it."
            ),
        )
    );
}

/// A runner gives a call up later than the program lets a `claim` wait, so that one that waits for all of its time is heard.
///
/// Scenario: a runner's program over HTTP is made, and asked for the longest that a call of its may take.
///
/// Expected behavior:
/// - it is 45 seconds;
/// - it is longer than the most that the program lets a `claim` wait.
#[test]
fn a_runner_gives_a_call_up_later_than_a_claim_may_wait() {
    let bound = program("http://127.0.0.1:7171", &made_up(LOCAL), POOL).bound();

    assert_eq!(bound, Some(Duration::from_secs(45)));
    let longest = Duration::from_secs(flow_application::LONGEST_WAIT_SECONDS.into());
    assert!(bound > Some(longest), "{bound:?}");
}
