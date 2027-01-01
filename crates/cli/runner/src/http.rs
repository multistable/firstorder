// SPDX-License-Identifier: Apache-2.0
//! The program, as a runner reaches it over HTTP: the typed client's calls of a pool, each made once, with the token of the pool and a bound of the runner's own.

use std::time::Duration;

use client::{Client, Http, Read, Server, Stop};
use wire::Code;
use wire::flow::{
    Acknowledged, ClaimAnswer, ClaimCall, RegisterCall, RetireCall, ReturnAnswer, ReturnCall,
};
use wire::object::Id;

use crate::{PoolName, ProgramCalls, Unanswered};

/// The longest that one call of a runner may take, from opening its connection to the last byte of its answer. The program lets a `claim` wait for 30 seconds at most, so one that waits for all of them is answered before its runner gives it up.
const BOUND: Duration = Duration::from_secs(45);

/// The program, called over HTTP for one pool.
pub struct ProgramOverHttp {
    /// What carries each call, with the pool's token.
    http: Http,
    /// The pool, whose id the address of each call names, and whose organisation the token does.
    pool: PoolName,
}

impl ProgramOverHttp {
    /// Returns the program at `server`, called for the pool whose id is `id` and whose token `server` holds. The organisation that each call asks is the one that the token names.
    #[must_use]
    pub fn new(server: Server, id: Id) -> Self {
        let organisation = server.organisation().clone();
        Self {
            http: Http::new(Ok(server), BOUND),
            pool: PoolName { organisation, id },
        }
    }

    /// Returns the pool that it is called for, which its runner is to be the runner of.
    #[must_use]
    pub const fn pool(&self) -> &PoolName {
        &self.pool
    }

    /// Returns the longest that each of its calls may take, as what carries them holds it.
    #[must_use]
    pub fn bound(&self) -> Option<Duration> {
        self.http.bound()
    }

    /// Returns the client that makes the calls.
    fn client(&self) -> Client<'_> {
        Client::new(&self.http)
    }
}

impl ProgramCalls for ProgramOverHttp {
    fn register(&self, call: &RegisterCall) -> Result<Acknowledged, Unanswered> {
        answer(self.client().register(&self.pool.id, call))
    }

    fn claim(&self, call: &ClaimCall) -> Result<ClaimAnswer, Unanswered> {
        answer(self.client().claim(&self.pool.id, call))
    }

    fn hand_back(&self, call: &ReturnCall) -> Result<ReturnAnswer, Unanswered> {
        answer(self.client().hand_back(&self.pool.id, call))
    }

    fn retire(&self, call: &RetireCall) -> Result<Acknowledged, Unanswered> {
        answer(self.client().retire(&self.pool.id, call))
    }
}

/// Returns the answer that `read` holds, or why none came: away where nothing answered, or a gateway did for a program that did not; else what the client stopped with, whole.
fn answer<T>(read: Result<Read<T>, Box<Stop>>) -> Result<T, Unanswered> {
    read.map(|read| read.value).map_err(|stop| {
        if stop.refusal.code() == Code::Away {
            Unanswered::Away
        } else {
            Unanswered::Refused(stop)
        }
    })
}
