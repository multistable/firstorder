// SPDX-License-Identifier: Apache-2.0
//! `pool run` in the test's own process, over a cluster in memory, since no check of the repository has a cluster: in which order it asks whom, and how a signal ends it; in `ends`, what else ends it, or a session of its pool's; and, in `judged`, what it judges before it asks anybody. The program that it calls stands in `stand_in`; one test of `serve`'s has it call the program itself. What only a cluster shows, how the built program finds the one that it is in, and that one's own certificate, no test shows.

mod ends;
mod judged;
mod stand_in;

use std::ffi::OsStr;
use std::fs::{self, Permissions};
use std::num::NonZeroU32;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use cli::{Refused, Rested, Running, Timer};
use runner::ClusterLauncher;
use runner::testing::{ClusterInMemory, ClusterPlay};
use serde_json::{Value, json};
use tokio::runtime::Builder;
use wire::board::Seconds;
use wire::flow::{AttemptRef, ClaimAnswer, HandedClaim, PoolSessions, WorkOrder};
use wire::{Code, PoolRan, RunnerEnd, Sample as _, Saying};

use self::stand_in::StandIn;
use super::{Goes, Ready};
use crate::machine::runtime;
use crate::refused::parts;
use crate::serve::{Folder, signed};

/// The token of the pool, made up, of the organisation that each line names.
const TOKEN: &str = "fo_pool_acme_one";

/// Another token of the same organisation's.
const ANOTHER: &str = "fo_pool_acme_two";

/// What a line of `pool run` names, each in a file of a folder of the test's own.
pub(crate) struct Line {
    /// The folder.
    folder: Folder,
    /// The private half of the engine's key.
    pub(crate) engine: PathBuf,
    /// Its public half.
    order_key: PathBuf,
}

impl Line {
    /// Writes the files of the test `test`: the pool's `token`, the engine's key, and the values of a pool's sessions.
    pub(crate) fn new(test: &str, token: &str) -> Self {
        let folder = Folder::new(test);
        let [engine, order_key] = folder.key("engine");
        let line = Self {
            folder,
            engine,
            order_key,
        };
        line.writes("sessions.json", &json!(PoolSessions::sample()).to_string());
        line.shows(token);
        line
    }

    /// Returns the path of the file `name`.
    fn at(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    /// Writes `text` to the file `name`, which everybody may read.
    fn writes(&self, name: &str, text: &str) {
        fs::write(self.at(name), text).unwrap();
        fs::set_permissions(self.at(name), Permissions::from_mode(0o644)).unwrap();
    }

    /// Writes `token`, and the end of its line, to the token's file, which its owner alone may read.
    fn shows(&self, token: &str) {
        self.writes("token", &format!("{token}\n"));
        fs::set_permissions(self.at("token"), Permissions::from_mode(0o600)).unwrap();
    }

    /// Returns what the line asks to run: the pool `main` of `organisation`, by its files.
    pub(crate) fn running(&self, organisation: &str) -> Running {
        Running {
            organisation: organisation.parse().unwrap(),
            pool: "main".parse().unwrap(),
            namespace: "sessions".to_owned(),
            pool_token: self.at("token"),
            order_key: self.order_key.clone(),
            sessions: self.at("sessions.json"),
        }
    }
}

/// The time of a command as a test has it pass: what each rest comes to is the test's to say, and none waits.
struct Paced<'a>(&'a mut dyn FnMut(Duration) -> Rested);

impl Timer for Paced<'_> {
    fn passed(&self) -> Duration {
        Duration::ZERO
    }

    fn rest(&mut self, time: Duration) -> Rested {
        (self.0)(time)
    }
}

/// Runs what `running` says against the program at `address` and over `cluster`, as the command does once it knows its cluster, but that each `claim` waits for a second at most; `rests` says what each rest comes to, and `saying` whether its line went out.
pub(crate) fn ran(
    (address, running): (&str, Running),
    cluster: &ClusterInMemory,
    rests: &mut dyn FnMut(Duration) -> Rested,
    saying: &mut dyn FnMut(&Saying) -> bool,
) -> Result<PoolRan, Box<Refused>> {
    let mut ready = Ready::read(Some(OsStr::new(address)), running)?;
    ready.runner.waits = Seconds::new(NonZeroU32::MIN);
    let mut builder = Builder::new_multi_thread();
    builder.worker_threads(1);
    let runtime = runtime(builder)?;
    let namespace = ready.cluster.namespace.clone();
    let asked = {
        let _within = runtime.enter();
        cluster.asked_by(ready.cluster)
    };
    let launcher = ClusterLauncher::over(runtime, asked, ready.sessions);
    let goes = Goes {
        runner: &ready.runner,
        calls: &ready.calls,
        launcher: &launcher,
        namespace: &namespace,
    };
    let now = || WorkOrder::samples()[0].not_after;
    goes.until_it_ends(now, &mut Paced(rests), saying)
}

/// Returns what has a runner go on for `whole` rests, and then tells it that a signal came.
pub(crate) fn after(mut whole: usize) -> impl FnMut(Duration) -> Rested {
    move |_| {
        if whole == 0 {
            return Rested::Interrupted;
        }
        whole -= 1;
        Rested::Whole
    }
}

/// Returns the claim of the first attempt of the card numbered `card`, for the pool `main` of `acme`, whose order the key in the file `key` signed.
fn claim(card: u8, key: &Path) -> HandedClaim {
    let mut order = WorkOrder::samples().remove(0);
    let card = format!("00000000-0000-0000-0000-0000000000{card:02}");
    (order.card, order.org) = (card.parse().unwrap(), "acme".parse().unwrap());
    order.pool = "main".parse().unwrap();
    let sample = json!(ClaimAnswer::samples()[0]);
    let claim = json!({
        "card": order.card,
        "turn": order.turn,
        "attempt": order.attempt,
        "attempt_token": sample["claims"][0]["attempt_token"],
        "work_order": order,
        "signed_order": signed(key, json!(order).to_string()),
    });
    serde_json::from_value(claim).unwrap()
}

/// Returns the one Job that `cluster` has of `attempt`, if it has one.
pub(crate) fn job(cluster: &ClusterInMemory, attempt: AttemptRef) -> Option<Value> {
    let paths = cluster.paths().into_iter();
    let jobs = paths.filter(|path| path.contains("/jobs/"));
    let mut jobs = jobs.filter_map(|path| cluster.object(&path));
    jobs.find(|job| job["metadata"]["labels"]["firstorder-card"] == json!(attempt.card))
}

/// A runner registers, says so, starts what its engine signed and nothing else, hands the rest back, and retires once a signal comes: each call shows the pool's token, from one runner and over one connection.
///
/// Scenario: a program hands the first `claim` two attempts, of which the engine signed the first's order, and another key the second's. The runner that a line says is run over a cluster that plays itself, and a signal comes as it rests after that round.
///
/// Expected behavior:
/// - it answers that it `retired`, and the program heard `register`, `claim`, `return` and `retire`, in that order, each with the token of the file, by one runner and over one connection;
/// - it said one line, that this runner registered, for the pool `main` of `acme`, in the namespace `sessions`;
/// - the first attempt's session began once, with the order in the text that was signed, and its Job gives it the program's address and the engine's public half;
/// - the second has no Job, and was handed back as never started, for a wrong signature.
#[test]
fn a_runner_starts_what_its_engine_signed_and_retires_on_a_signal() {
    let line = Line::new("pool-run", TOKEN);
    let [another, _] = line.folder.key("another");
    let claims = [claim(1, &line.engine), claim(2, &another)];
    let program = StandIn::handing(vec![claims.to_vec()]);
    let cluster = ClusterInMemory::controlled();
    let mut said = Vec::new();

    let ended = ran(
        (&program.address, line.running("acme")),
        &cluster,
        &mut after(1),
        &mut |saying| {
            said.push(json!(saying));
            true
        },
    );

    let ended = ended.map_err(|refused| parts(&refused)).unwrap().ended;
    assert_eq!(ended, RunnerEnd::Retired);
    assert_eq!(program.calls(), ["register", "claim", "return", "retire"]);
    let heard = program.heard();
    let first = &heard[0];
    for one in &heard {
        assert_eq!((one.token.as_str(), one.from), (TOKEN, first.from));
        assert_eq!(one.body["runner"], first.body["runner"], "{one:?}");
    }
    let registered = json!({
        "said": "registered",
        "organisation": "acme",
        "pool": "main",
        "namespace": "sessions",
        "runner": first.body["runner"],
    });
    assert_eq!(said, [registered]);

    let [started, refused] = claims;
    let begun = cluster.begun(started.attempt_ref());
    assert_eq!(begun.len(), 1);
    assert_eq!(
        begun[0]["order"],
        started.signed_order.as_ref().unwrap().text.as_bytes()
    );
    let job = job(&cluster, started.attempt_ref()).unwrap();
    let given = |name: &str| {
        let env = &job["spec"]["template"]["spec"]["containers"][0]["env"];
        let mut env = env.as_array().unwrap().iter();
        env.find(|one| one["name"] == name).unwrap()["value"].clone()
    };
    assert_eq!(given("FIRSTORDER_URL"), json!(program.address));
    let words = |text: &str| text.split_whitespace().collect::<String>();
    let public = fs::read_to_string(&line.order_key).unwrap();
    let order_key = given("FIRSTORDER_ORDER_KEY");
    assert_eq!(words(order_key.as_str().unwrap()), words(&public));

    assert_eq!(self::job(&cluster, refused.attempt_ref()), None);
    let back = &heard[2].body;
    assert_eq!(
        (&back["card"], &back["how"], &back["why"]),
        (
            &json!(refused.card),
            &json!("never_started"),
            &json!("wrong_signature")
        )
    );
}

/// A runner that its own cluster refuses, or does not show that it is the cluster, ends before it registers, so that the runner that stands is never told that another took its place.
///
/// Scenario: a runner registers, and as it says so, before its first `claim`, three more runners of the same pool are run, each to its end: one whose cluster shows a certificate that nobody vouches for, one whose cluster answers the list with 403, and one whose cluster answers it with 401. Then the first goes round once, and a signal comes.
///
/// Expected behavior:
/// - the first retires well, and the program heard no call but its own `register`, `claim` and `retire`;
/// - each of the three is refused `usage`: the first in the words of what answered, and the others by the namespace and the status, the second with the command of `kubectl` that says whether its Role is bound;
/// - the second's details name the flag `--namespace`, and the other two have none, since no flag mends either.
#[test]
fn a_runner_that_its_cluster_refuses_takes_nobodys_place() {
    let line = Line::new("pool-refused", TOKEN);
    let program = StandIn::handing(Vec::new());
    let mut ended = Vec::new();

    let first = ran(
        (&program.address, line.running("acme")),
        &ClusterInMemory::controlled(),
        &mut after(1),
        &mut |_| {
            for play in [
                ClusterPlay::Disbelieve,
                ClusterPlay::Refuse(403, "Forbidden"),
                ClusterPlay::Refuse(401, "Unauthorized"),
            ] {
                let cluster = ClusterInMemory::controlled();
                cluster.play(vec![play]);
                let another = ran(
                    (&program.address, line.running("acme")),
                    &cluster,
                    &mut after(1),
                    &mut |_| true,
                );
                ended.push(another.map(|ran| ran.ended).map_err(|why| parts(&why)));
            }
            true
        },
    );

    assert_eq!(first.ok().map(|ran| ran.ended), Some(RunnerEnd::Retired));
    assert_eq!(program.calls(), ["register", "claim", "retire"]);
    let refused: Vec<_> = ended.into_iter().map(Result::unwrap_err).collect();
    let listed =
        "The cluster refused to list the Jobs of the namespace `sessions`, or their pods, with";
    let expected = [
        ("What answered is not believed to be the cluster, and nothing was sent to it: no authority that the cluster gives its pods vouches for its certificate.".to_owned(), "`KUBERNETES_SERVICE_HOST`", Value::Null),
        (format!("{listed} 403."), "`kubectl auth can-i list jobs --namespace sessions --as ", json!({"argument": "--namespace"})),
        (format!("{listed} 401."), "mounts the token of its own service account", Value::Null),
    ];
    assert_eq!(refused.len(), expected.len());
    for ((code, message, fix, details), (words, mends, told)) in refused.iter().zip(expected) {
        assert_eq!((code, message), (&Code::Usage.into(), &words));
        assert_eq!(details, &told, "{message}");
        assert!(fix.contains(mends), "{fix}");
    }
}

/// A cluster that is away, or that refuses a list once the runner stands, ends no runner: it goes on five seconds after a round that failed, and at once after one that went well.
///
/// Scenario: a cluster answers the list before the runner registers with 503, and that of its second round with 403, and every other as it should; a signal comes as it rests after its third round.
///
/// Expected behavior:
/// - it registers, makes three claims and retires, and answers that it `retired`;
/// - it rested for no time after it registered, after its first round and after its third, and for five seconds after its second.
#[test]
fn a_runner_rests_only_after_what_failed() {
    let line = Line::new("pool-rests", TOKEN);
    let program = StandIn::handing(Vec::new());
    let cluster = ClusterInMemory::controlled();
    let away = ClusterPlay::Page(503, "away");
    let forbids = ClusterPlay::Refuse(403, "Forbidden");
    // A list that is answered is two calls, of the Jobs and of their pods, and one that fails at the first is one.
    cluster.play(vec![
        away,
        ClusterPlay::Answer,
        ClusterPlay::Answer,
        forbids,
    ]);
    let (mut rested, mut until) = (Vec::new(), after(3));

    let ended = ran(
        (&program.address, line.running("acme")),
        &cluster,
        &mut |time| {
            rested.push(time.as_secs());
            until(time)
        },
        &mut |_| true,
    );

    assert_eq!(ended.ok().map(|ran| ran.ended), Some(RunnerEnd::Retired));
    assert_eq!(
        program.calls(),
        ["register", "claim", "claim", "claim", "retire"]
    );
    assert_eq!(rested, [0, 0, 5, 0]);
}

/// A signal is looked for after the `register` and after each round, one that went well too: once it came, the runner makes one call, `retire`, and claims nothing more.
///
/// Scenario: a program that hands nothing is called by a runner for which a signal comes as it rests after its first round, in which nothing failed; and then again by one whose `retire` the program refuses as `busy`.
///
/// Expected behavior:
/// - the program heard each register, claim once and retire, in that order, and nothing after;
/// - the first answers that it `retired`, and the second `retired_unheard`.
#[test]
fn a_runner_that_is_told_to_end_claims_nothing_more() {
    let line = Line::new("pool-signal", TOKEN);

    for (refuses, expected) in [
        (None, RunnerEnd::Retired),
        (Some(Code::Busy), RunnerEnd::RetiredUnheard),
    ] {
        let program = StandIn::handing(Vec::new());
        if let Some(code) = refuses {
            program.refuses("retire", code);
        }

        let ended = ran(
            (&program.address, line.running("acme")),
            &ClusterInMemory::controlled(),
            &mut after(1),
            &mut |_| true,
        );

        assert_eq!(program.calls(), ["register", "claim", "retire"]);
        assert_eq!(ended.ok().map(|ran| ran.ended), Some(expected));
    }
}

/// A signal that comes inside a round ends nothing of it: what the round's `claim` was handed is started, and only then does the runner retire, so that no attempt is left claimed that nobody started.
///
/// Scenario: a program hands the first `claim` one attempt, which its engine signed, and a signal comes as it answers: from then on, whenever the runner looks for a signal, it is told of it.
///
/// Expected behavior:
/// - as the runner is first told of the signal, the attempt's session has begun, once, and it begins no second time;
/// - the program heard `register`, `claim` and `retire`, in that order, and nothing after;
/// - the runner answers that it `retired`.
#[test]
fn a_signal_inside_a_round_leaves_what_its_claim_was_handed_started() {
    let line = Line::new("pool-inside", TOKEN);
    let handed = claim(1, &line.engine);
    let attempt = handed.attempt_ref();
    let program = StandIn::handing(vec![vec![handed]]);
    let cluster = ClusterInMemory::controlled();
    let mut begun = None;

    let ended = ran(
        (&program.address, line.running("acme")),
        &cluster,
        &mut |_| {
            if !program.calls().iter().any(|call| call == "claim") {
                return Rested::Whole;
            }
            begun.get_or_insert(cluster.begun(attempt).len());
            Rested::Interrupted
        },
        &mut |_| true,
    );

    assert_eq!((begun, cluster.begun(attempt).len()), (Some(1), 1));
    assert_eq!(program.calls(), ["register", "claim", "retire"]);
    assert_eq!(ended.ok().map(|ran| ran.ended), Some(RunnerEnd::Retired));
}

/// The pool's token is read again before each call, so that one that is written over the other is shown from the next call on; and a file that is gone, or that comes to hold another organisation's, ends the runner before it calls again, with the token that it read before.
///
/// Scenario: as a runner rests after it registered, another token of its pool is written over the first; as it rests after its first round, one of the organisation `beta` is written over that, or the file is removed.
///
/// Expected behavior:
/// - each time, the program heard `register` with the first token and `claim` with the second, and no more;
/// - each is refused `usage`, the first for the organisation that the line names, with no word of `beta`, and the second in the system's words.
#[test]
fn the_pools_token_is_read_again_before_each_call() {
    let line = Line::new("pool-token", TOKEN);
    let writes_anothers = || line.shows("fo_pool_beta_one");
    let removes = || fs::remove_file(line.at("token")).unwrap();
    let ends: [(&dyn Fn(), &str); 2] = [
        (
            &writes_anothers,
            "The token that `--pool-token` names is not one of the organisation `acme`, which `--organisation` names.",
        ),
        (
            &removes,
            "What `--pool-token` names cannot be read: No such file or directory (os error 2).",
        ),
    ];

    for (then, expected) in ends {
        line.shows(TOKEN);
        let program = StandIn::handing(Vec::new());
        let mut rests = 0;

        let ended = ran(
            (&program.address, line.running("acme")),
            &ClusterInMemory::controlled(),
            &mut |_| {
                rests += 1;
                match rests {
                    1 => line.shows(ANOTHER),
                    _ => then(),
                }
                Rested::Whole
            },
            &mut |_| true,
        );

        let heard = program.heard().into_iter().map(|one| (one.call, one.token));
        let shown = [("register", TOKEN), ("claim", ANOTHER)];
        let shown = shown.map(|(call, token)| (call.to_owned(), token.to_owned()));
        assert_eq!(heard.collect::<Vec<_>>(), shown);
        let (code, message, fix, _) = parts(&ended.unwrap_err());
        assert_eq!((code, message.as_str()), (Code::Usage.into(), expected));
        assert!(!fix.contains("beta"), "{fix}");
    }
}
