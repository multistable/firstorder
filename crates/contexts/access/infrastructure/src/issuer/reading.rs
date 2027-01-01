// SPDX-License-Identifier: Apache-2.0
//! What the program reads of an issuer for all who ask, its description or its keys, and the readings that it is read by. A reading is the program's own, and no asker's: whoever begins one may go, and it runs on for those who wait and for those who come.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use access_ports::Away;
use tokio::sync::watch;
use tokio::time::Instant;

use super::LONGEST;

/// How long after a reading again was begun no other is, whatever comes of it: an issuer whose tokens name a key that it does not publish is not asked for it at each sign-in.
const AGAIN: Duration = Duration::from_secs(60);

/// How long what a reading read is held, from when that reading began: so a key that its issuer has withdrawn is believed for no longer than this after the issuer stopped publishing it at each address that it has given for its keys.
const HELD: Duration = Duration::from_hours(1);

/// What a reading came to: what the issuer said, one value for all who waited for it, or that the issuer is away.
type Outcome<T> = Result<Arc<T>, Away>;

/// What is kept of one thing that an issuer says of itself, with the readings of it that others may wait for.
///
/// Each reading runs in a task of its own, with [`LONGEST`] of its own, to its end, whatever becomes of whoever began it; and of those begun while nothing is held one at a time does, and so of those begun since. Whoever needs its outcome waits for it as long as they themselves have, and takes it, good or bad. What is held is read under a lock that nothing waits under, and is held for [`HELD`] and no longer.
///
/// Where the adapter is dropped, a reading that is under way ends by itself, within its [`LONGEST`], and what it read is dropped with it: it only reads, so nobody is owed its end.
#[derive(Debug)]
pub(super) struct Kept<T>(Arc<Mutex<Standing<T>>>);

/// How what is kept stands.
#[derive(Debug)]
struct Standing<T> {
    /// What the last reading that went well read, which serves until it is as old as [`HELD`].
    held: Option<Held<T>>,
    /// The last reading that was begun while nothing was held.
    first: Option<Reading<T>>,
    /// The last reading that was begun since, for whoever what is held did not serve.
    again: Option<Reading<T>>,
}

/// What a reading that went well read.
#[derive(Debug)]
struct Held<T> {
    /// When that reading began, so that what it read is no older than it is taken for.
    since: Instant,
    /// What the issuer said.
    said: Arc<T>,
}

/// A reading, under way or ended.
#[derive(Debug)]
struct Reading<T> {
    /// When it began.
    began: Instant,
    /// What it came to; none until it ends.
    outcome: watch::Receiver<Option<Outcome<T>>>,
}

impl<T: Send + Sync + 'static> Kept<T> {
    /// Returns what holds nothing yet, and has read nothing.
    pub(super) fn nothing() -> Self {
        Self(Arc::new(Mutex::new(Standing {
            held: None,
            first: None,
            again: None,
        })))
    }

    /// Returns what is held. Where nothing is, it waits for the reading that is under way, or for one that it begins by `read`, which is handed the instant by which it is to end. A reading that failed is kept for nobody who comes after it.
    ///
    /// # Errors
    ///
    /// How the reading found the issuer away.
    pub(super) async fn first<F>(&self, read: impl FnOnce(Instant) -> F) -> Outcome<T>
    where
        F: Future<Output = Result<T, Away>> + Send + 'static,
    {
        let outcome = {
            let mut standing = locked(&self.0);
            let held = standing.held.as_ref();
            if let Some(held) = held.filter(|held| held.since.elapsed() < HELD) {
                return Ok(Arc::clone(&held.said));
            }
            // One that ended while nothing is held has failed, or what it read is held no more.
            self.joined(
                &mut standing.first,
                |first| !first.outcome.is_closed(),
                read,
            )
        };
        told(outcome).await
    }

    /// Returns what a reading again came to: the last one, where it was begun less than [`AGAIN`] ago, under way or ended, and else one that it begins by `read`, as [`Kept::first`] does.
    ///
    /// # Errors
    ///
    /// How that reading found the issuer away.
    pub(super) async fn again<F>(&self, read: impl FnOnce(Instant) -> F) -> Outcome<T>
    where
        F: Future<Output = Result<T, Away>> + Send + 'static,
    {
        let outcome = {
            let mut standing = locked(&self.0);
            self.joined(
                &mut standing.again,
                |again| again.began.elapsed() < AGAIN,
                read,
            )
        };
        told(outcome).await
    }

    /// Returns the outcome to wait for: that of the reading in `last`, where it `stands`, and else that of a reading which is begun by `read` and takes its place.
    fn joined<F>(
        &self,
        last: &mut Option<Reading<T>>,
        stands: impl FnOnce(&Reading<T>) -> bool,
        read: impl FnOnce(Instant) -> F,
    ) -> watch::Receiver<Option<Outcome<T>>>
    where
        F: Future<Output = Result<T, Away>> + Send + 'static,
    {
        match last {
            Some(reading) if stands(reading) => reading.outcome.clone(),
            last => last.insert(self.begun(read)).outcome.clone(),
        }
    }

    /// Begins a reading by `read`. Its task is in no span of whoever began it, so the span of its question is a root: a span stays open for as long as a child of it is, and whoever began the reading may be gone long before it ends.
    fn begun<F>(&self, read: impl FnOnce(Instant) -> F) -> Reading<T>
    where
        F: Future<Output = Result<T, Away>> + Send + 'static,
    {
        let began = Instant::now();
        let (tell, outcome) = watch::channel(None);
        let reading = read(began + LONGEST);
        let standing = Arc::clone(&self.0);
        tokio::spawn(async move {
            let went = reading.await.map(Arc::new);
            // Held before it is told, so that whoever comes from now on finds it or its outcome.
            if let Ok(said) = &went {
                let said = Arc::clone(said);
                locked(&standing).held = Some(Held { since: began, said });
            }
            tell.send_replace(Some(went));
        });
        Reading { began, outcome }
    }
}

/// Returns `standing`, for as long as it takes to look at it or to change it, and never across a wait. Nothing panics while it is locked.
fn locked<T>(standing: &Mutex<Standing<T>>) -> MutexGuard<'_, Standing<T>> {
    standing.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Waits for `outcome`, and returns it. A reading whose task the runtime ended says nothing any more, so that the issuer is unreachable to whoever waited for it.
async fn told<T>(mut outcome: watch::Receiver<Option<Outcome<T>>>) -> Outcome<T> {
    match outcome.wait_for(Option::is_some).await {
        Ok(told) => told.clone().unwrap_or(Err(Away::Unreachable)),
        Err(_) => Err(Away::Unreachable),
    }
}
