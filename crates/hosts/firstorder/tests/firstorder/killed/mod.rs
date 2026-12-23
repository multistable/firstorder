// SPDX-License-Identifier: Apache-2.0
//! `serve`, killed while writers keep sending to it and started again on the same database, kill after kill: what it answered is kept, what it did not answer is whole or absent, the log still rebuilds every card, and it starts again by itself.

use std::collections::BTreeMap;
use std::env;
use std::ffi::OsString;
use std::net::SocketAddr;
use std::num::NonZeroU16;
use std::panic::{self, AssertUnwindSafe};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use board_application::follow;
use board_infrastructure::PostgresStore;
use client::{Client, Filed, Http, Server};
use pg::TestDatabase;
use serde_json::{Value, json};
use tokio::runtime;
use wire::board::{CardId, Committed, Seq};

use self::writers::{Call, Heard, sent, writer};
use crate::calls::{First, Served, served};
use crate::policy::folder;
use crate::running::{Running, WAIT};
use crate::serve::{VARIABLE, ended, fresh};

mod writers;

/// The variable that gives how many times the program is killed; absent, it is [`KILLS`].
const COUNT: &str = "FIRSTORDER_KILLS";

/// How many times the program is killed where [`COUNT`] is not set.
const KILLS: usize = 20;

/// The seed of the schedule of kills, the same for every count: a run of fewer kills runs the first of a longer run's.
const SEED: u64 = 0x6b69_6c6c_6564;

/// How many writers send to the program at once, each from a thread of the test's own, through the client.
const WRITERS: usize = 4;

/// The most answers that the program gives between its start and its kill: the schedule draws each kill's number of answers from 1 to this.
const SPAN: u64 = 24;

/// How many times a call that no one answered is sent again, under its key, after the program starts again.
const TRIES: usize = 3;

/// Runs `step`, the part of the test at `place`, and returns what it gives; where it fails, whichever check or helper fails it, fails the test again with `place` and the seed beside what failed it, so that no failure leaves either out.
fn at<T>(place: &str, step: impl FnOnce() -> T) -> T {
    match panic::catch_unwind(AssertUnwindSafe(step)) {
        Ok(done) => done,
        Err(failure) => {
            let said = failure
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| failure.downcast_ref::<&str>().copied())
                .unwrap_or("a failure with no words");
            panic!("The test failed at {place}, of the seed {SEED}: {said}")
        }
    }
}

/// The schedule of kills: for each, how many answers the program gives before it, drawn by `SplitMix64` from [`SEED`].
struct Schedule(u64);

impl Schedule {
    /// Returns the next kill's number of answers, from 1 to [`SPAN`].
    fn next(&mut self) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        usize::try_from(1 + z % SPAN).unwrap()
    }
}

/// What the writers' calls of one round met.
#[derive(Default)]
struct Round {
    /// Each call that the program answered as committed, with what it wrote.
    answered: Vec<(Call, Committed)>,
    /// Each call that nothing answered, or that was refused as worth trying again.
    unanswered: Vec<Call>,
    /// How many calls the writers had sent and not yet been answered when the program was killed: those that it may have been writing.
    in_flight: usize,
}

/// Hears the writers' calls of one round, and kills `running` once it has answered `at` of them, by its process, as [`Running`] kills a program that it drops, counting the calls sent then and not yet answered; then hears on until every writer has ended its round. It fails the test where a call is refused as not worth trying again, or where no writer tells anything within [`WAIT`].
fn round(heard: &Receiver<Heard>, at: usize, running: Running) -> Round {
    let mut running = Some(running);
    let mut round = Round::default();
    let (mut ended, mut sending) = ([false; WRITERS], [false; WRITERS]);
    while ended.contains(&false) {
        let told = match heard
            .recv_timeout(WAIT)
            .expect("a writer tells what its call met in time")
        {
            Heard::Sending(writer) => {
                sending[writer] = true;
                continue;
            }
            Heard::Met(told) => *told,
        };
        sending[told.writer] = false;
        match told.answer {
            Ok(committed) => {
                round.answered.push((told.call, committed));
                if round.answered.len() == at {
                    drop(running.take());
                    round.in_flight = sending.iter().filter(|sending| **sending).count();
                }
            }
            Err(stop) if stop.refusal.retryable() => {
                ended[told.writer] = true;
                round.unanswered.push(told.call);
            }
            Err(stop) => panic!("{:?} was refused: {stop:?}", told.call),
        }
    }
    drop(running);
    round
}

/// What the test knows was kept: each line that a command wrote, and how many lines each card has.
#[derive(Default)]
struct Kept {
    /// Each line's `seq`.
    seqs: Vec<Seq>,
    /// Each card's number of lines.
    cards: BTreeMap<CardId, u32>,
}

impl Kept {
    /// Counts what `committed` wrote.
    fn add(&mut self, committed: &Committed) {
        self.seqs.extend(&committed.seqs);
        *self.cards.entry(committed.card).or_default() +=
            u32::try_from(committed.seqs.len()).unwrap();
    }

    /// Returns what `doctor --replay` answers of what was kept: the cards, the lines and none newer.
    fn replayed(&self) -> Value {
        json!({"cards": self.cards.len(), "lines": self.seqs.len(), "newer": 0})
    }
}

/// How the calls that nothing answered fell, over every kill.
#[derive(Default)]
struct Fell {
    /// Those that the program had committed before it was killed: their answer was lost.
    kept: usize,
    /// Those that it had not: they left nothing.
    absent: usize,
    /// How many calls had been sent and were not yet answered at a kill, over every kill.
    in_flight: usize,
    /// How many kills came with no such call.
    idle: usize,
}

/// Returns the server at `listen`, called with `token`.
fn server(listen: SocketAddr, token: &str) -> Server {
    client::found(
        Some(OsString::from(format!("http://{listen}"))),
        Some(OsString::from(token)),
        || Filed::Missing(None),
    )
    .unwrap()
}

/// Sends `call` again under its key, [`TRIES`] times at most while it is refused as worth trying again, and returns what the command wrote; it fails the test otherwise.
fn again(client: &Client<'_>, call: &Call) -> Committed {
    for _ in 0..TRIES {
        match sent(client, call) {
            Ok(read) => return read.value,
            Err(stop) if stop.refusal.retryable() => {}
            Err(stop) => panic!("{call:?}, sent again, was refused: {stop:?}"),
        }
    }
    panic!("{call:?}, sent again {TRIES} times, was never answered")
}

/// Returns the log's head, as a follower reads it.
async fn head(store: &PostgresStore) -> Option<Seq> {
    follow(store, None, NonZeroU16::MIN).await.unwrap().head
}

/// Runs `doctor --replay` of the built program on `test` to its end, and returns its status and its line.
fn replayed(test: &TestDatabase) -> (Option<i32>, Value) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_firstorder"));
    command
        .args(["doctor", "--replay"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    test.hand_to(&mut command, VARIABLE);
    ended(&mut command)
}

/// Returns how many times the program is killed: the number that [`COUNT`] gives, else [`KILLS`].
fn kills() -> usize {
    env::var(COUNT).map_or(KILLS, |count| {
        count
            .parse()
            .unwrap_or_else(|_| panic!("`{COUNT}` gives a number of kills: {count:?}"))
    })
}

/// After a kill and a start, checks one round, and adds what it kept to `kept`: the calls that nothing answered are sent again and each commits, and those of them that the program had kept before the kill are told by their lines, which the log's head read after the start holds; `doctor --replay`, run before any call was sent again, exits 0 with the counts of what was kept at the kill; and each answered call, sent again, answers as it did.
async fn checked(
    round: Round,
    client: &Client<'_>,
    (test, store): (&TestDatabase, &PostgresStore),
    kept: &mut Kept,
    fell: &mut Fell,
) {
    fell.in_flight += round.in_flight;
    fell.idle += usize::from(round.in_flight == 0);
    let at = head(store).await;
    let (exit, answer) = replayed(test);
    for (call, committed) in &round.answered {
        assert_eq!(&committed.card, &call.card);
        kept.add(committed);
    }
    let mut later = Vec::new();
    for call in &round.unanswered {
        let committed = again(client, call);
        if committed.seqs.last() <= at.as_ref() {
            fell.kept += 1;
            kept.add(&committed);
        } else {
            fell.absent += 1;
            later.push(committed);
        }
    }
    assert_eq!(exit, Some(0), "{answer}");
    assert_eq!(answer["result"], kept.replayed());
    assert_eq!(at.as_ref(), kept.seqs.iter().max());
    for committed in &later {
        kept.add(committed);
    }
    for (call, committed) in &round.answered {
        assert_eq!(&again(client, call), committed);
    }
}

/// The program, killed while writers send to it and started again on the same database, kill after kill, loses nothing: what it answered is kept, what it did not answer is whole or absent, the log still rebuilds every card, and it starts again by itself.
///
/// Scenario: the program serves a made-up policy on an empty test database and writes the first token; four writers of the test's own send it creates, comments, edits and links, each on cards that it creates and takes at once, through the client, one call after another; once the program has answered as many calls as a seeded schedule says, the test kills it, by its process, as the writers send. It starts the program again, by one and the same line every time, on the same database, and the writers go on. Twenty kills, or the number that `FIRSTORDER_KILLS` gives; the seed and the schedule are the same for every count.
///
/// Expected behavior:
/// - after each kill the program, started again, says where it listens and is ready, with no step by hand;
/// - `doctor --replay`, run then, exits 0, and answers as many cards and lines as were kept at the kill: every call that the program answered, and those that nothing answered that the log's head shows it kept;
/// - each call that nothing answered, sent again under its key, commits, so that it had kept it whole or nothing of it; each that it answered, sent again, answers the same;
/// - last, every card reads at a revision of as many lines as were kept of it;
/// - at every kill, calls had been sent that the program had not yet answered: no kill fell while the writers waited.
///
/// Wherever it fails, the failure names the kill, or the step before the first kill or after the last, and the seed.
///
/// It cannot tell whether a kill fell inside a unit of the store or before one began: a call kept and never answered shows the first, and its window, between the commit and the answer, is narrow. The store's own suite kills a command at each lock of its unit.
#[test]
fn serve_killed_while_it_writes_loses_nothing() {
    let kills = kills();
    let runtime = runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let (test, policy, token, mut running, mut listen) = at("the first start", || {
        let test = runtime.block_on(fresh());
        let policy = folder("killed", "OPS", "grace@example.com");
        let Served {
            running,
            listen,
            token,
        } = served(&test, &policy, "killed", First::Token, &[]);
        (test, policy, token.unwrap(), running, listen)
    });
    let store = PostgresStore::new(test.database().clone());
    let (told, heard) = mpsc::channel();
    let orders: Vec<Sender<Option<Server>>> = (0..WRITERS)
        .map(|n| {
            let (order, orders) = mpsc::channel();
            let told = told.clone();
            thread::spawn(move || writer(n, &orders, &told));
            order
        })
        .collect();
    let (mut schedule, mut kept, mut fell) = (Schedule(SEED), Kept::default(), Fell::default());
    for kill in 1..=kills {
        (running, listen) = at(&format!("kill {kill} of {kills}"), || {
            for order in &orders {
                order.send(Some(server(listen, &token))).unwrap();
            }
            let round = round(&heard, schedule.next(), running);
            let Served {
                running, listen, ..
            } = served(&test, &policy, "killed", First::Nothing, &[]);
            let http = Http::new(Ok(server(listen, &token)), WAIT);
            let client = Client::new(&http);
            runtime.block_on(checked(
                round,
                &client,
                (&test, &store),
                &mut kept,
                &mut fell,
            ));
            (running, listen)
        });
    }
    at(
        &format!("the reads after the last of {kills} kills"),
        || {
            let http = Http::new(Ok(server(listen, &token)), WAIT);
            let client = Client::new(&http);
            for (card, lines) in &kept.cards {
                let view = client.card(&card.to_string()).unwrap().value;
                assert_eq!(view.revision.get(), *lines, "{card}");
            }
            drop(running);
            drop(orders);
            runtime.block_on(test.remove()).unwrap();

            assert_eq!(
                fell.idle, 0,
                "{} of {kills} kills came with no call in flight; {} calls were in flight in all, and of those that nothing answered {} had been kept and {} had left nothing",
                fell.idle, fell.in_flight, fell.kept, fell.absent
            );
        },
    );
}
