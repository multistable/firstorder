// SPDX-License-Identifier: Apache-2.0
//! The archive of a build.

use crate::builds;
use crate::platform::Platform;

/// The archive of one build of Postgres, which its maker packed: where it is fetched, and what it must be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Archive {
    /// Its own name without its ending, `.tar.gz`, which is also the name of the one folder that it holds.
    pub(crate) name: String,
    /// Its size in bytes.
    pub(crate) size: u64,
    /// Its SHA-256, as 64 lower-case hexadecimal digits.
    pub(crate) digest: String,
    /// Where it is fetched.
    pub(crate) address: String,
}

impl Archive {
    /// Returns the archive of the build for `platform`.
    #[must_use]
    pub fn of(platform: Platform) -> Self {
        builds::pinned(platform)
    }

    /// Returns its name without its ending, `.tar.gz`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns its size in bytes.
    #[must_use]
    pub const fn size(&self) -> u64 {
        self.size
    }

    /// Returns its SHA-256, as 64 lower-case hexadecimal digits.
    #[must_use]
    pub fn digest(&self) -> &str {
        &self.digest
    }

    /// Returns the address at which it is fetched.
    #[must_use]
    pub fn address(&self) -> &str {
        &self.address
    }
}
