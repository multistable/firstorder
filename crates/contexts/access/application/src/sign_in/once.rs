// SPDX-License-Identifier: Apache-2.0
//! The person who runs `up`, signed in from a browser of their own machine by the code of the opening that `up` made as it began to serve. The opening is in the memory of that one `up` alone: no store holds it, so no other program that serves the same database can take it, and it goes with the program that made it.

use std::sync::{Mutex, PoisonError};

use access_domain::sign_in::{Admitted, NotOpened, Opening, OpeningCode, Use};
use access_ports::{Failure, SignIns};
use wire::Time;
use wire::access::OrganisationId;
use wire::board::ActorId;

use crate::returning::UnkeptSignIn;

/// An opening (of `up`'s pages), with whether it was taken: what one `up` keeps of it, from when it makes it to its own end.
#[derive(Debug)]
pub struct Once {
    /// The opening.
    opening: Opening,
    /// Whether it was taken, under the lock by which of two who take it at once one does.
    used: Mutex<Use>,
}

impl Once {
    /// Returns when the opening ends.
    #[must_use]
    pub const fn ends(&self) -> Time {
        self.opening.ends()
    }

    /// Takes the opening by `code`, at `at`, and returns whom it signs in. It is marked as taken before that is answered, whatever comes of it then.
    ///
    /// # Errors
    ///
    /// What [`Opening::taken`] says, and then nothing is marked.
    fn taken(&self, code: &OpeningCode, at: Time) -> Result<Admitted, NotOpened> {
        // Nothing that the lock covers can panic half done, so what it holds is whole.
        let mut used = self.used.lock().unwrap_or_else(PoisonError::into_inner);
        let admitted = self.opening.taken(*used, code, at)?;
        *used = Use::Used;
        Ok(admitted)
    }
}

/// Makes the opening by which `member`, whom its caller found to be the person who runs `up`, is signed in to `organisation`, from the time of `unit`, a unit of the board's store that its caller began, and which is dropped, since nothing is written; and returns it, for that `up` to keep, with its code, written from `random`, 32 bytes that its caller drew at random. Nothing answers the code again.
///
/// # Errors
///
/// The store's failure, as its `now` says.
pub async fn opening<S: SignIns>(
    store: &S,
    unit: S::Unit,
    organisation: OrganisationId,
    member: ActorId,
    random: &[u8; 32],
) -> Result<(Once, OpeningCode), Failure> {
    let (_, now) = store.now(unit).await?;
    let (opening, code) = Opening::made(random, organisation, member, now);
    let once = Once {
        opening,
        used: Mutex::new(Use::Unused),
    };
    Ok((once, code))
}

/// Signs in the member of the opening that `once` keeps, for whoever shows its `code`, in `unit`, a unit of the board's store that its caller began: takes the opening, at the unit's time; ends every sign-in that the member had, so that whoever took an earlier opening in their place is signed in no more; and writes the sign-in of the browser that shows the code, whose secret is written from `random`, 32 bytes that its caller drew at random. It hands the unit back, not finished, with the sign-in as [`UnkeptSignIn`] says it, for its caller to keep both by [`UnkeptSignIn::keep`].
///
/// The opening is taken first, so a failure after that costs its person another run of `up`, and never signs two browsers in.
///
/// # Errors
///
/// The store's failure, as each of its calls says. The unit is then dropped, as where nobody is signed in, and keeps nothing.
pub async fn opened<S: SignIns>(
    store: &S,
    unit: S::Unit,
    once: &Once,
    code: &OpeningCode,
    random: &[u8; 32],
) -> Result<Result<(S::Unit, UnkeptSignIn), NotOpened>, Failure> {
    if !store.is_of(once.opening.organisation()) {
        return Ok(Err(NotOpened::Code));
    }
    let unit = store.lock_tokens(unit).await?;
    let (unit, now) = store.now(unit).await?;
    let admitted = match once.taken(code, now) {
        Ok(admitted) => admitted,
        Err(refused) => return Ok(Err(refused)),
    };
    let unit = store.end_sign_ins(unit, admitted.member()).await?;
    let written = UnkeptSignIn::written(store, unit, &admitted, random).await?;
    Ok(Ok(written))
}
