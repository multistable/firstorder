// SPDX-License-Identifier: Apache-2.0
//! A scripted turn whole: the built program in that role, started by the launcher for a machine from the files of its attempt, against a program that serves, whose pool a runner works; and, by a front of the test's own, what it calls, by which token, and how it ends where it is asked to, killed or refused.

use std::ffi::OsString;
use std::fs::{self, File};
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::Request;
use axum::http::Method;
use board_ports::ArrivalKind;
use client::Server;
use runner::suite::{attempt, claim};
use runner::{
    Ending, Finished, Launcher as _, MachineLauncher, Orders, Process, Program, ProgramOverHttp,
    Runner, Standing, Waits, Word,
};
use serde_json::{Value, json};
use tokio::net::TcpListener;
use wire::board::Seconds;
use wire::flow::{
    Acknowledged, AttemptRef, ClaimedArrival, EndedArrival, Ending as TurnEnding, HandedClaim,
    ReportAnswer, ReturnedLoss, Spend, StartedArrival, UsdMicros, WorkOrder,
};
use wire::{Code, Envelope, Open, Refusal, Sample as _};

use super::called::offered;
use super::listed::held;
use super::pool::{NEVER, OnThisMachine, SUPERVISOR};
use crate::by_hand::told;
use crate::calls::served;
use crate::cards::http::{Canned, answer};
use crate::endpoints::runners::{pool, token};
use crate::policy::folder;
use crate::serve::{LOCAL, LOOPBACK, beating, engine_of, fresh, local};

/// The pool whose runner calls here.
const POOL: &str = "main";

/// The token that an attempt is claimed with here.
const FIRST: &str = "fo_attempt_acme_the-first";

/// The token that a report's answer gives here.
const SECOND: &str = "fo_attempt_acme_the-second";

/// What a front was asked, in order: each call's method and path, the token that it showed, and its body.
pub(super) type Asked = Vec<(String, String, Value)>;

/// Returns the launcher over the place of `pool` that starts the built program as a scripted turn, which calls the server at `server` and reads `words` after the role's own, and that waits for as long as a turn that is asked to end takes.
fn scripted(pool: &OnThisMachine, server: &str, words: &[PathBuf]) -> MachineLauncher {
    let role = OsString::from(turn::SCRIPTED);
    let words = words.iter().map(|word| word.clone().into_os_string());
    let program = Program {
        path: SUPERVISOR.into(),
        arguments: [role].into_iter().chain(words).collect(),
        environment: vec![(client::URL_VARIABLE.into(), server.into())],
    };
    let waits = Waits {
        start: NEVER,
        grace: NEVER,
        gone: NEVER,
    };
    pool.under(SUPERVISOR, program, waits)
}

/// Returns the claim of card 1's first attempt, with the token [`FIRST`] and no word of when it was handed out.
pub(super) fn claimed() -> HandedClaim {
    HandedClaim {
        attempt_token: FIRST.to_owned().try_into().unwrap(),
        ..claim(attempt(1))
    }
}

/// Returns the script of `steps`, a file beside the place of `pool`.
fn script(pool: &OnThisMachine, steps: &Value) -> PathBuf {
    let path = pool.place().with_file_name("script");
    fs::write(&path, json!({"steps": steps}).to_string()).unwrap();
    path
}

/// Waits until nothing of card 1's first attempt holds its output, and returns what became of its process and what it printed.
fn over(pool: &OnThisMachine, launcher: &MachineLauncher) -> (Process, String) {
    let out = pool.folder(attempt(1)).join("out");
    File::open(&out).unwrap().lock_shared().unwrap();
    let process = launcher.process(attempt(1)).unwrap().unwrap();
    (process, fs::read_to_string(out).unwrap())
}

/// Returns `result` as a server answers it.
fn enveloped(result: impl serde::Serialize) -> String {
    serde_json::to_string(&Envelope::answered("turn", result, Vec::new())).unwrap()
}

/// Serves the report and the end of a turn host while `playing` runs, which is handed the server's address and where each call is told once it came, and returns what `playing` returned and what the server was asked. It answers its first call with `first`, where that is a report; each other report, that the turn goes on; an end, that it was taken; and a read, which no turn makes, with the work order of card 2's first attempt.
pub(super) async fn fronted<T: Send + 'static>(
    first: ReportAnswer,
    playing: impl FnOnce(&str, &Receiver<()>) -> T + Send + 'static,
) -> (T, Asked) {
    let kept = Arc::new(Mutex::new(Asked::new()));
    let (tell, told) = mpsc::channel();
    let asked = Arc::clone(&kept);
    let answers = move |request: Request| {
        let (asked, tell, first) = (Arc::clone(&asked), tell.clone(), first.clone());
        async move {
            let (head, body) = request.into_parts();
            let body = axum::body::to_bytes(body, 1 << 16).await.unwrap();
            let path = head.uri.path().to_owned();
            let call = (
                format!("{} {path}", head.method),
                head.headers["authorization"].to_str().unwrap().to_owned(),
                serde_json::from_slice(&body).unwrap_or_default(),
            );
            let mut asked = asked.lock().unwrap();
            asked.push(call);
            let _ = tell.send(());
            let goes_on = ReportAnswer {
                stop: false,
                attempt_token: None,
            };
            if head.method == Method::GET {
                return enveloped(claim(attempt(2)).work_order);
            }
            match path.rsplit('/').next() {
                Some("report") if asked.len() == 1 => enveloped(first),
                Some("report") => enveloped(goes_on),
                Some(_) | None => enveloped(Acknowledged::default()),
            }
        }
    };
    let socket = TcpListener::bind(LOOPBACK).await.unwrap();
    let address = format!("http://{}", socket.local_addr().unwrap());
    let playing = tokio::task::spawn_blocking(move || playing(&address, &told));
    let played = tokio::select! {
        played = playing => played.unwrap(),
        ended = axum::serve(socket, Router::new().fallback(answers)) => panic!("the server ended: {ended:?}"),
    };
    let asked = std::mem::take(&mut *kept.lock().unwrap());
    (played, asked)
}

/// Returns the answer to a report that lets the turn go on, and gives it `anew`, where that is a token.
pub(super) fn goes_on(anew: Option<&str>) -> ReportAnswer {
    ReportAnswer {
        stop: false,
        attempt_token: anew.map(|text| text.to_owned().try_into().unwrap()),
    }
}

/// Returns what each call of `asked` was made to: its method and its path.
pub(super) fn paths(asked: &Asked) -> Vec<&str> {
    asked.iter().map(|(to, ..)| to.as_str()).collect()
}

/// Returns where the first turn of card 1 is told `act`, as the first of its calls names it.
pub(super) fn at(act: &str) -> String {
    let card = attempt(1).card;
    format!("POST /v1/orgs/acme/turns/{card}/1/{act}")
}

/// Returns how the last call of `asked` tells that the turn ended.
pub(super) fn how(asked: &Asked) -> &Value {
    &asked.last().unwrap().2["how"]
}

/// A pool plays a turn to its end by a script: its runner claims the attempt, the built program is started from it as a scripted turn, and the program that serves is told that the attempt ran and that its turn completed, having spent nothing.
///
/// Scenario: the program's front serves the organisation `local`, made on an empty test database, and its engine runs beside it; there are a pool `main` and its live token, both kept by hand, and an attempt is offered to that pool, of a card that the board does not hold, so that the engine takes nothing of what arrives for it. A runner that was given no key to check its work orders by runs over a launcher for a machine that starts the built program as a scripted turn, until its pool holds nothing again, and is then had to retire.
///
/// Expected behavior:
/// - the runner ends as retired;
/// - the program was told three things of the attempt: that `runner-1` claimed it for the pool; that it was heard to run; and that it ended as completed, with nothing spent.
#[tokio::test]
async fn a_pool_plays_a_scripted_turn_to_its_end() {
    let test = fresh().await;
    let policy = folder("scripted whole", "OPS", "grace@example.com");
    let server = served(&test, &policy, "scripted whole", &[]);
    let engine = beating(&mut engine_of(&test));
    let bound = local(&test);
    pool(&bound, POOL).await;
    let own = token(&bound, LOCAL, POOL, 1).await;
    let mut order = WorkOrder::samples().remove(0);
    order.org = LOCAL.parse().unwrap();
    order.pool = POOL.parse().unwrap();
    offered(&test, &order).await;
    let machine = OnThisMachine::staying("scripted-whole");
    let address = format!("http://{}", server.listen);
    let launcher = scripted(&machine, &address, &[]);
    let file = "the pool's file";
    let program = Server::given((&address, file), (own, file)).unwrap();
    let program = ProgramOverHttp::new(program, POOL.parse().unwrap());
    let runner = Runner {
        id: "runner-1".parse().unwrap(),
        version: "1.2.3".parse().unwrap(),
        build: "1a2b3c4".parse().unwrap(),
        pool: program.pool().clone(),
        waits: Seconds::new(NonZeroU32::MIN),
        orders: Orders::Unchecked,
    };
    let mut registered = false;

    let ended = runner.run(
        &program,
        &launcher,
        || order.not_after,
        |_| {
            let over = registered && launcher.held().unwrap().is_empty();
            registered = true;
            if over { Word::Retire } else { Word::GoOn }
        },
    );
    let arrived = told(&bound).await;
    drop((server, engine));
    test.remove().await.unwrap();

    assert_eq!(ended, Finished::Retired);
    let AttemptRef {
        card,
        turn,
        attempt,
    } = order.attempt_ref();
    let claimed = ClaimedArrival {
        card,
        turn,
        attempt,
        pool: POOL.parse().unwrap(),
        runner: "runner-1".parse().unwrap(),
    };
    let started = StartedArrival {
        card,
        turn,
        attempt,
    };
    let completed = EndedArrival {
        card,
        turn,
        attempt,
        how: Open::Known(TurnEnding::Completed),
        spend: Spend {
            usd_micros: UsdMicros::default(),
        },
        read_through: None,
    };
    assert_eq!(
        arrived,
        [
            (Open::Known(ArrivalKind::Claimed), json!(claimed)),
            (Open::Known(ArrivalKind::Started), json!(started)),
            (Open::Known(ArrivalKind::Ended), json!(completed)),
        ]
    );
}

/// A scripted turn plays the work order that its launcher left, and says that no agent runs.
///
/// Scenario: the launcher starts the claim of card 1's first attempt, against a front that takes its reports and its end.
///
/// Expected behavior:
/// - every call is card 1's: three reports and an end;
/// - the program exits with 0, having printed the sentence that no agent runs and how the turn ended, and nothing else.
#[tokio::test]
async fn a_scripted_turn_plays_the_order_that_its_launcher_left() {
    let ((process, printed), asked) = fronted(goes_on(None), |address, _| {
        let pool = OnThisMachine::staying("scripted-order");
        let launcher = scripted(&pool, address, &[]);
        launcher.start(&claimed()).unwrap();
        over(&pool, &launcher)
    })
    .await;

    let report = at("report");
    assert_eq!(
        paths(&asked),
        [&report, &report, &report, &at("end")].map(String::as_str)
    );
    assert_eq!(process, Process::Ended(Ending::Exited(0)));
    assert_eq!(
        printed,
        "No agent runs here: a script stands in for one, does no work and spends nothing.\nThe turn ended as \"completed\".\n"
    );
}

/// A token that a report's answer gives stands in the place of the attempt's first one, and no file holds the first any more.
///
/// Scenario: the launcher starts an attempt whose first report is answered with a token anew.
///
/// Expected behavior:
/// - the first call shows the token of the claim, and each after it the other;
/// - once the turn ended, the attempt's file of the token holds the other, and no file that the program can reach holds the first.
#[tokio::test]
async fn a_renewed_token_stands_in_the_place_of_the_first() {
    let ((kept, files), asked) = fronted(goes_on(Some(SECOND)), |address, _| {
        let pool = OnThisMachine::staying("scripted-token");
        let launcher = scripted(&pool, address, &[]);
        launcher.start(&claimed()).unwrap();
        over(&pool, &launcher);
        let work = pool.folder(attempt(1)).join("work");
        let files: Vec<_> = fs::read_dir(&work)
            .unwrap()
            .map(|file| fs::read_to_string(file.unwrap().path()).unwrap())
            .collect();
        (fs::read_to_string(work.join("token")).unwrap(), files)
    })
    .await;

    let shown: Vec<_> = asked.iter().map(|(_, shown, _)| shown.as_str()).collect();
    let [first, second] = [FIRST, SECOND].map(|token| format!("Bearer {token}"));
    assert_eq!(
        shown,
        [&first, &second, &second, &second].map(String::as_str)
    );
    assert_eq!(kept, SECOND);
    assert!(files.len() >= 2, "{files:?}");
    for file in files {
        assert!(!file.contains(FIRST), "{file}");
    }
}

/// The minutes of a scripted turn count from when its claim was handed out, as the launcher writes it down, and not from when its program began.
///
/// Scenario: the launcher starts a claim that was handed out years ago, whose order gives it 240 minutes.
///
/// Expected behavior:
/// - the turn reports once, and then tells that it ended over its deadline.
#[tokio::test]
async fn a_scripted_turns_minutes_count_from_its_claim() {
    let (_, asked) = fronted(goes_on(None), |address, _| {
        let pool = OnThisMachine::staying("scripted-claimed");
        let launcher = scripted(&pool, address, &[]);
        let claimed = HandedClaim {
            claimed: Some(serde_json::from_value(json!("2020-01-01T00:00:00Z")).unwrap()),
            ..claimed()
        };
        launcher.start(&claimed).unwrap();
        over(&pool, &launcher)
    })
    .await;

    assert_eq!(paths(&asked), [at("report"), at("end")]);
    assert_eq!(how(&asked), "over_deadline");
}

/// A scripted turn that its launcher asks to end tells that it stopped, and is gone; one that is killed tells nothing, and is lost as crashed.
///
/// Scenario: a turn is played twice by a script that waits for an hour, and once the server has heard its first report, the attempt is removed the first time, and the word to end it at once is written to its supervisor the second.
///
/// Expected behavior:
/// - the removal succeeds, and the server was told that the turn ended as stopped;
/// - the turn that was killed made its first report and no other call, and the pool holds its attempt as lost, crashed.
#[tokio::test]
async fn a_scripted_turn_that_is_asked_to_end_stops_and_one_that_is_killed_is_lost() {
    let hour = json!([{"step": "wait", "seconds": 3600}]);
    let steps = hour.clone();
    let (removal, stopped) = fronted(goes_on(None), move |address, heard| {
        let pool = OnThisMachine::staying("scripted-asked");
        let launcher = scripted(&pool, address, &[script(&pool, &steps)]);
        launcher.start(&claimed()).unwrap();
        heard.recv().unwrap();
        launcher.remove(attempt(1))
    })
    .await;
    let (listed, killed) = fronted(goes_on(None), move |address, heard| {
        let pool = OnThisMachine::staying("scripted-killed");
        let launcher = scripted(&pool, address, &[script(&pool, &hour)]);
        launcher.start(&claimed()).unwrap();
        heard.recv().unwrap();
        fs::write(pool.folder(attempt(1)).join("words"), "kill\n").unwrap();
        over(&pool, &launcher);
        launcher.held().unwrap()
    })
    .await;

    assert_eq!(removal, Ok(()));
    assert_eq!(paths(&stopped), [at("report"), at("end")]);
    assert_eq!(how(&stopped), "stopped");
    assert_eq!(paths(&killed), [at("report")]);
    assert_eq!(
        listed,
        [held(attempt(1), Standing::Lost(ReturnedLoss::Crashed))]
    );
}

/// A script's file with a step that the program does not know ends its turn as failed, once, and is no loss of the attempt, which would have it played again.
///
/// Scenario: the launcher starts an attempt whose script holds a report and then the step `proof`.
///
/// Expected behavior:
/// - the server hears the first report, and that the turn ended as failed;
/// - the program exits with 0, having printed the step that it does not know.
#[tokio::test]
async fn a_script_with_a_step_that_is_not_known_ends_its_turn_once() {
    let ((process, printed), asked) = fronted(goes_on(None), |address, _| {
        let pool = OnThisMachine::staying("scripted-unknown");
        let steps = json!([{"step": "report", "doing": "One."}, {"step": "proof"}]);
        let launcher = scripted(&pool, address, &[script(&pool, &steps)]);
        launcher.start(&claimed()).unwrap();
        over(&pool, &launcher)
    })
    .await;

    assert_eq!(paths(&asked), [at("report"), at("end")]);
    assert_eq!(how(&asked), "failed");
    assert_eq!(process, Process::Ended(Ending::Exited(0)));
    assert!(printed.contains("`proof`"), "{printed}");
}

/// A scripted turn that the server refuses for good says why, with what to do about it, and exits by the refusal's own status, so that its attempt is lost and not taken for one that ended.
///
/// Scenario: a listener answers the first report that the attempt's token has ended, with a fix.
///
/// Expected behavior:
/// - the program exits with the status of that refusal, which is not 0;
/// - it printed the refusal's sentence and its fix, and not the token.
#[test]
fn a_scripted_turn_that_is_refused_exits_by_its_refusal() {
    let refusal = Refusal::new(Code::TokenEnded, "The token has ended.");
    let status = refusal.exit();
    let written = Envelope::<()>::refused("report", refusal, "Claim it again.", Vec::new());
    let written = serde_json::to_string(&written).unwrap();
    let front = Canned::answering(answer("401 Unauthorized", &written));
    let pool = OnThisMachine::staying("scripted-refused");
    let launcher = scripted(&pool, &front.address, &[]);

    launcher.start(&claimed()).unwrap();
    let (process, printed) = over(&pool, &launcher);

    assert_ne!(status, 0);
    assert_eq!(process, Process::Ended(Ending::Exited(status)));
    assert!(
        printed.contains("The token has ended. Claim it again."),
        "{printed}"
    );
    assert!(!printed.contains(FIRST), "{printed}");
}
