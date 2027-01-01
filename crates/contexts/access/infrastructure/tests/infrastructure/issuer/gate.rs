// SPDX-License-Identifier: Apache-2.0
//! The gate at which a test holds a question to the stand-in for an issuer, or breaks off its answer; the test's clock, moved on; and the one code that the tests exchange.

use std::time::Duration;

use access_domain::sign_in::{Asked, Claims};
use access_ports::suite::{asked, code};
use access_ports::{Issuer as _, NotExchanged};
use firstorder_access_infrastructure::OpenIdIssuer;
use firstorder_access_infrastructure::testing::issuer::StandIn;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _, copy, copy_bidirectional};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::Instant;

/// A gate before the stand-in: an address of its own, where each question waits until the test lets it through.
pub(crate) struct Gate {
    /// Where the questions come.
    listener: TcpListener,
    /// The port that the stand-in listens at.
    to: u16,
}

impl Gate {
    /// Returns a gate before `stand_in`.
    pub(crate) async fn before(stand_in: &StandIn) -> Self {
        Self {
            listener: TcpListener::bind("127.0.0.1:0").await.unwrap(),
            to: stand_in.port(),
        }
    }

    /// Returns the address of the gate.
    pub(crate) fn address(&self) -> String {
        format!("http://{}", self.listener.local_addr().unwrap())
    }

    /// Waits for the next question, and holds it.
    pub(crate) async fn asked(&self) -> Question {
        let (asker, _) = self.listener.accept().await.unwrap();
        let stand_in = TcpStream::connect(("127.0.0.1", self.to)).await.unwrap();
        Question { asker, stand_in }
    }

    /// Lets each question through, one after another as they come, until `asking` ends, and returns what it gives.
    pub(crate) async fn open<T>(&self, asking: impl Future<Output = T>) -> T {
        tokio::select! {
            told = asking => told,
            never = async { loop { self.asked().await.passes().await } } => never,
        }
    }
}

/// A question that a gate holds: a connection of the issuer under test, and one to the stand-in. Dropped, it is closed with no answer.
pub(crate) struct Question {
    /// Who asks.
    asker: TcpStream,
    /// Who answers.
    stand_in: TcpStream,
}

impl Question {
    /// Lets the question through, and its answer back, until both are done.
    pub(crate) async fn passes(mut self) {
        // An asker that went away is no failure of the gate's.
        copy_bidirectional(&mut self.asker, &mut self.stand_in)
            .await
            .ok();
    }

    /// Lets the question through, and closes the connection to who asks once the answer has come, with what comes up to the end of its first `last` given of it: nothing where `last` is empty.
    pub(crate) async fn breaks_off(mut self, last: &str) {
        let (mut question, mut asker) = self.asker.split();
        let (mut answer, mut stand_in) = self.stand_in.split();
        let mut come = Vec::new();
        let given = tokio::select! {
            given = async {
                loop {
                    answer.read_buf(&mut come).await.unwrap();
                    if let Some(at) = String::from_utf8_lossy(&come).find(last) {
                        break at + last.len();
                    }
                }
            } => given,
            passed = copy(&mut question, &mut stand_in) => panic!("the asker left: {passed:?}"),
        };
        asker.write_all(&come[..given]).await.unwrap();
    }
}

/// Moves this test's clock on by `seconds`, and lets it run again: an answer of the stand-in takes real time.
pub(crate) async fn later(seconds: u64) {
    until(Instant::now() + Duration::from_secs(seconds)).await;
}

/// Moves this test's clock on to `instant`, which is to come, and lets it run again, as [`later`] does.
pub(crate) async fn until(instant: Instant) {
    tokio::time::pause();
    tokio::time::advance(instant - Instant::now()).await;
    tokio::time::resume();
}

/// Returns what `issuer` says of the code `a-code`, by the verifier of the suite's request.
pub(crate) async fn exchange(issuer: &OpenIdIssuer) -> Result<Claims, NotExchanged> {
    let Asked { request, .. } = asked();
    issuer.exchange(&code("a-code"), &request.verifier).await
}
