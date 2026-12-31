// SPDX-License-Identifier: Apache-2.0
//! What these tests hand a scripted turn: what a launcher gives, a script, and the outside in their memory; and each call as the server that stands in there keeps it.

use std::cell::{Cell, RefCell};
use std::io;
use std::rc::Rc;
use std::time::Duration;

use client::testing::{Answering, response};
use client::{Call, Response, Stop, Transport};
use firstorder_turn::{Given, Moment, Outside, Script, Waited, play};
use serde_json::{Value, json};
use wire::flow::{AttemptToken, ToldEnding, WorkOrder};
use wire::{Code, Envelope, Sample as _, Time};

/// The sentence that every scripted turn says of itself.
pub(crate) const SENTENCE: &str =
    "No agent runs here: a script stands in for one, does no work and spends nothing.";

/// The token that a launcher gives.
pub(crate) const FIRST: &str = "the-first-token";

/// What one call meets.
#[derive(Clone, Debug)]
pub(crate) enum Met {
    /// An answer that hands this.
    Answer(Value),
    /// A refusal by this code, or no answer at all, where it is `away`.
    Refusal(Code),
}

/// What comes to a turn from its machine as it goes on.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Comes {
    /// It is asked to end in the wait of this number, from 1, of those of some time, which is over at once.
    AskedInWait(usize),
    /// It is asked to end during the call of this number, from 1.
    AskedInCall(usize),
    /// The machine's clock stands at this time once the wait of this number, from 1, is over, whatever its other clock says.
    ClockAt(usize, Time),
}

/// The outside of a turn, in a test's memory: a server that answers each call as the test says, in order, and two clocks that a wait moves alike, and nothing else.
pub(crate) struct InMemory {
    /// The server.
    server: Rc<Answering>,
    /// The token that each call showed, in order.
    shown: Rc<RefCell<Vec<String>>>,
    /// The moment.
    now: Cell<Moment>,
    /// How long each wait of some time was, in seconds, in order.
    waits: RefCell<Vec<u64>>,
    /// What comes to the turn. None where nothing does.
    comes: Option<Comes>,
    /// Each token that it was given to keep, in order.
    kept: RefCell<Vec<AttemptToken>>,
    /// Whether it keeps none.
    full: bool,
}

impl InMemory {
    /// Returns the outside each of whose calls meets the next of `met`, whose clock stands at [`start`], which keeps each token, and from which nothing comes to a turn.
    pub(crate) fn meeting(met: impl IntoIterator<Item = Met>) -> Self {
        let met = met.into_iter().map(|met| match met {
            Met::Answer(result) => {
                let envelope = Envelope::answered("turn", result, Vec::new());
                Ok(response(serde_json::to_vec(&envelope).unwrap()))
            }
            Met::Refusal(code) => Err(Box::new(stop(code))),
        });
        Self {
            server: Rc::new(Answering::new(met.collect())),
            shown: Rc::default(),
            now: Cell::new(Moment {
                time: start(),
                ran: Duration::ZERO,
            }),
            waits: RefCell::default(),
            comes: None,
            kept: RefCell::default(),
            full: false,
        }
    }

    /// Returns this outside, whose clock stands `seconds` after [`start`].
    pub(crate) fn starting_after(self, seconds: u32) -> Self {
        self.now.set(Moment {
            time: start().plus_seconds(seconds),
            ..self.now.get()
        });
        self
    }

    /// Returns this outside, from which `comes` comes to the turn.
    pub(crate) fn where_there(self, comes: Comes) -> Self {
        Self {
            comes: Some(comes),
            ..self
        }
    }

    /// Returns this outside, which keeps no token.
    pub(crate) fn full(self) -> Self {
        Self { full: true, ..self }
    }

    /// Returns each call that the server was given, in order.
    pub(crate) fn calls(&self) -> Vec<Value> {
        self.server.calls()
    }

    /// Returns the token that each call showed, in order.
    pub(crate) fn shown(&self) -> Vec<String> {
        self.shown.borrow().clone()
    }

    /// Returns how long each wait was, in seconds, in order.
    pub(crate) fn waits(&self) -> Vec<u64> {
        self.waits.borrow().clone()
    }

    /// Returns each token that it was given to keep, in order.
    pub(crate) fn kept(&self) -> Vec<AttemptToken> {
        self.kept.borrow().clone()
    }
}

/// What carries a turn's calls, with one token, to a server in a test's memory.
pub(crate) struct Carrier {
    /// The token's text.
    token: String,
    /// The server.
    server: Rc<Answering>,
    /// The token that each call showed.
    shown: Rc<RefCell<Vec<String>>>,
}

impl Transport for Carrier {
    fn call(&self, call: &Call<'_>) -> Result<Response, Box<Stop>> {
        self.shown.borrow_mut().push(self.token.clone());
        self.server.call(call)
    }
}

impl Outside for InMemory {
    type Transport = Carrier;

    fn now(&self) -> Moment {
        self.now.get()
    }

    fn wait(&self, long: Duration) -> Waited {
        let (calls, wait) = (self.calls().len(), self.waits.borrow().len() + 1);
        let (asked, set) = match self.comes {
            Some(Comes::AskedInCall(n)) if n == calls => return Waited::AskedToEnd,
            Some(Comes::AskedInWait(n)) => (n == wait, None),
            Some(Comes::ClockAt(n, time)) => (false, (n == wait).then_some(time)),
            Some(Comes::AskedInCall(_)) | None => (false, None),
        };
        if long.is_zero() {
            return Waited::Through;
        }
        let seconds = long.as_secs();
        self.waits.borrow_mut().push(seconds);
        if asked {
            return Waited::AskedToEnd;
        }
        let Moment { time, ran } = self.now.get();
        let went = || time.plus_seconds(u32::try_from(seconds).unwrap());
        self.now.set(Moment {
            time: set.unwrap_or_else(went),
            ran: ran + long,
        });
        Waited::Through
    }

    fn calling_with(&self, token: &AttemptToken) -> Carrier {
        Carrier {
            token: json!(token).as_str().unwrap().to_owned(),
            server: Rc::clone(&self.server),
            shown: Rc::clone(&self.shown),
        }
    }

    fn keep(&self, token: &AttemptToken) -> io::Result<()> {
        self.kept.borrow_mut().push(token.clone());
        if self.full {
            return Err(io::ErrorKind::StorageFull.into());
        }
        Ok(())
    }
}

/// Returns the time at which these turns start.
pub(crate) fn start() -> Time {
    WorkOrder::samples().remove(0).not_after
}

/// Returns the attempt token whose text is `text`.
pub(crate) fn token(text: &str) -> AttemptToken {
    text.to_owned().try_into().unwrap()
}

/// Returns what a launcher gives for the first attempt of card 1's first turn, of 240 minutes, with the token [`FIRST`] and no word of when it was claimed.
pub(crate) fn given() -> Given {
    Given {
        order: WorkOrder::samples().remove(0),
        token: token(FIRST),
        claimed: None,
    }
}

/// Returns the script of `steps`, each as a script's file writes it.
pub(crate) fn script(steps: &Value) -> Script {
    Script::read(json!({"steps": steps}).to_string().as_bytes()).unwrap()
}

/// Returns the script that waits for each of `seconds`, a step each, and does nothing else.
pub(crate) fn waiting(seconds: &[u32]) -> Script {
    let step = |seconds| json!({"step": "wait", "seconds": seconds});
    script(&seconds.iter().map(step).collect())
}

/// Plays the turn of `given` by `script` in `outside`, where it is heard to its end, and returns how it told that it ended.
pub(crate) fn played(given: &Given, script: Script, outside: &InMemory) -> ToldEnding {
    play(given, Ok(script), outside, &mut Vec::new()).unwrap()
}

/// Returns the answer to a report that lets the turn go on.
pub(crate) fn goes_on() -> Met {
    Met::Answer(json!({"stop": false}))
}

/// Returns the answer to a report that lets the turn go on, and gives it the token `text`.
pub(crate) fn renews(text: &str) -> Met {
    Met::Answer(json!({"stop": false, "attempt_token": text}))
}

/// Returns the answer to a report that has the turn stop.
pub(crate) fn stops() -> Met {
    Met::Answer(json!({"stop": true}))
}

/// Returns the answer to an end that was taken.
pub(crate) fn taken() -> Met {
    Met::Answer(json!({}))
}

/// Returns why a call stops that is refused by `code` here.
pub(crate) fn stop(code: Code) -> Stop {
    Stop::new(code, "It was refused.", "Mend it.")
}

/// Returns the report of card 1's first turn that says that it does `doing`, or nothing of what it does, and that it spent nothing.
pub(crate) fn report(doing: Option<&str>) -> Value {
    let mut said = json!({"spend": {"usd_micros": 0}});
    if let Some(doing) = doing {
        said["doing"] = json!(doing);
    }
    json!({"card": given().order.card, "turn": 1, "report": said})
}

/// Returns the first report of card 1's first turn, which says that no agent runs, whatever the script is.
pub(crate) fn opening() -> Value {
    report(Some(SENTENCE))
}

/// Returns the end of card 1's first turn that says that it ended as `how`, and that it spent nothing.
pub(crate) fn end(how: &str) -> Value {
    let said = json!({"how": how, "spend": {"usd_micros": 0}});
    json!({"card": given().order.card, "turn": 1, "end": said})
}
