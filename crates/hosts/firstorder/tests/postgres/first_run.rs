// SPDX-License-Identifier: Apache-2.0
//! A person's first run of the program, as they type it: the built program, in a new repository, from an empty home to a card on a Postgres of its own.

use std::fs::{self, File};
use std::io::{BufRead as _, BufReader, Read as _};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};

use serde_json::{Value, json};

use crate::nouns::met;
use crate::place::{Place, build};

/// The machine of a person who has never run the program, in a test's folder.
struct Newcomer {
    /// Their home, which holds nothing but the build, in the folder of their caches.
    home: PathBuf,
    /// Their repository, which holds nothing.
    repository: PathBuf,
    /// The one folder in which a program is looked for by its name, which holds none: neither a container's nor another Postgres's.
    programs: PathBuf,
}

impl Newcomer {
    /// Makes their folders in `root`, and a link to the build that stands, so that nothing has to be fetched.
    fn new(root: &Path) -> Self {
        let [home, repository, programs] =
            ["home", "repository", "programs"].map(|name| root.join(name));
        let caches = home.join(if cfg!(target_os = "macos") {
            "Library/Caches/firstorder"
        } else {
            ".cache/firstorder"
        });
        for folder in [&caches, &repository.join(".git"), &programs] {
            fs::create_dir_all(folder).unwrap();
        }
        symlink(build().parent().unwrap(), caches.join("postgres")).unwrap();
        Self {
            home,
            repository,
            programs,
        }
    }

    /// Returns the built program with `words`, typed in the repository. It is asked nothing that it could read an answer to, it inherits no variable, so that none names a database or a container's host, and it reaches no host outside, since its proxy is an address at which nothing answers. No word is a flag.
    fn types(&self, words: &[&str]) -> Command {
        assert!(!words.iter().any(|word| word.starts_with('-')), "{words:?}");
        let nowhere = "http://127.0.0.1:1";
        let mut command = Command::new(env!("CARGO_BIN_EXE_firstorder"));
        command
            .args(words)
            .current_dir(&self.repository)
            .env_clear()
            .env("HOME", &self.home)
            .env("USER", "ada")
            .env("PATH", &self.programs)
            .env("HTTPS_PROXY", nowhere)
            .env("ALL_PROXY", nowhere)
            .stdin(Stdio::null());
        command
    }

    /// Runs the program with `words` to its end, which is a success, and returns the one line that it printed.
    fn ran(&self, words: &[&str]) -> Value {
        let output = self.types(words).output().unwrap();
        let printed = String::from_utf8(output.stdout).unwrap();
        assert!(output.status.success(), "{printed}");
        serde_json::from_str(&printed).unwrap()
    }

    /// Returns the folder of the data of their one Postgres: the one folder that the program keeps there.
    fn data(&self) -> PathBuf {
        let kept = self.home.join(if cfg!(target_os = "macos") {
            "Library/Application Support/firstorder"
        } else {
            ".local/share/firstorder"
        });
        let folders: Vec<_> = fs::read_dir(kept)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        let [data] = folders.as_slice() else {
            panic!("the data of one repository: {folders:?}");
        };
        data.clone()
    }
}

/// `up` as it serves. Where it drops before [`Serving::stopped`], as in a test that fails, the program is asked to end and waited for, so that its Postgres ends too.
struct Serving {
    /// The program.
    process: Child,
    /// What it prints.
    prints: BufReader<ChildStdout>,
}

impl Serving {
    /// Starts `up` for `newcomer`, and returns it with the line that it says once it serves.
    fn start(newcomer: &Newcomer) -> (Self, Value) {
        let mut process = newcomer
            .types(&["up"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let prints = BufReader::new(process.stdout.take().unwrap());
        let mut serving = Self { process, prints };
        let mut line = String::new();
        serving.prints.read_line(&mut line).unwrap();
        let said: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(said["said"], "listening", "{said}");
        (serving, said)
    }

    /// Asks the program to end.
    fn told_to_end(&self) {
        let sent = Command::new("/bin/kill")
            .args(["-TERM", &self.process.id().to_string()])
            .status()
            .unwrap();
        assert!(sent.success(), "{sent}");
    }

    /// Stops it, and returns its answer.
    fn stopped(mut self) -> Value {
        self.told_to_end();
        let mut rest = String::new();
        self.prints.read_to_string(&mut rest).unwrap();
        assert!(self.process.wait().unwrap().success(), "{rest}");
        // What it says while it serves comes before its answer, a line each.
        serde_json::from_str(rest.lines().last().unwrap()).unwrap()
    }
}

impl Drop for Serving {
    fn drop(&mut self) {
        if let Ok(None) = self.process.try_wait() {
            self.told_to_end();
            let _ = self.process.wait();
        }
    }
}

/// Returns whether the Postgres of the data in `data` has ended: no process holds its lock, and its cluster names none.
fn ended(data: &Path) -> bool {
    let lock = File::open(data.join("server.lock")).unwrap();
    lock.try_lock().is_ok() && !data.join("pgdata/postmaster.pid").exists()
}

/// A person who has the program alone goes from an empty home to a card that it shows them, by three commands with no flag, and finds the card again the next day.
///
/// Scenario: in a new repository, with an empty home whose caches hold the build, no program on the path, no database named and no host in reach, `ada` types `up`, then `card create` and a card's words, then `card show` and the card that the answer names; she stops `up`, starts it again, and types the last line again.
///
/// Expected behavior:
/// - each line is answered, and none asks her anything;
/// - the card is shown, under her words;
/// - the nouns of the program that the answers of the first run say are those listed, seven at the most;
/// - the first stop ends the Postgres before it answers;
/// - the second `up` listens at the same address, leaves the credentials file as it was, and the card is there.
#[test]
fn a_newcomer_gets_from_an_empty_home_to_a_card() {
    let place = Place::new();
    let ada = Newcomer::new(place.root());
    let credentials = || {
        let path = ada.home.join(".config/firstorder/credentials.toml");
        fs::read_to_string(path).unwrap()
    };

    let (first, said) = Serving::start(&ada);
    let created = ada.ran(&["card", "create", "Mend the lamp"]);
    let card = created["args"]["card"].as_str().unwrap();
    let shown = ada.ran(&["card", "show", card]);
    let kept = credentials();
    let answer = first.stopped();
    let gone = ended(&ada.data());
    let (second, again) = Serving::start(&ada);
    let found = ada.ran(&["card", "show", card]);
    let left = credentials();
    second.stopped();

    assert_eq!(
        (&said["organisation"], &said["person"]),
        (&json!("local"), &json!("ada@localhost"))
    );
    assert_eq!(shown["result"]["title"], "Mend the lamp", "{shown}");
    let nouns: Vec<_> = met(&[said.clone(), created, shown, answer])
        .into_iter()
        .collect();
    assert_eq!(nouns, ["card", "comment", "kind", "link", "owner", "role"]);
    assert!(nouns.len() <= 7, "{nouns:?}");
    assert!(gone, "the first stop ends the Postgres");
    assert_eq!(again["address"], said["address"]);
    assert!(
        left == kept,
        "the credentials file is as the first run left it"
    );
    assert_eq!(found["result"]["title"], "Mend the lamp", "{found}");
}
