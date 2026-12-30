// SPDX-License-Identifier: Apache-2.0
//! The end of the asking with its pool closed, held here since no caller can close a database's pool: a caller drops its handles.

use std::future;

use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::sync::mpsc::{self, UnboundedSender};
use tokio::time::interval;

use super::{EVERY, NoPassword, Password, PasswordSource, ask_again};

/// A source of a test's own, which tells the test of each ask.
struct Told {
    /// What it tells the test by.
    tell: UnboundedSender<()>,
    /// What it answers each ask, or none where it never answers.
    answer: Option<&'static str>,
}

impl PasswordSource for Told {
    async fn password(&self) -> Result<Password, NoPassword> {
        self.tell.send(()).unwrap();
        match self.answer {
            Some(text) => Ok(Password::new(text.to_owned())),
            None => future::pending().await,
        }
    }
}

/// A pool that is closed ends the asking, between two asks and in the middle of one.
///
/// Scenario: on the runtime's paused clock, the task that asks runs on a pool that opened no connection, with a source that answers each ask, then with one that never answers; once the source is asked, the pool is closed.
///
/// Expected behavior:
/// - each time, the source is gone, and was asked no more;
/// - the task has ended by itself.
#[tokio::test(start_paused = true)]
async fn a_pool_that_is_closed_ends_the_asking() {
    for answer in [Some("given"), None] {
        let pool = PgPoolOptions::new().connect_lazy_with(PgConnectOptions::new_without_pgpass());
        let (tell, mut asked) = mpsc::unbounded_channel();
        let source = Told { tell, answer };
        let asking = tokio::spawn(ask_again(pool.clone(), source, interval(EVERY)));

        let first = asked.recv().await;
        pool.close().await;
        let after = asked.recv().await;

        assert_eq!(first, Some(()), "{answer:?}");
        assert_eq!(after, None, "{answer:?}");
        assert!(asking.is_finished(), "{answer:?}");
    }
}
