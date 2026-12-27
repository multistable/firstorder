// SPDX-License-Identifier: Apache-2.0
//! The launcher: what runs a pool's attempts where the pool runs turns, and why it did not do what it was asked.

use std::fmt::{self, Display, Formatter};

use wire::flow::{AttemptRef, HandedClaim};

/// What runs a pool's attempts where the pool runs turns. It knows what the pool holds from that place alone, and never from memory, so that a runner that starts again finds what the one before it left.
pub trait Launcher {
    /// Returns every attempt that the pool holds: each from its start until what was started for it is removed, whether or not anything of it still runs. One that ended by itself is among them, since an attempt that no call listed, and that a call leaves out, is handed out again, and would be started twice.
    ///
    /// # Errors
    ///
    /// Returns why they could not all be read. Those that could be are never returned alone, since an attempt left out would be taken for gone.
    fn held(&self) -> Result<Vec<AttemptRef>, LauncherFailure>;

    /// Starts the attempt of `claim`, from its work order as it came and its attempt token. One that the pool holds already is left as it is.
    ///
    /// # Errors
    ///
    /// Returns why the start failed, and then the pool is as it was: it holds nothing of an attempt that it did not hold, and holds still one that it held.
    fn start(&self, claim: &HandedClaim) -> Result<(), LauncherFailure>;

    /// Ends what runs of `attempt`, and returns once nothing of it does and the pool no longer holds it. One that the pool does not hold is removed already.
    ///
    /// # Errors
    ///
    /// Returns why it was not removed, and then the pool holds it still.
    fn remove(&self, attempt: AttemptRef) -> Result<(), LauncherFailure>;
}

/// Why a launcher did not do what it was asked, in a sentence for a person: no code tells two of them apart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LauncherFailure(String);

impl LauncherFailure {
    /// Returns the failure that `sentence` says.
    #[must_use]
    pub const fn new(sentence: String) -> Self {
        Self(sentence)
    }
}

impl Display for LauncherFailure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
