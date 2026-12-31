// SPDX-License-Identifier: Apache-2.0
//! The supervisor of an attempt on a machine, which is the built program under another name: what it ends whatever the attempt's program does, what the launcher believes of the files that it leaves, and that its name is no command.

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead as _, Error, Read as _, Write as _};
use std::os::unix::fs::{OpenOptionsExt as _, symlink};
use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use nix::fcntl::{FcntlArg, OFlag, fcntl};
use nix::sys::signal::{Signal, killpg};
use nix::sys::stat::Mode;
use nix::unistd::{Pid, getpgid, getsid, mkfifo};
use runner::suite::{PoolUnderTest as _, attempt, claim};
use runner::{Ending, Launcher as _, MachineLauncher, Process, Program, Standing, Waits};
use wire::flow::ReturnedLoss;

use super::listed::{held, in_order};
use super::pool::{BRIEF, NEVER, OnThisMachine, STAND_INS, SUPERVISOR};

/// A program whose whole group the machine stopped is removed as any other.
///
/// Scenario: an attempt's program has its group stopped by the signal that the machine sends where one of a group reads a terminal that is not in front of it; the attempt is removed.
///
/// Expected behavior:
/// - the removal succeeds;
/// - nothing of the attempt runs then.
#[test]
fn a_program_whose_group_is_stopped_is_removed() {
    let pool = OnThisMachine::new("stops", "stops", BRIEF);
    pool.launcher().start(&claim(attempt(1))).unwrap();
    pool.settled(attempt(1));

    let removal = pool.launcher().remove(attempt(1));

    assert_eq!(removal, Ok(()));
    assert!(!pool.runs(attempt(1)));
}

/// A program that puts another file in the place of its output is seen to run still, and does not outlive its removal.
///
/// Scenario: an attempt's program takes its output's file away from the attempt's folder, puts another there, and runs on; the attempt is removed.
///
/// Expected behavior:
/// - before the removal, the attempt runs;
/// - the removal succeeds, and what the attempt started comes to its end.
#[test]
fn a_program_that_replaces_its_output_does_not_outlive_its_removal() {
    let pool = OnThisMachine::new("replaces", "replaces", BRIEF);
    pool.launcher().start(&claim(attempt(1))).unwrap();
    pool.settled(attempt(1));

    let before = pool.launcher().process(attempt(1));
    let removal = pool.launcher().remove(attempt(1));

    assert_eq!(before, Ok(Some(Process::Runs)));
    assert_eq!(removal, Ok(()));
    // The supervisor holds the first output still as it exits, a moment after its last sign.
    pool.gone(attempt(1));
}

/// The supervisor stands outside the runner's session and outside the group that it ends.
///
/// Scenario: an attempt's program, one process, says its number and its supervisor's; the test asks the machine for the session and the group of each.
///
/// Expected behavior:
/// - the supervisor leads a session, and both stand in it;
/// - each leads a group of its own.
#[test]
fn a_supervisor_leads_a_session_and_its_program_a_group_in_it() {
    let pool = OnThisMachine::staying("session");
    let (program, mut numbers) = pool.lone(attempt(1));
    let start = pool.starting(program).start(&claim(attempt(1)));
    assert_eq!(start, Ok(()));
    let mut line = String::new();
    numbers.read_line(&mut line).unwrap();
    let both: Vec<_> = line
        .split_whitespace()
        .map(|number| Pid::from_raw(number.parse().unwrap()))
        .collect();

    let of = [getsid, getpgid].map(|asked| [asked(Some(both[0])), asked(Some(both[1]))]);

    let [program, supervisor] = [Ok(both[0]), Ok(both[1])];
    assert_eq!(of, [[supervisor, supervisor], [program, supervisor]]);
}

/// A program that keeps the words full does not hold its supervisor once it ended.
///
/// Scenario: the programs of four attempts each leave a process that writes to the attempt's words without an end, and exit with 0; the test waits for ten seconds at most until nothing of the four runs, which takes far less on a machine at work.
///
/// Expected behavior:
/// - nothing of the four runs within that time;
/// - each program is said to have exited with 0.
#[test]
fn a_program_that_fills_the_words_does_not_hold_its_supervisor() {
    let four = [1, 2, 3, 4].map(attempt);
    let pool = OnThisMachine::staying("fills");
    let launcher = pool.starting(Program {
        path: "/bin/sh".into(),
        arguments: vec![
            "-c".into(),
            "echo $$ >leader; cat /dev/zero >../words & sleep 0.2; exit 0".into(),
        ],
        environment: vec![("PATH".into(), "/usr/bin:/bin".into())],
    });
    for attempt in four {
        launcher.start(&claim(attempt)).unwrap();
    }
    let outputs = four.map(|attempt| File::open(pool.folder(attempt).join("out")).unwrap());
    let (tell, told) = mpsc::channel();
    thread::spawn(move || {
        for out in outputs {
            out.lock_shared().unwrap();
        }
        let _ = tell.send(());
    });

    let gone = told.recv_timeout(Duration::from_secs(10));

    if gone.is_err() {
        for attempt in four {
            free(&pool.folder(attempt));
        }
        let _ = told.recv_timeout(Duration::from_secs(10));
    }
    assert_eq!(gone, Ok(()), "the four end in time");
    for attempt in four {
        let process = launcher.process(attempt);
        assert_eq!(process, Ok(Some(Process::Ended(Ending::Exited(0)))));
    }
}

/// Frees the supervisor of the attempt whose folder is `folder` from words that are full, so that a test which finds it held leaves nothing running.
fn free(folder: &Path) {
    let words = OpenOptions::new()
        .read(true)
        .custom_flags(OFlag::O_NONBLOCK.bits())
        .open(folder.join("words"));
    let leader = fs::read_to_string(folder.join("work/leader")).unwrap();
    // The number is the group's own while a supervisor that is held did not collect its leader; one that was not held has ended it.
    if File::open(folder.join("out")).unwrap().try_lock().is_err() {
        let _ = killpg(
            Pid::from_raw(leader.trim().parse().unwrap()),
            Signal::SIGKILL,
        );
    }
    let mut some = vec![0; 1 << 17];
    while words
        .as_ref()
        .is_ok_and(|mut words| words.read(&mut some).is_ok_and(|read| read > 0))
    {}
}

/// An attempt whose words are gone is one that began, and is not started again.
///
/// Scenario: an attempt's program takes the words of its attempt away, and exits with 0; the attempt's claim is started again; and the attempt is removed.
///
/// Expected behavior:
/// - the attempt is held, and its program exited with 0;
/// - the second start succeeds, and starts nothing;
/// - the removal succeeds, and the pool holds nothing then.
#[test]
fn an_attempt_whose_words_are_gone_is_not_started_twice() {
    let pool = OnThisMachine::new("unheard", "unheard", NEVER);
    pool.launcher().start(&claim(attempt(1))).unwrap();
    pool.gone(attempt(1));

    let ended = pool.launcher().process(attempt(1));
    let listed = pool.launcher().held();
    let again = pool.launcher().start(&claim(attempt(1)));
    let started = pool.started(attempt(1));
    let removal = pool.launcher().remove(attempt(1));

    assert_eq!(ended, Ok(Some(Process::Ended(Ending::Exited(0)))));
    let one = held(attempt(1), Standing::Ended);
    assert_eq!(listed, Ok(vec![one]));
    assert_eq!((again, started), (Ok(()), 1));
    assert_eq!((removal, pool.launcher().held()), (Ok(()), Ok(Vec::new())));
}

/// Where an attempt's ending is no plain file of the supervisor's words, nothing says how its program ended, so the attempt is lost as one that crashed, and the list of what the pool holds is whole.
///
/// Scenario: two attempts ended; in the place of the first one's ending stands in turn a folder, a named pipe that nobody writes to, a link to the second's ending, a link to a file that has no end, and a file that says something else.
///
/// Expected behavior:
/// - each time, nothing says how the first ended;
/// - each time, the pool holds the two: the first is lost, crashed, and the second ended.
#[test]
fn an_ending_that_is_no_plain_file_of_the_supervisors_is_silent() {
    let pool = OnThisMachine::new("forms", "0", NEVER);
    for card in [1, 2] {
        pool.launcher().start(&claim(attempt(card))).unwrap();
        pool.gone(attempt(card));
    }
    let [ending, other] = [1, 2].map(|card| pool.folder(attempt(card)).join("ended"));
    let before = pool.launcher().process(attempt(1));
    let silent = |form: &str| {
        let listed = in_order(pool.launcher().held().unwrap());
        let lost = held(attempt(1), Standing::Lost(ReturnedLoss::Crashed));
        let ended = held(attempt(2), Standing::Ended);
        assert_eq!(listed, [lost, ended], "{form}");
        let process = pool.launcher().process(attempt(1));
        assert_eq!(process, Ok(Some(Process::Silent)), "{form}");
    };

    fs::remove_file(&ending).unwrap();
    fs::create_dir(&ending).unwrap();
    silent("a folder");
    fs::remove_dir(&ending).unwrap();
    let made = Command::new("mkfifo").arg(&ending).status().unwrap();
    assert!(made.success());
    silent("a named pipe");
    for target in [other.as_path(), "/dev/zero".as_ref()] {
        fs::remove_file(&ending).unwrap();
        symlink(target, &ending).unwrap();
        silent("a link");
    }
    fs::remove_file(&ending).unwrap();
    fs::write(
        &ending,
        "exited 0\nand more than a supervisor says of one\n",
    )
    .unwrap();
    silent("another text");

    assert_eq!(before, Ok(Some(Process::Ended(Ending::Exited(0)))));
}

/// A program that ended before its supervisor watched for its end is said to have ended as it did.
///
/// Scenario: a supervisor is started over an attempt's folder with a program that exits with 7 at once, and with a pipe for its answer that is full, so that it waits between the program's start and the watch for its end; once the machine says that the program ended, the pipe is emptied.
///
/// Expected behavior:
/// - the supervisor answers that the program began, only then, and exits with 0;
/// - the program is said to have exited with 7.
#[test]
fn a_program_that_ended_before_it_was_watched_is_said_to_have_ended() {
    let pool = OnThisMachine::staying("unwatched");
    let folder = pool.folder(attempt(1));
    fs::create_dir_all(folder.join("work")).unwrap();
    let said = pool.place().with_file_name("said");
    for queue in [&folder.join("words"), &said] {
        mkfifo(queue, Mode::S_IRUSR | Mode::S_IWUSR).unwrap();
    }
    let (mut hears, mut full) = io::pipe().unwrap();
    fcntl(&full, FcntlArg::F_SETFL(OFlag::O_NONBLOCK)).unwrap();
    let mut filled = 0;
    while let Ok(more) = full.write(&[b'.'; 4096]) {
        filled += more;
    }
    fcntl(&full, FcntlArg::F_SETFL(OFlag::empty())).unwrap();

    let mut supervisor = Command::new(SUPERVISOR)
        .arg0(runner::SUPERVISOR)
        .arg(&folder)
        .arg(Path::new(STAND_INS).join("brief"))
        .arg(&said)
        .stdin(Stdio::null())
        .stdout(full)
        .stderr(File::create(folder.join("out")).unwrap())
        .spawn()
        .unwrap();
    let program = fs::read_to_string(&said).unwrap();
    // It ended, and waits to be collected.
    while !state(program.trim()).starts_with('Z') {}
    let mut answer = Vec::new();
    hears.read_to_end(&mut answer).unwrap();
    let exit = supervisor.wait().unwrap();

    assert_eq!(answer.split_off(filled), b"started\n");
    assert_eq!(exit.code(), Some(0));
    let process = pool.launcher().process(attempt(1));
    assert_eq!(process, Ok(Some(Process::Ended(Ending::Exited(7)))));
}

/// Returns the state of the process of the number `process`, in the machine's letters, of which `Z` is one that ended and was not collected.
fn state(process: &str) -> String {
    let asked = Command::new("ps")
        .args(["-o", "stat=", "-p", process])
        .output()
        .unwrap();
    String::from_utf8(asked.stdout).unwrap()
}

/// The supervisor writes how a program ended through no link that the program left.
///
/// Scenario: an attempt's program leaves a link to a file of its own where the supervisor writes an ending before it is whole, and exits with 0.
///
/// Expected behavior:
/// - the file is as the program wrote it;
/// - the program is said to have exited with 0.
#[test]
fn an_ending_is_written_through_no_link_of_the_programs() {
    let pool = OnThisMachine::new("links", "links", NEVER);
    pool.launcher().start(&claim(attempt(1))).unwrap();
    pool.gone(attempt(1));

    let victim = fs::read_to_string(pool.kept(attempt(1), "victim")).unwrap();
    let process = pool.launcher().process(attempt(1));

    assert_eq!(victim, "mine\n");
    assert_eq!(process, Ok(Some(Process::Ended(Ending::Exited(0)))));
}

/// What keeps an attempt's output and is out of reach fails the removal, which says what to do, and the attempt is removed once that is gone.
///
/// Scenario: an attempt's program ended, and the test holds its output locked, as a process that left the program's group and kept the output does; the attempt is removed, then the test lets go, and it is removed again.
///
/// Expected behavior:
/// - the first removal fails, names the output, and says to end by hand what holds it; the pool holds the attempt still;
/// - the second succeeds.
#[test]
fn what_no_word_reaches_fails_the_removal_and_is_named() {
    let pool = OnThisMachine::new("astray", "0", NEVER);
    pool.launcher().start(&claim(attempt(1))).unwrap();
    pool.gone(attempt(1));
    let out = pool.folder(attempt(1)).join("out");
    let astray = File::open(&out).unwrap();
    astray.lock().unwrap();
    let launcher = pool.waiting(
        SUPERVISOR,
        Waits {
            start: NEVER,
            grace: NEVER,
            gone: BRIEF,
        },
    );

    let failure = launcher.remove(attempt(1)).unwrap_err().to_string();
    let listed = launcher.held();
    drop(astray);
    let removal = launcher.remove(attempt(1));

    assert!(
        failure.contains(&format!("`lsof {}`", out.display())),
        "{failure}"
    );
    assert!(failure.contains("by hand"), "{failure}");
    assert_eq!(listed, Ok(vec![held(attempt(1), Standing::Runs)]));
    assert_eq!(removal, Ok(()));
}

/// A supervisor that never answers fails the start within its bound, and the start leaves nothing of the attempt.
///
/// Scenario: a launcher that waits a moment for an answer starts a claim, under a supervisor that says nothing and does not end.
///
/// Expected behavior:
/// - the start fails, and says that no answer came;
/// - the pool's place holds nothing.
#[test]
fn a_supervisor_that_never_answers_fails_the_start() {
    let pool = OnThisMachine::staying("mute");
    let mute = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/firstorder/launched/stand-in/mute"
    );
    let launcher = pool.waiting(
        mute,
        Waits {
            start: Duration::from_millis(100),
            grace: NEVER,
            gone: NEVER,
        },
    );

    let failure = launcher.start(&claim(attempt(1))).unwrap_err().to_string();

    assert!(failure.contains("did not answer"), "{failure}");
    assert_eq!(fs::read_dir(pool.place()).unwrap().count(), 0);
}

/// A launcher is not made where its supervisor's path is not whole.
///
/// Scenario: a launcher is opened over a place that is not there, once with a supervisor's path that begins at the folder that the process stands in, and once with a bare name.
///
/// Expected behavior:
/// - each time, it is refused, and the refusal says the path;
/// - each time, the place is not made.
#[test]
fn a_supervisors_path_that_is_not_whole_is_refused() {
    let pool = OnThisMachine::staying("no-whole-path");
    let place = pool.place().with_file_name("unmade");
    for path in ["target/debug/firstorder", "firstorder"] {
        let program = Program {
            path: "/usr/bin/true".into(),
            arguments: Vec::new(),
            environment: Vec::new(),
        };
        let waits = Waits {
            start: NEVER,
            grace: NEVER,
            gone: NEVER,
        };

        let opened = MachineLauncher::open(place.clone(), path.into(), program, waits);

        let refusal = opened.unwrap_err().to_string();
        assert!(refusal.contains(&format!("`{path}`")), "{refusal}");
        assert!(!place.exists(), "{path}");
    }
}

/// A supervisor's file whose form the machine does not know fails the start, and no shell is handed it.
///
/// Scenario: a launcher whose supervisor is a file that may be run and that opens with no `#!` starts a claim.
///
/// Expected behavior:
/// - the start fails, and says the supervisor and the machine's own reason, which no shell gives;
/// - the pool's place holds nothing.
#[test]
fn a_supervisor_of_no_known_form_is_refused_and_no_shell_is_handed_it() {
    let pool = OnThisMachine::staying("no-form-supervisor");
    let formless = Path::new(STAND_INS).join("no-form");
    let launcher = pool.waiting(
        formless.to_str().unwrap(),
        Waits {
            start: NEVER,
            grace: NEVER,
            gone: NEVER,
        },
    );

    let failure = launcher.start(&claim(attempt(1))).unwrap_err().to_string();

    // `ENOEXEC`, which each system numbers so: the form of the file is none that it runs.
    let why = Error::from_raw_os_error(8);
    let said = format!("`{}`, its supervisor: {why}", formless.display());
    assert!(failure.contains(&said), "{failure}");
    assert_eq!(fs::read_dir(pool.place()).unwrap().count(), 0);
}

/// Started under the supervisor's name, the program reads no command.
///
/// Scenario: the built program is given the word `describe`, once under its own name and once under the supervisor's, in a folder that is no attempt's.
///
/// Expected behavior:
/// - under its own name, it answers the command;
/// - under the supervisor's, it fails, and says on its standard output why it supervises nothing.
#[test]
fn the_supervisors_name_reaches_no_command() {
    let pool = OnThisMachine::staying("named");
    let said = |name: &str| {
        let mut program = Command::new(SUPERVISOR);
        let ran = program.arg0(name).arg("describe").current_dir(pool.place());
        let ran = ran.output().unwrap();
        (ran.status.success(), String::from_utf8(ran.stdout).unwrap())
    };

    let (answered, answer) = said("firstorder");
    let (supervised, why) = said(runner::SUPERVISOR);

    assert!(answered && answer.starts_with('{'), "{answer}");
    // It took the word for an attempt's folder, after which nothing named a program.
    assert_eq!((supervised, why.as_str()), (false, "No program was named."));
}

/// The word that starts the program as a scripted turn is no command's: it reaches none, and none offers it.
///
/// Scenario: in a folder that is no attempt's, the built program is given that word with `describe` after it; `describe` alone; and no word but the flag that lists every group and command.
///
/// Expected behavior:
/// - with the word, it exits with 1, having said that it could not read the file `order`, which a launcher leaves;
/// - neither what the program says of itself nor its whole list, each of which it answers, holds the word.
#[test]
fn the_word_of_a_scripted_turn_reaches_no_command() {
    let pool = OnThisMachine::staying("worded");
    let said = |words: &[&str]| {
        let mut program = Command::new(SUPERVISOR);
        let ran = program.args(words).current_dir(pool.place()).output();
        let ran = ran.unwrap();
        (ran.status.code(), String::from_utf8(ran.stdout).unwrap())
    };

    let (status, why) = said(&[turn::SCRIPTED, "describe"]);
    let offers = [&["describe"][..], &["--detail", "full"]].map(said);

    assert_eq!(status, Some(1));
    let unread = "The file `order` could not be read: ";
    assert!(why.starts_with(unread), "{why}");
    for (status, offered) in offers {
        assert_eq!(status, Some(0));
        assert!(!offered.contains(turn::SCRIPTED), "{offered}");
    }
}
