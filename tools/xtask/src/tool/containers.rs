// SPDX-License-Identifier: Apache-2.0
//! The containers that a run started, which go with it where it is told to end, as its folders do.

use std::os::unix::process::CommandExt as _;
use std::process::{Command, Stdio};
use std::sync::{Mutex, PoisonError, mpsc};
use std::time::Duration;

use nix::unistd::Pid;

use super::end;
use crate::finding::{Failure, Form};

/// The containers that this run started, by their names, which go with it.
static CONTAINERS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The seconds that the removal of a container may take where this program is told to end.
const REMOVAL: u64 = 20;

/// Removes the container `name` where this program is told to end, from before it is started until `released`.
pub(crate) fn contained(name: &str) {
    let mut containers = CONTAINERS.lock().unwrap_or_else(PoisonError::into_inner);
    containers.push(name.to_owned());
}

/// No longer removes the container `name` where this program is told to end: it is removed.
pub(crate) fn released(name: &str) {
    let mut containers = CONTAINERS.lock().unwrap_or_else(PoisonError::into_inner);
    containers.retain(|one| one != name);
}

/// Removes each container that is held, where this program is told to end, and says which could not be.
pub(super) fn removed() {
    let containers = CONTAINERS.lock().unwrap_or_else(PoisonError::into_inner);
    for name in containers.iter().filter(|name| !gone(name)) {
        unremoved(name);
    }
}

/// Removes the container `name`, for `REMOVAL` seconds at most, and says whether Docker did. No check starts meanwhile, so the program is listed in no group of theirs: the list is held.
fn gone(name: &str) -> bool {
    let mut docker = Command::new("docker");
    let docker = docker
        .args(["rm", "--force", name])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    let Ok(mut docker) = docker.spawn() else {
        return false;
    };
    let group = i32::try_from(docker.id()).map(Pid::from_raw);
    let (end_of, wait) = mpsc::channel();
    std::thread::spawn(move || end_of.send(docker.wait()));
    let ended = wait.recv_timeout(Duration::from_secs(REMOVAL));
    if ended.is_err() {
        let _ = group.map(end);
    }
    ended.is_ok_and(|status| status.is_ok_and(|status| status.success()))
}

/// Says that the container `name` could not be removed, and goes on: the folders still go, and this program ends by its signal.
#[expect(
    clippy::print_stderr,
    reason = "a run that is told to end, and cannot, says so on its own"
)]
fn unremoved(name: &str) {
    let fix = format!("remove it by hand: `docker rm --force {name}`");
    let what = format!("it was told to end, and cannot remove the container `{name}`");
    eprintln!("{}", Failure::new("xtask", &what, &fix).print(Form::Text));
}
