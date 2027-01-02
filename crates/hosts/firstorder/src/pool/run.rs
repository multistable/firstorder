// SPDX-License-Identifier: Apache-2.0
//! What `pool run` runs: the runner (of a pool) that a line says, over the launcher of the cluster that this process is in and the program at the address that the environment gives, until a signal, another runner or what only a person mends ends it.
//!
//! It is four steps, each of which ends it with a refusal where it fails: it takes the signals that ask it to end; it reads and judges all that the line names, and asks nobody; it asks the cluster for the pool's list, once; and only then it registers, and goes round. The list comes before the call that registers, since that call takes the place of the pool's active runner: one that its own cluster refuses is to take nobody's.

use std::cell::RefCell;
use std::ffi::{OsStr, OsString};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::time::Duration;

use cli::{Pace, Refused, Rested, RunPool, Running, Timer};
use client::{REPORT, Server, Stop, quoted};
use runner::{
    ClusterFailure, ClusterLauncher, ClusterPool, Finished, LauncherFailure, Orders, PoolName,
    ProgramCalls, ProgramOverHttp, Runner, Sessions, Unanswered, Went, Word,
};
use serde_json::Value;
use wire::board::Seconds;
use wire::flow::{
    Acknowledged, ClaimAnswer, ClaimCall, PoolSessions, RegisterCall, RetireCall, ReturnAnswer,
    ReturnCall,
};
use wire::{Code, PoolRan, RunnerEnd, Saying, Time};

use crate::machine::private::{Others, Unfit, Unread, line, refused, unread};
use crate::machine::{Clock, drawn};
use crate::serve::{BUILD, of_a_runner, order_key};

/// How long the runner rests after a call or a round in which something failed. After one that went well it goes on at once, since its next `claim` waits for an answer at the server.
const AFTER_A_FAILURE: Duration = Duration::from_secs(5);

/// How long each `claim` may wait at the server for new claims: the longest that the server lets one wait.
const WAITS: Seconds = match NonZeroU32::new(30) {
    Some(seconds) => Seconds::new(seconds),
    None => Seconds::new(NonZeroU32::MIN),
};

/// The flag that names the file of the pool's token.
const POOL_TOKEN: &str = "--pool-token";

/// The flag that names the file of the sessions' values.
const SESSIONS: &str = "--sessions";

/// What the program's environment and its composition give a pool's runner (of a pool).
pub(crate) struct Pool {
    /// The value of [`client::URL_VARIABLE`], the server's address, where it is set. The variables of a token are not read, nor is the credentials file: a runner shows the token that its line names, and never a person's.
    pub(crate) url: Option<OsString>,
    /// The clock by which a work order's last time has passed or not.
    pub(crate) now: fn() -> Time,
}

impl RunPool for Pool {
    fn run(
        &self,
        running: Running,
        saying: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<PoolRan, Box<Refused>> {
        let mut timer = Clock.begin()?;
        let Ready {
            runner,
            calls,
            cluster,
            sessions,
        } = Ready::read(self.url.as_deref(), running)?;
        let namespace = cluster.namespace.clone();
        let launcher =
            ClusterLauncher::around(cluster, sessions).map_err(|failure| unlaunched(&failure))?;
        let running = Goes {
            runner: &runner,
            calls: &calls,
            launcher: &launcher,
            namespace: &namespace,
        };
        running.until_it_ends(self.now, timer.as_mut(), saying)
    }
}

/// All that a line of `pool run` names, read and judged, with nobody asked of it.
struct Ready {
    /// The runner, under an id drawn for this start.
    runner: Runner,
    /// The calls of its pool.
    calls: Calls,
    /// Where its sessions run.
    cluster: ClusterPool,
    /// What each of them is given.
    sessions: Sessions,
}

impl Ready {
    /// Reads what `running` names, with the program at `url`.
    ///
    /// # Errors
    ///
    /// `usage` for the first of these that is so: no address is set; the token's file is not read, or the address or the token is not one, or the token is another organisation's; the key's file is not read, or holds no public half; or the file of the sessions' values is not read, or is not one. `bug` where the system gives no random bytes.
    fn read(url: Option<&OsStr>, running: Running) -> Result<Self, Box<Refused>> {
        let Running {
            organisation,
            pool: id,
            namespace,
            pool_token,
            order_key: key,
            sessions,
        } = running;
        let url = url.filter(|url| !url.is_empty()).ok_or_else(unnamed)?;
        let pool = PoolName { organisation, id };
        let calls = Calls::read(Place {
            // An address that is no UTF-8 text is no address, and no mark put in its place makes it one.
            url: url.to_string_lossy().into_owned(),
            pool: pool.clone(),
            token: pool_token,
        })?;
        let (known, order_key) = order_key(&key)?;
        let values = values(&sessions)?;
        let (version, build) =
            of_a_runner(BUILD).map_err(|refusal| Refused::of(*refusal, REPORT))?;
        Ok(Self {
            runner: Runner {
                id: drawn()?,
                version,
                build,
                pool: pool.clone(),
                waits: WAITS,
                orders: Orders::SignedBy(known),
            },
            cluster: ClusterPool { namespace, pool },
            sessions: Sessions {
                values,
                program: calls.server.clone(),
                order_key,
            },
            calls,
        })
    }
}

/// A runner that has all that it runs by.
struct Goes<'a> {
    /// The runner.
    runner: &'a Runner,
    /// The calls of its pool.
    calls: &'a Calls,
    /// The launcher of its cluster.
    launcher: &'a ClusterLauncher,
    /// The namespace of its sessions, as the line that it says names it.
    namespace: &'a str,
}

impl Goes<'_> {
    /// Asks the cluster for the pool's list once, and then registers and goes round until something ends the runner; after the `register` and after each round it rests by `timer`, which tells it of a signal. It hands `saying` its one line once the server took it.
    ///
    /// # Errors
    ///
    /// Why it ended before a signal had it retire, or that its line did not go out, at which it retires too.
    fn until_it_ends(
        &self,
        now: fn() -> Time,
        timer: &mut dyn Timer,
        saying: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<PoolRan, Box<Refused>> {
        self.listed()?;
        // Whether its line went out; none until it is said.
        let mut said = None;
        let finished = self.runner.run(self.calls, self.launcher, now, |went| {
            let rests = match went {
                Went::Well if !*said.get_or_insert_with(|| saying(&self.registered())) => {
                    return Word::Retire;
                }
                Went::Well => Duration::ZERO,
                Went::Amiss => AFTER_A_FAILURE,
            };
            match timer.rest(rests) {
                Rested::Whole => Word::GoOn,
                Rested::Interrupted => Word::Retire,
            }
        });
        if said == Some(false) {
            return Err(Refused::bug(
                "The line that says that the runner registered did not go out, so it runs no pool.",
            ));
        }
        match finished {
            Finished::Retired => Ok(PoolRan {
                ended: RunnerEnd::Retired,
            }),
            Finished::RetiredUnheard => Ok(PoolRan {
                ended: RunnerEnd::RetiredUnheard,
            }),
            Finished::Replaced => Err(replaced(&self.runner.pool)),
            Finished::Refused(stop) => Err(handed_on(*stop)),
        }
    }

    /// Returns the line that says that the runner registered.
    fn registered(&self) -> Saying {
        Saying::Registered {
            organisation: self.runner.pool.organisation.clone(),
            pool: self.runner.pool.id.clone(),
            namespace: self.namespace.to_owned(),
            runner: self.runner.id.clone(),
        }
    }

    /// Asks the cluster for the pool's list, before anything registers. A cluster that is away is no reason to end, since it may be back by the next round, and neither is another refusal than one of who asks.
    ///
    /// # Errors
    ///
    /// `usage` where the cluster refuses who asks, or what answers is not believed to be it.
    fn listed(&self) -> Result<(), Box<Refused>> {
        let Err(failure) = self.launcher.list() else {
            return Ok(());
        };
        if let Some(fix) = failure.fix() {
            return Err(Refused::usage(&failure.to_string(), fix));
        }
        match failure {
            ClusterFailure::Refused {
                code: code @ (401 | 403),
                reason: _,
                sentence: _,
            } => Err(unlisted(code, self.namespace)),
            ClusterFailure::Refused {
                code: _,
                reason: _,
                sentence: _,
            }
            | ClusterFailure::Away(_)
            | ClusterFailure::Unbelieved(_)
            | ClusterFailure::NotWhole
            | ClusterFailure::Outside(_) => Ok(()),
        }
    }
}

/// Where a pool's program is, whose pool it is, and the file of the pool's token.
struct Place {
    /// The program's address, as the environment gives it.
    url: String,
    /// The pool.
    pool: PoolName,
    /// The file of its token.
    token: PathBuf,
}

impl Place {
    /// Reads the token from its file, without the end of its line.
    ///
    /// # Errors
    ///
    /// `usage` where the file is not read, as [`Others::read`] says of one that holds a secret.
    fn token(&self) -> Result<String, Box<Refused>> {
        let held = Others::Nothing.read(&self.token).map_err(|why| match why {
            Unread::Closed(error) => unread(POOL_TOKEN, "the token", &error),
            Unread::Unfit(why) => barred(&self.token, why),
        })?;
        // Bytes that are no UTF-8 text are in no token, and the client refuses the mark that is put in their place.
        Ok(line(&String::from_utf8_lossy(&held)).to_owned())
    }

    /// Returns the program at its address, as it is written there once it was judged, and what makes the pool's calls of it with `token`.
    ///
    /// # Errors
    ///
    /// `usage` where the address or the token is not one, or the token is of another organisation than the pool's.
    fn called_with(&self, token: String) -> Result<(String, ProgramOverHttp), Box<Refused>> {
        let server = Server::given(
            (&self.url, &format!("`{}`", client::URL_VARIABLE)),
            (token, &format!("`{POOL_TOKEN}`'s file")),
        );
        let server = server.map_err(|stop| handed_on(*stop))?;
        if *server.organisation() != self.pool.organisation {
            return Err(anothers(&self.pool));
        }
        let url = server.url().to_owned();
        Ok((url, ProgramOverHttp::new(server, self.pool.id.clone())))
    }
}

/// The calls of a pool, each made with the token that the pool's file holds as the call is made, so that a token that is written over another is used from the next call on, and nothing is started again for it.
struct Calls {
    /// Where the program is, and the token's file.
    place: Place,
    /// The program's address, as it was judged, which a session is given too.
    server: String,
    /// The token that the last call was made with, and what makes the calls with it. That is made anew only where the file holds another text, so that from call to call its connection is kept, and the authorities that it checks the program by.
    held: RefCell<(String, ProgramOverHttp)>,
}

impl Calls {
    /// Reads the token of `place`, and returns the calls that are made with it.
    ///
    /// # Errors
    ///
    /// What [`Place::token`] and [`Place::called_with`] refuse.
    fn read(place: Place) -> Result<Self, Box<Refused>> {
        let token = place.token()?;
        let (server, program) = place.called_with(token.clone())?;
        Ok(Self {
            place,
            server,
            held: RefCell::new((token, program)),
        })
    }

    /// Makes `call` of the program, with the token that the file holds now. A file that is not read any more, or that holds no token of the pool's organisation, ends the runner: no call goes with the token that was read before, which whoever wrote the file may have taken back.
    fn made<T>(
        &self,
        call: impl FnOnce(&ProgramOverHttp) -> Result<T, Unanswered>,
    ) -> Result<T, Unanswered> {
        self.renew().map_err(|refused| {
            let Refused { refusal, fix } = *refused;
            Unanswered::Refused(Box::new(Stop::of(refusal, &fix)))
        })?;
        call(&self.held.borrow().1)
    }

    /// Reads the token's file again, and makes what makes the calls anew where it holds another.
    fn renew(&self) -> Result<(), Box<Refused>> {
        let token = self.place.token()?;
        if token == self.held.borrow().0 {
            return Ok(());
        }
        let (_, program) = self.place.called_with(token.clone())?;
        self.held.replace((token, program));
        Ok(())
    }
}

impl ProgramCalls for Calls {
    fn register(&self, call: &RegisterCall) -> Result<Acknowledged, Unanswered> {
        self.made(|program| program.register(call))
    }

    fn claim(&self, call: &ClaimCall) -> Result<ClaimAnswer, Unanswered> {
        self.made(|program| program.claim(call))
    }

    fn hand_back(&self, call: &ReturnCall) -> Result<ReturnAnswer, Unanswered> {
        self.made(|program| program.hand_back(call))
    }

    fn retire(&self, call: &RetireCall) -> Result<Acknowledged, Unanswered> {
        self.made(|program| program.retire(call))
    }
}

/// Reads the values of a pool's sessions from their file, `path`. They are no secret; but whoever writes the file says which image each session runs, so others than its owner may not write it.
///
/// # Errors
///
/// `usage` where the file is not read, or does not hold such values, a field that this program does not know among them, which is named.
fn values(path: &Path) -> Result<PoolSessions, Box<Refused>> {
    let another = "Give `--sessions` the file `sessions.json` that the chart `firstorder-pool` of this same version writes, as its ConfigMap holds it.";
    let held = Others::Read.read(path).map_err(|why| match why {
        Unread::Closed(error) => unread(SESSIONS, "a session", &error),
        Unread::Unfit(why) => refused(SESSIONS, path, Others::Read.says(why), another),
    })?;
    let value = serde_json::from_slice::<Value>(&held).ok();
    let Some(value) = value.filter(Value::is_object) else {
        return Err(refused(SESSIONS, path, "holds no JSON object", another));
    };
    serde_json::from_value(value).map_err(|error| {
        let why = format!("holds no values of a pool's sessions: {error}");
        refused(SESSIONS, path, &why, another)
    })
}

/// Refuses to run with no address of the server's.
fn unnamed() -> Box<Refused> {
    let variable = client::URL_VARIABLE;
    Refused::usage(
        &format!("`{variable}` is not set, and the runner has no server to call."),
        &format!(
            "Set `{variable}` to the server's address, as `https://<host>`: ask whoever runs the server for it."
        ),
    )
}

/// Refuses a token that is of another organisation than that of `pool`. It does not say whose the token is.
fn anothers(pool: &PoolName) -> Box<Refused> {
    let refused = Refused::usage(
        &format!(
            "The token that `{POOL_TOKEN}` names is not one of the organisation `{}`, which `--organisation` names.",
            pool.organisation
        ),
        &format!(
            "Give `--organisation` and `--pool` the ids of the pool whose token the file holds, or `{POOL_TOKEN}` the file of this pool's token."
        ),
    );
    refused.told([("argument", Value::from(POOL_TOKEN))])
}

/// Refuses the token's file `path`, which was opened and is not read for `why`. Followed as it is written, no fix leads to the same refusal again.
fn barred(path: &Path, why: Unfit) -> Box<Refused> {
    let shown = quoted(&path.display().to_string());
    let another = "then, where others may have read it, ask whoever runs the server for a new token of the pool's, and write that one to the file.";
    let fix = match why {
        Unfit::NoFile => format!("Give `{POOL_TOKEN}` the path of the token's own file."),
        Unfit::Anothers => "The user who runs this program has to own the file, or root, since whoever owns it has the pool's token. Ask whoever runs the server for a new token of the pool's, and write that one to a new file as the user who runs this program; or, where the file is mounted, have it mounted as root's.".to_owned(),
        Unfit::Shared => {
            format!("Let its owner alone read it, as `chmod 600 {shown}`; {another}")
        }
        Unfit::SharedByRoot => format!(
            "As root, let one group alone read it, as `chmod 440 {shown}`, with the user who runs this program in that group, or have it mounted so, as the chart `firstorder-pool` does; {another}"
        ),
    };
    refused(POOL_TOKEN, path, Others::Nothing.says(why), &fix)
}

/// Refuses to run with a launcher that was not made, for `failure`: this process is in no cluster, or its machine gave it no thread.
fn unlaunched(failure: &LauncherFailure) -> Box<Refused> {
    match failure.stop() {
        Some(stop) => handed_on(stop.clone()),
        None => Refused::bug(&failure.to_string()),
    }
}

/// Refuses to run in a cluster that answered `code` to the list of what the pool has in `namespace`: it does not know who asks, at 401, which no flag says, or does not let them, at 403, which another `--namespace` may mend.
fn unlisted(code: u16, namespace: &str) -> Box<Refused> {
    let message = format!(
        "The cluster refused to list the Jobs of the namespace `{namespace}`, or their pods, with {code}."
    );
    if code == 401 {
        return Refused::usage(
            &message,
            "The cluster does not take the token that this process shows it: run it in a pod that mounts the token of its own service account, as the chart `firstorder-pool` does.",
        );
    }
    let fix = format!(
        "Give `--namespace` the namespace in which the chart gives the runner its Role, and see that the Role is bound there to the service account that the runner's pod runs as: `kubectl auth can-i list jobs --namespace {namespace} --as system:serviceaccount:<the runner's namespace>:<its service account>` says so, and the same of `pods`."
    );
    Refused::usage(&message, &fix).told([("argument", Value::from("--namespace"))])
}

/// Refuses to go on for `pool`, whose active runner this one is no more.
fn replaced(pool: &PoolName) -> Box<Refused> {
    Refused::new(
        Code::Replaced,
        &format!(
            "Another runner registered for the pool `{}` of the organisation `{}` in this one's place, so this one calls no more.",
            pool.id, pool.organisation
        ),
        "See that the pool is installed once, and that no other runner of it runs: each one that registers takes the place of the one before. Start this one again only once that one is stopped.",
    )
}

/// Returns `stop`, which a call ended with, as the command answers it: with the fix that the server or the client wrote, and, where the server wrote none, that it is to be reported.
fn handed_on(stop: Stop) -> Box<Refused> {
    let Stop { refusal, fix } = stop;
    Refused::of(*refusal, fix.as_deref().unwrap_or(REPORT))
}

#[cfg(test)]
pub(crate) mod tests;
