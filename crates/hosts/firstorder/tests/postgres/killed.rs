// SPDX-License-Identifier: Apache-2.0
//! A server whose caller was killed, and a server that was killed: what the next start finds, and what it does.
//!
//! A test that kills its server's caller runs twice: as the test runner starts it, and as it starts itself again, the same test alone, with the test's folder in its environment. The second is the caller, which the first kills. The two speak over a socket, so neither waits by a clock.

use std::env;
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::process::{Child, Command, Stdio};

use postgres_server::Server;

use crate::place::{KEPT, Place, fits, folders, opened};
use crate::shaped::shaped;

/// The variable that names the test's folder; a process of the tests started with it is a caller to be killed.
const FOLDER: &str = "FIRSTORDER_TEST_CALLER_FOLDER";

/// The name of the socket, in the test's folder, over which the caller says that its server is ready.
const SAYS: &str = "caller";

/// A process of the tests that starts a server and holds it until it is killed, as it is where the value drops.
struct Caller {
    /// The process.
    process: Child,
    /// What it says. The caller ends its server and itself once this end is gone, as where the test's own process alone was killed. A signal to the test's whole group, as the runner's at the test's limit and a Ctrl-C are, ends the caller too, and its server runs on.
    says: BufReader<UnixStream>,
}

impl Caller {
    /// Starts this process's own program again, running the test `test` alone, as the caller of a server in the folders of `place`.
    fn start(place: &Place, test: &str) -> Self {
        let listener = UnixListener::bind(place.root().join(SAYS)).unwrap();
        let process = Command::new(env::current_exe().unwrap())
            .args([test, "--exact", "--test-threads=1", "--nocapture"])
            .env(FOLDER, place.root())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let (says, _) = listener.accept().unwrap();
        Self {
            process,
            says: BufReader::new(says),
        }
    }

    /// Returns the address of its server, once that takes connections.
    fn address(&mut self) -> String {
        let mut line = String::new();
        self.says.read_line(&mut line).unwrap();
        line.strip_suffix('\n')
            .expect("the caller's server starts, or its standard error says why not")
            .to_owned()
    }

    /// Ends it by a signal that it cannot catch, and waits until it has ended.
    fn kill(mut self) {
        self.process.kill().unwrap();
        self.process.wait().unwrap();
    }
}

impl Drop for Caller {
    fn drop(&mut self) {
        // One that has ended already refuses the signal, which is no failure here.
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

/// Is the caller: starts a server in the test's folder `root`, says its address, and holds it until this process is killed, or the test's other process has ended.
fn hold(root: &Path) {
    let mut test = UnixStream::connect(root.join(SAYS)).unwrap();
    let server = Server::start(&folders(root)).unwrap();
    writeln!(test, "{}", server.address()).unwrap();
    let _ = test.read(&mut [0]);
}

/// A server whose caller was killed lives on, and the next start on its folder ends it and serves the same data.
///
/// Scenario: another process starts a server and is killed; the database at the server's address is opened and brought to the program's tables; then a server is started in the same folders.
///
/// Expected behavior:
/// - with its caller gone, the first server still holds its lock, and still answers;
/// - the start is made, so it knew the first server by the words that it was started with;
/// - its server is another process, at the same address, and its database keeps the tables.
#[tokio::test]
async fn a_server_whose_caller_was_killed_is_ended_by_the_next_start() {
    if let Some(root) = env::var_os(FOLDER) {
        hold(Path::new(&root));
        return;
    }
    let place = Place::new();
    let test = "killed::a_server_whose_caller_was_killed_is_ended_by_the_next_start";
    let mut caller = Caller::start(&place, test);
    let address = caller.address();
    caller.kill();
    let first = place.process();
    assert!(place.is_served());
    shaped(&opened(&address).await).await;

    let server = Server::start(place.folders()).unwrap();

    assert_ne!(place.process(), first);
    assert_eq!(server.address(), address);
    assert_eq!(fits(&opened(server.address()).await).await, KEPT);
}

/// A server that was killed leaves a cluster that the next start recovers.
///
/// Scenario: a server's database is brought to the program's tables, and the server's process is killed; once the processes that it had started have ended too, a server is started in the same folders.
///
/// Expected behavior:
/// - the killed server left its name in the cluster, as one that is ended does not;
/// - the start is made, its server is another process, and its database keeps the tables.
#[tokio::test]
async fn a_server_that_was_killed_is_recovered_by_the_next_start() {
    let place = Place::new();
    let killed = Server::start(place.folders()).unwrap();
    shaped(&opened(killed.address()).await).await;
    let first = place.process();

    let sent = Command::new("/bin/kill")
        .args(["-KILL", &first])
        .status()
        .unwrap();
    assert!(sent.success(), "{sent}");
    drop(killed);
    place.let_go();
    assert_eq!(place.process(), first);
    let server = Server::start(place.folders()).unwrap();

    assert_ne!(place.process(), first);
    assert_eq!(fits(&opened(server.address()).await).await, KEPT);
}
