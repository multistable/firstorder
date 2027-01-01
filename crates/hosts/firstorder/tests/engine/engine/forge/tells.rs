// SPDX-License-Identifier: Apache-2.0
//! What is told of a consent, and what is not: the one log line of an asking that says nothing of the person, and that no line, no failure, no answer of a beat and no row but the consent's own holds its code.

use access_application::{App, ConsentCode, ConsentOutcome, Installation, NewConsent};
use access_ports::suite::actor;
use flow_application::Failed;
use flow_processes::{Calls, Rotation, beat};
use landing_application::testing::ScriptedExchange;
use landing_application::{Owned, Unowned};
use serde_json::{Value, json};
use tracing::Level;
use wire::access::ConsentId;

use super::super::organisations::Outside;
use super::super::{Both, back};
use super::{Stands, exchanging, theirs};
use crate::captured::Captured;

/// What every code of the test that looks for one holds, and nothing else that it keeps.
const CODE: &str = "made-up-code-";

/// Makes three functions in the database, before any line is kept of what it is asked, since each names what no line may hold. `holders` answers the name of each table that holds a text in any row, in order, with a space after each. `in_the_consents_alone` fails where any table but the consents' holds a code, or where that one holds none; and `in_no_table` where any holds one, or any but the installations' the account's name.
const CHECKS: &str = "CREATE FUNCTION holders(sought text) RETURNS text LANGUAGE plpgsql AS $$
    DECLARE
        each record;
        holds boolean;
        said text := '';
    BEGIN
        FOR each IN SELECT schemaname, tablename FROM pg_tables
            WHERE schemaname NOT IN ('pg_catalog', 'information_schema') ORDER BY tablename
        LOOP
            EXECUTE format(
                'SELECT EXISTS (SELECT FROM %I.%I AS each_row WHERE position($1 IN each_row::text) > 0)',
                each.schemaname, each.tablename
            ) INTO holds USING sought;
            IF holds THEN said := said || each.tablename || ' '; END IF;
        END LOOP;
        RETURN said;
    END $$;
    CREATE FUNCTION in_the_consents_alone() RETURNS void LANGUAGE plpgsql AS $$ BEGIN
        ASSERT holders('made-up-code-') = 'consents ', holders('made-up-code-');
    END $$;
    CREATE FUNCTION in_no_table() RETURNS void LANGUAGE plpgsql AS $$ BEGIN
        ASSERT holders('made-up-code-') = '', holders('made-up-code-');
        ASSERT holders('octo-org') = 'installations ', holders('octo-org');
    END $$";

/// Keeps an organisation, `beta`, to which the installation that GitHub numbers 2 is bound, and in which the engine has nothing to do: so that no line of a unit of its own names it.
const ELSEWHERE: &str = "INSERT INTO organisations (id, made) VALUES ('beta', now());
    INSERT INTO routes (app, installation, organisation) VALUES ('github', '2', 'beta')";

/// Begins to keep every line that this test's thread logs at `level` and above, each with its level and its fields alone.
fn listening(level: Level) -> Captured {
    Captured::by(|kept| {
        tracing_subscriber::fmt()
            .json()
            .flatten_event(true)
            .without_time()
            .with_target(false)
            .with_max_level(level)
            .with_writer(kept)
            .finish()
    })
}

/// Returns each line of `logged` that tells of an asking, in the order of the consents' ids.
fn askings(logged: &Captured) -> Vec<Value> {
    let lines = logged.lines().into_iter();
    let read = lines.map(|line| serde_json::from_str(&line).unwrap());
    let mut of_askings: Vec<Value> = read
        .filter(|line: &Value| line["event"] == "flow.binding")
        .collect();
    of_askings.sort_by_key(|line| line["consent"].to_string());
    of_askings
}

/// An asking that fails for what whoever runs the program set for its app, or since the forge itself failed, is one log line, which names the organisation, the consent and the case; and an answer that is of the person, or that the installation is theirs, is none.
///
/// Scenario: seven members each bring back a consent at 5 s, and the engine beats at 10 s over a forge that answers each code another way: that the app's settings are not taken; that it cannot be reached; that it failed once it had taken the code; that the account is not the person's; that the code is worth nothing; that the members are not to be read; and that the installation is the person's. Then an eighth brings back one at 55 s, and an engine that was told of no app beats at 60 s, when the first two are asked of again.
///
/// Expected behavior:
/// - the first is one line at `error`, with the code `forge_app_misconfigured`, and the second and the third one each at `warn`, with the code of the forge's failure;
/// - the other four are none;
/// - at 60 s each of the three that wait is one line as the first's.
#[tokio::test]
async fn an_asking_that_fails_for_no_fault_of_the_persons_is_one_log_line() {
    let both = Both::create().await;
    let answers = [
        Err(Unowned::Misconfigured),
        Err(Unowned::Failed(Failed::Unreachable)),
        Err(Unowned::Spent(Failed::Unreadable)),
        Err(Unowned::NotTheirs),
        Err(Unowned::Lost),
        Err(Unowned::MembersUnread),
        Ok(theirs()),
    ];
    let outside = exchanging((1..).zip(answers.map(|answer| vec![answer])));
    for n in 1..=7 {
        both.admits(n).await;
        both.brings(5, n, n.into()).await;
    }
    both.admits(8).await;

    let logged = listening(Level::INFO);
    both.works_over(None, &[10], &outside).await;
    let first = askings(&logged);
    drop(logged);
    both.brings(55, 8, 8).await;
    let logged = listening(Level::INFO);
    both.works_over(None, &[60], Outside::default()).await;
    let second = askings(&logged);
    both.remove().await;

    let line = |level: &str, n: u8, code: &str| {
        json!({
            "level": level,
            "event": "flow.binding",
            "outcome": "failed",
            "org": "local",
            "consent": ConsentId::numbered(n.into()),
            "code": code,
        })
    };
    let misconfigured = |n| line("ERROR", n, "forge_app_misconfigured");
    let failed = [
        misconfigured(1),
        line("WARN", 2, "forge_unreachable"),
        line("WARN", 3, "forge_unreadable"),
    ];
    assert_eq!(first, failed);
    assert_eq!(second, [1, 2, 8].map(misconfigured));
}

/// A consent's code is nowhere but in the consent's own row, and there only while the consent waits: no log line at any level, no answer of a beat or of a call and no failure writes it, nor whom the forge knows the account as, nor which organisation has an installation that is bound elsewhere.
///
/// Scenario: four members each bring back a consent at 5 s, and one of them brings back his again, which is refused. The engine beats at 50 s over a forge that says that the first two installations are the person's, the second of which another organisation, `beta`, has already; that the code of the third is worth nothing; and that it cannot be reached for the fourth, which it says each time until that ends as lost at 410 s. Every line that the program, its stores and their driver log is kept.
///
/// Expected behavior:
/// - while the fourth waits, the table of the consents holds a code, and no other table does;
/// - once all four have ended, no table does, and the installations' alone holds the account's name;
/// - no line, no answer and no failure holds a code, the account's name or the name of `beta`;
/// - the first and the second did end as bound and as bound elsewhere, so that each way was gone.
#[tokio::test]
async fn nothing_but_the_row_of_a_consent_that_waits_holds_its_code() {
    let both = Both::create().await;
    both.empty.kept(CHECKS).await.unwrap();
    both.empty.kept(ELSEWHERE).await.unwrap();
    let exchange = ScriptedExchange::default();
    let unreachable = Err(Unowned::Failed(Failed::Unreachable));
    let answers: [Vec<Result<Owned, Unowned>>; 4] = [
        vec![Ok(theirs())],
        vec![Ok(theirs())],
        vec![Err(Unowned::Lost)],
        vec![unreachable; 8],
    ];
    for (n, each) in (1_u8..).zip(answers) {
        exchange.script(&format!("{CODE}{n}"), each);
    }
    let consent_of = |n: u8| NewConsent {
        id: ConsentId::numbered(n.into()),
        member: actor(n),
        installation: Installation::numbered(App::GitHub, n.into()),
        code: ConsentCode::read(&format!("{CODE}{n}")).unwrap(),
    };
    for n in 1..=4 {
        both.admits(n).await;
    }
    let outside = Outside {
        exchange: Some(exchange),
        ..Outside::default()
    };

    let logged = listening(Level::TRACE);
    let mut said = Vec::new();
    for n in 1..=4 {
        both.brought(5, &consent_of(n)).await.unwrap();
    }
    said.push(format!("{:?}", both.brought(6, &consent_of(4)).await));
    let mut calls = Calls::default();
    let (mine, rotation) = (&mut None, &mut Rotation::default());
    for seconds in [50, 60, 110, 210, 410] {
        let engine = both.engine(seconds, &outside);
        let beaten = Box::pin(beat(&engine, mine, &mut calls, rotation)).await;
        said.push(format!("{beaten:?} {:?}", back(&mut calls).await));
        if seconds == 50 {
            let alone = both.empty.kept("SELECT in_the_consents_alone()").await;
            alone.unwrap();
        }
    }
    both.empty.kept("SELECT in_no_table()").await.unwrap();
    said.extend(logged.lines());
    drop(logged);
    let bound = both.stands(ConsentId::numbered(1), 1).await;
    let elsewhere = both.stands(ConsentId::numbered(2), 2).await;
    let (ours, lines) = (both.organisation.clone(), said.len());
    both.remove().await;

    assert_eq!(bound, Stands::bound(&ours, 50));
    let outcome = elsewhere.ended.map(|(outcome, _)| outcome);
    assert_eq!(outcome, Some(ConsentOutcome::Elsewhere));
    assert!(lines > 6, "no line was kept: {said:?}");
    for text in said {
        for secret in [CODE, "octo-org", "beta"] {
            assert!(!text.contains(secret), "{secret} is written: {text}");
        }
    }
}
