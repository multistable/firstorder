// SPDX-License-Identifier: Apache-2.0
//! Where the salt of each line comes from: 16 bytes drawn from the system for the one line, or, in the tests, a count.

#[cfg(feature = "testing")]
use std::sync::Arc;
#[cfg(feature = "testing")]
use std::sync::atomic::{AtomicU64, Ordering};

use board_domain::chain::Salt;
use board_ports::Failure;

/// Where a store takes the salt of each line that it writes from. A clone takes from the same place.
#[derive(Clone, Debug)]
pub(crate) enum Salts {
    /// The system's random bytes, drawn anew for each line.
    Drawn,
    /// A count from 1, one more for each line, so that the digests of a test are the same at each run.
    #[cfg(feature = "testing")]
    Counted(Arc<AtomicU64>),
}

impl Salts {
    /// Returns salts counted from 1.
    #[cfg(feature = "testing")]
    pub(crate) fn counted() -> Self {
        Self::Counted(Arc::new(AtomicU64::new(1)))
    }

    /// Returns the salt of the next line.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where the system gives no random bytes: no line is kept under a salt that could be guessed.
    pub(crate) fn next(&self) -> Result<Salt, Failure> {
        match self {
            Self::Drawn => {
                let mut bytes = [0; 16];
                getrandom::fill(&mut bytes).map_err(|error| {
                    Failure::Corrupt(format!(
                        "The system gave no random bytes for a line's salt: {error}."
                    ))
                })?;
                Ok(Salt(bytes))
            }
            #[cfg(feature = "testing")]
            Self::Counted(next) => {
                let count = next.fetch_add(1, Ordering::Relaxed);
                Ok(Salt(u128::from(count).to_be_bytes()))
            }
        }
    }
}
