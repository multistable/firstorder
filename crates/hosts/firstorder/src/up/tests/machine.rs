// SPDX-License-Identifier: Apache-2.0
//! What `up` does with a Postgres of its own: when it starts one, and in which order it ends. A stand-in is started in its place, at a test database of the tests' server, so that no program of a real build runs.

use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::fs;
use std::future::{pending, ready};
use std::net::{SocketAddr, TcpListener};
use std::path::PathBuf;
use std::sync::{Arc, mpsc as threads};

use cli::{Refused, Start as _};
use flow_application::{LeaseNumber, hold_lease};
use flow_infrastructure::PostgresCell;
use nix::sys::signal::{Signal, raise};
use outward::Outward;
use pg::TestDatabase;
use postgres_server::{Folders, NotStarted, TestFolders};
use serde_json::{Value, json};
use tokio::sync::{mpsc, oneshot};
use tokio::task::spawn_blocking;
use wire::{Code, Open, Saying, Up};

use super::super::opened::tests::opens;
use super::super::own::{self, Postgres, Starts};
use super::super::{Homes, Machine, Output, ROLES};
use crate::database::tests::opener;
use crate::handed::address;
use crate::read::OnGitHub;
use crate::refused::{parts, reason};
use crate::serve::{SETTINGS, Server};
use crate::unreached::NOWHERE;

/// A stand-in for the program's own Postgres: a test database of the tests' server. As it ends it tells the test, and waits until the test has looked.
struct StandIn {
    /// The database's address.
    address: String,
    /// What it tells the test as it ends.
    ending: mpsc::UnboundedSender<()>,
    /// What the test tells it once it has looked, or by its own end.
    looked: threads::Receiver<()>,
}

impl Postgres for StandIn {
    fn address(&self) -> &str {
        &self.address
    }
}

impl Drop for StandIn {
    fn drop(&mut self) {
        let _ = self.ending.send(());
        let _ = self.looked.recv();
    }
}

/// A folder of a test's own that is a repository, by an empty `.git`, and its user's home. Dropped, it is removed.
struct Place(PathBuf);

impl Place {
    /// Makes the folder of the test `name`.
    fn new(name: &str) -> Self {
        let folder =
            std::env::temp_dir().join(format!("firstorder-machine-{name}-{}", std::process::id()));
        fs::create_dir_all(folder.join(".git")).unwrap();
        Self(folder.canonicalize().unwrap())
    }

    /// Returns the folders of a person whose home is this folder.
    fn homes(&self) -> Homes {
        Homes {
            home: Some(self.0.clone()),
            ..Homes::default()
        }
    }

    /// Hands `then` the machine of the user `user`, whose working folder and home are this one, and whose own Postgres `starts` starts; and returns what it answers.
    fn machine<R>(&self, user: &str, starts: Starts<'_>, then: impl FnOnce(Machine<'_>) -> R) -> R {
        let server = Server {
            forge: OnGitHub {
                address: "http://127.0.0.1:1",
                token: None,
                outward: &Outward::new,
            },
            opener: opener(),
            settings: SETTINGS,
        };
        then(Machine {
            server: &server,
            folder: self.0.clone(),
            users: [Some(OsString::from(user)), None],
            credentials: Some(self.0.join("settings/credentials.toml")),
            homes: self.homes(),
            starts,
            output: Output::Elsewhere,
        })
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A run of `up` with no database named, on a thread of its own.
struct Run {
    /// Each address that it says it listens on.
    said: mpsc::UnboundedReceiver<String>,
    /// What stops it.
    stop: oneshot::Sender<()>,
    /// Told as its Postgres ends.
    ending: mpsc::UnboundedReceiver<()>,
    /// What lets its Postgres end.
    look: threads::Sender<()>,
    /// Its answer.
    answer: tokio::task::JoinHandle<Result<Up, Box<Refused>>>,
}

/// Runs `up` at `place` by `user`, with no database named, on a stand-in at `test`, until the test stops it by the run's own `stop`.
fn begun(place: &Arc<Place>, user: &'static str, test: &TestDatabase) -> Run {
    begun_by(place, user, test, |machine, stopped, saying| {
        let stops = || {
            Ok(async {
                let _ = stopped.await;
            })
        };
        machine.brought_up(None, stops, saying)
    })
}

/// Does as [`begun`], where `brought` brings the machine up with no database named: it is handed what ends once the run's `stop` is sent, and what takes each line.
fn begun_by(
    place: &Arc<Place>,
    user: &'static str,
    test: &TestDatabase,
    brought: impl FnOnce(
        &Machine<'_>,
        oneshot::Receiver<()>,
        &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<Up, Box<Refused>>
    + Send
    + 'static,
) -> Run {
    let place = Arc::clone(place);
    let address = address(test);
    let (say, said) = mpsc::unbounded_channel();
    let (stop, stopped) = oneshot::channel::<()>();
    let (tell, ending) = mpsc::unbounded_channel();
    let (look, looked) = threads::channel();
    let answer = spawn_blocking(move || {
        let looked = Cell::new(Some(looked));
        let starts = |_: &Folders| -> Result<Box<dyn Postgres>, NotStarted> {
            Ok(Box::new(StandIn {
                address: address.clone(),
                ending: tell.clone(),
                looked: looked.take().unwrap(),
            }))
        };
        let mut saying = |line: &Saying| {
            if let Saying::Listening { address, whom: _ } = line {
                say.send(address.clone()).unwrap();
            }
            true
        };
        place.machine(user, &starts, |machine| {
            brought(&machine, stopped, &mut saying)
        })
    });
    Run {
        said,
        stop,
        ending,
        look,
        answer,
    }
}

/// Makes an empty test database whose server holds the two roles that `up` names.
async fn empty() -> TestDatabase {
    TestDatabase::create_with(TestDatabase::TIMEOUTS, &[ROLES.callers, ROLES.platform])
        .await
        .unwrap()
}

/// With no database named, `up` serves on the Postgres that it started, and ends it after its requests and its engine, and before it answers.
///
/// Scenario: `ada` runs `up` with no database named; once it says that it listens it is stopped; and as its Postgres is about to end, the test looks: at the address that it listened on, at the engine's lease, and for an answer.
///
/// Expected behavior:
/// - it listens until it is stopped, and nothing does as its Postgres is about to end;
/// - the engine's lease is free then, and the next one is the second: the engine held the first and gave it back;
/// - it has not answered then, and answers where it listened once its Postgres has ended.
#[tokio::test]
async fn its_own_postgres_ends_after_all_that_uses_it() {
    let test = empty().await;
    let place = Arc::new(Place::new("order"));

    let mut run = begun(&place, "ada", &test);
    let said = run.said.recv().await.unwrap();
    let listened: SocketAddr = said.parse().unwrap();
    let served = TcpListener::bind(listened).is_err();
    run.stop.send(()).unwrap();
    run.ending.recv().await.unwrap();
    let free = TcpListener::bind(listened).is_ok();
    let cell = PostgresCell::new(test.database().clone());
    let lease = hold_lease(&cell, None).await.unwrap();
    let answered = run.answer.is_finished();
    run.look.send(()).unwrap();
    let up = run.answer.await.unwrap();
    test.remove().await.unwrap();

    assert!(served && free, "listened: {served}, free: {free}");
    let second = lease.map(|lease| lease.number.get().get());
    assert_eq!(second, Some(LeaseNumber::FIRST.get().get() + 1));
    assert!(!answered);
    assert_eq!(up.ok().unwrap().listened, said);
}

/// A hangup, which a terminal sends as it is closed, stops `up` on a Postgres of its own, and ends that Postgres before `up` answers.
///
/// Scenario: `ada` runs `up` with no database named, in the test's own process and by the signals that the program takes; once it says that it listens, the process is sent a hangup; and as its Postgres is about to end, the test looks: at the address that it listened on, and for an answer.
///
/// Expected behavior:
/// - nothing listens as its Postgres is about to end;
/// - it has not answered then, and answers where it listened once its Postgres has ended.
#[tokio::test]
async fn a_hangup_stops_it_and_ends_its_postgres() {
    let test = empty().await;
    let place = Arc::new(Place::new("hangup"));

    let mut run = begun_by(&place, "ada", &test, |machine, _, saying| {
        machine.up(None, saying)
    });
    let said = run.said.recv().await.unwrap();
    let listened: SocketAddr = said.parse().unwrap();
    raise(Signal::SIGHUP).unwrap();
    run.ending.recv().await.unwrap();
    let free = TcpListener::bind(listened).is_ok();
    let answered = run.answer.is_finished();
    run.look.send(()).unwrap();
    let up = run.answer.await.unwrap();
    test.remove().await.unwrap();

    assert!(free);
    assert!(!answered);
    assert_eq!(up.ok().unwrap().listened, said);
}

/// A stop that comes while the tables are made ends the program's own Postgres, and is answered.
///
/// Scenario: a session holds the lock that access's migrations wait for; `up` runs with no database named, and is stopped once it waits there; no more is done until its Postgres is about to end.
///
/// Expected behavior:
/// - it says no line, and its Postgres ends;
/// - it is refused `away`, exit 7, for the reason `stopped` and with no details, and with the stop's own fix, which says to run `up` again and that it goes on from what this run made.
#[tokio::test]
async fn a_stop_while_the_tables_are_made_ends_its_postgres() {
    let test = empty().await;
    let place = Arc::new(Place::new("stopped"));
    let held = test.hold(access_infrastructure::HISTORY).await.unwrap();

    let mut run = begun(&place, "ada", &test);
    test.waiting().await;
    run.stop.send(()).unwrap();
    run.ending.recv().await.unwrap();
    run.look.send(()).unwrap();
    let answer = run.answer.await.unwrap();
    drop(held);
    test.remove().await.unwrap();

    let refused = answer.err().unwrap();
    let (code, _, fix, details) = parts(&refused);
    assert_eq!((code, refused.refusal.exit()), (Open::Known(Code::Away), 7));
    assert_eq!(
        fix,
        "Run `up` again, which goes on from what this run made."
    );
    assert_eq!(
        (details, reason(&refused)),
        (Value::Null, Value::from("stopped"))
    );
    assert_eq!(run.said.recv().await, None);
}

/// The program's own Postgres that holds another user's organisation is refused with its data folder, and no word of a database to name.
///
/// Scenario: `ada` runs `up` with no database named and stops it once it serves; and then `grace` runs it on the same data, and the test waits for her Postgres to end before it reads her answer.
///
/// Expected behavior:
/// - the second's Postgres ends;
/// - the second is refused `already_exists`, with a fix that says to move the data folder of this repository away, or to set `USER` as it was.
#[tokio::test]
async fn data_that_holds_anothers_organisation_is_named_in_the_fix() {
    let test = empty().await;
    let place = Arc::new(Place::new("another"));
    let own = own::folders(std::env::consts::OS, &place.homes(), &place.0)
        .ok()
        .unwrap();

    let mut first = begun(&place, "ada", &test);
    first.said.recv().await.unwrap();
    first.stop.send(()).unwrap();
    first.look.send(()).unwrap();
    first.answer.await.unwrap().ok().unwrap();
    let mut second = begun(&place, "grace", &test);
    second.ending.recv().await.unwrap();
    second.look.send(()).unwrap();
    let refused = second.answer.await.unwrap().err().unwrap();
    test.remove().await.unwrap();

    let (code, _, fix, _) = parts(&refused);
    assert_eq!(code, Code::AlreadyExists);
    let data = own.data.display();
    assert!(
        fix.starts_with(&format!("Move the folder `{data}` away")),
        "{fix}"
    );
    assert!(fix.ends_with("set `USER` to that name."), "{fix}");
}

/// An `up` whose address to sign in at did not go out ends at once, before it serves, as one does whose first line did not: its code is lost, and whoever ran it could not sign in.
///
/// Scenario: `ada` runs `up` at a terminal, on a database that is named, under a stop that never comes; the line that says where it listens goes out, and the next does not.
///
/// Expected behavior:
/// - it says two lines, where it listens and then where she signs in;
/// - it is refused `bug`, and nothing is served at the address that it said.
#[tokio::test]
async fn an_up_whose_address_did_not_go_out_ends_before_it_serves() {
    let test = empty().await;
    let place = Place::new("unsaid");
    let named = address(&test);

    let (said, code) = spawn_blocking(move || {
        let starts = |_: &Folders| -> Result<Box<dyn Postgres>, NotStarted> {
            panic!("a database is named")
        };
        let mut said = Vec::new();
        let mut saying = |line: &Saying| {
            said.push(line.clone());
            said.len() == 1
        };
        let answer = place.machine("ada", &starts, |machine| {
            let machine = Machine {
                output: Output::Terminal,
                ..machine
            };
            machine.brought_up(Some(&named), || Ok(pending()), &mut saying)
        });
        (said, answer.err().unwrap().refusal.code())
    })
    .await
    .unwrap();
    test.remove().await.unwrap();

    let [first, second] = said.as_slice() else {
        panic!("it says where it listens, and where she signs in: {said:?}");
    };
    let listened: SocketAddr = match first {
        Saying::Listening { address, whom: _ } => address.parse().unwrap(),
        Saying::Beating
        | Saying::StandingBy
        | Saying::Step(_)
        | Saying::Opens(_)
        | Saying::Registered {
            organisation: _,
            pool: _,
            namespace: _,
            runner: _,
        } => {
            panic!("it says another thing than where it listens: {first:?}")
        }
    };
    opens(second);
    assert_eq!(code, Code::Bug);
    assert!(TcpListener::bind(listened).is_ok(), "{listened} is held");
}

/// `up` starts no Postgres where a database is named, and none where the machine alone gives reason to refuse it.
///
/// Scenario: `up` is run on a named database that no server answers; then with none named: outside a repository, by a user with no name, with no place for the credentials file, with a token of the forge that is no text, and with no home.
///
/// Expected behavior:
/// - the first is refused `away`, and the others `usage`;
/// - none started a Postgres.
#[test]
fn no_postgres_starts_where_one_is_named_or_the_run_is_refused_first() {
    use std::os::unix::ffi::OsStringExt;

    let place = Place::new("none");
    let started = Cell::new(0);
    let starts = |folders: &Folders| {
        started.set(started.get() + 1);
        Err(NotStarted::InUse {
            folder: folders.data.clone(),
        })
    };
    let ran = |database: Option<&str>, change: &dyn Fn(&mut Machine<'_>)| {
        place.machine("ada", &starts, |mut machine| {
            change(&mut machine);
            let answer = machine.brought_up(database, || Ok(pending()), &mut |_| true);
            answer.err().unwrap().refusal.code()
        })
    };
    let unread = Server {
        forge: OnGitHub {
            address: "http://127.0.0.1:1",
            token: Some(OsString::from_vec(vec![0xff])),
            outward: &Outward::new,
        },
        opener: opener(),
        settings: SETTINGS,
    };

    let named = ran(Some(NOWHERE), &|_| ());
    let refused = [
        ran(None, &|machine| machine.folder = PathBuf::new()),
        ran(None, &|machine| machine.users = [None, None]),
        ran(None, &|machine| machine.credentials = None),
        place.machine("ada", &starts, |machine| {
            let machine = Machine {
                server: &unread,
                ..machine
            };
            let answer = machine.brought_up(None, || Ok(pending()), &mut |_| true);
            answer.err().unwrap().refusal.code()
        }),
        ran(None, &|machine| machine.homes = Homes::default()),
    ];

    assert_eq!(named, Code::Away);
    for code in refused {
        assert_eq!(code, Code::Usage);
    }
    assert_eq!(started.get(), 0);
}

/// Data that another major version of Postgres wrote is left as it was, and the refusal names its folder.
///
/// Scenario: the data folder of the repository holds a cluster whose `PG_VERSION` is 16, with one file of rows; `up` runs with no database named, and starts the crate's stand-in, of version 17.
///
/// Expected behavior:
/// - it is refused `database_down`, for the reason `another_major`, with that folder and a fix that says to move it away;
/// - the cluster holds the same two files, as they were.
#[test]
fn data_of_another_major_version_is_left_as_it_was() {
    let place = Place::new("major");
    let test = TestFolders::new().unwrap();
    let own = own::folders(std::env::consts::OS, &place.homes(), &place.0)
        .ok()
        .unwrap();
    let cluster = own.data.join("pgdata");
    fs::create_dir_all(&cluster).unwrap();
    fs::write(cluster.join("PG_VERSION"), "16\n").unwrap();
    fs::write(cluster.join("rows"), "rows").unwrap();
    let asked = RefCell::new(Vec::new());
    let starts = |folders: &Folders| -> Result<Box<dyn Postgres>, NotStarted> {
        asked.borrow_mut().push(folders.data.clone());
        let started = test.start_in(&Folders {
            cache: test.folders().cache.clone(),
            data: folders.data.clone(),
            socket: test.folders().socket.clone(),
        })?;
        Ok(Box::new(started))
    };

    let answer = place.machine("ada", &starts, |machine| {
        machine.brought_up(None, || Ok(ready(())), &mut |_| true)
    });

    let refused = answer.err().unwrap();
    let (code, _, fix, details) = parts(&refused);
    assert_eq!(code, Code::DatabaseDown);
    let folder = own.data.display().to_string();
    assert_eq!(details, json!({ "folder": folder }));
    assert_eq!(reason(&refused), "another_major");
    assert!(
        fix.starts_with(&format!("Move the folder `{folder}` away")),
        "{fix}"
    );
    assert_eq!(*asked.borrow(), [own.data]);
    let mut left: Vec<_> = fs::read_dir(&cluster)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    left.sort();
    assert_eq!(left, ["PG_VERSION", "rows"]);
    let [version, rows] =
        ["PG_VERSION", "rows"].map(|name| fs::read_to_string(cluster.join(name)).unwrap());
    assert_eq!([version, rows], ["16\n", "rows"]);
}
