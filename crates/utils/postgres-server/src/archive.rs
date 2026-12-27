// SPDX-License-Identifier: Apache-2.0
//! The archive of a build, and the way from its address to a build's folder in the cache.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use sha2::{Digest as _, Sha256};

use crate::failure::NotUnpacked;
use crate::fetch::{Over, fetch};
use crate::platform::Platform;
use crate::scratch::Scratch;
use crate::{builds, unpack};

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
    /// What it is fetched over.
    pub(crate) over: Over,
}

impl Archive {
    /// Returns the archive of the build for `platform`.
    #[must_use]
    pub fn of(platform: Platform) -> Self {
        builds::pinned(platform)
    }

    /// Returns its name without its ending, `.tar.gz`: the name of the build's folder under the cache folder.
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

    /// Returns the build's folder under `cache`, whose programs stand in its `bin/`: the one that stands there already, asking nobody; or else one unpacked from the archive that `cache` keeps, or, where it keeps none that fits, from the archive fetched now, which `cache` then keeps. `cache` is made where it is absent. Nothing of an archive is read as an archive before its size and its digest fit, and the folder and the archive each take their name only once they are whole, so what a call that was cut off leaves is never taken for either. Two calls at once need no lock: one that finds the folder made by another when it comes to move its own answers that one.
    ///
    /// # Errors
    ///
    /// [`NotUnpacked`], whose cases say why.
    pub fn unpacked(&self, cache: &Path) -> Result<PathBuf, NotUnpacked> {
        let folder = cache.join(&self.name);
        if folder.is_dir() {
            return Ok(folder);
        }
        let unwritten = |error: io::Error| NotUnpacked::cache(cache, &error);
        fs::create_dir_all(cache).map_err(unwritten)?;
        let scratch = Scratch::new(cache, &self.name).map_err(unwritten)?;
        let bytes = self.bytes(cache, &scratch)?;

        match unpack::stray(&bytes, &self.name) {
            Ok(None) => {}
            Ok(Some(entry)) => {
                return Err(NotUnpacked::Stray {
                    address: self.address.clone(),
                    entry,
                });
            }
            Err(error) => return Err(NotUnpacked::unread(&self.address, &error)),
        }
        unpack::unpack(&bytes, scratch.path()).map_err(unwritten)?;
        match fs::rename(scratch.path().join(&self.name), &folder) {
            // Another call was first, and its folder is as whole as this one.
            Err(_) if folder.is_dir() => Ok(folder),
            moved => moved.map(|()| folder).map_err(unwritten),
        }
    }

    /// Returns the archive's bytes, which fit: those that `cache` keeps, or else those fetched now, which are then kept there. Bytes that `cache` keeps and that do not fit are removed.
    fn bytes(&self, cache: &Path, scratch: &Scratch) -> Result<Vec<u8>, NotUnpacked> {
        let unwritten = |error: io::Error| NotUnpacked::cache(cache, &error);
        let kept = cache.join(format!("{}.tar.gz", self.name));
        match fs::read(&kept) {
            Ok(bytes) if self.fits(&bytes).is_ok() => return Ok(bytes),
            Ok(_) => match fs::remove_file(&kept) {
                // Another call at once may have removed it.
                Err(error) if error.kind() != io::ErrorKind::NotFound => {
                    return Err(unwritten(error));
                }
                Ok(()) | Err(_) => {}
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(unwritten(error)),
        }

        let bytes =
            fetch(&self.address, &self.over, self.size).map_err(|why| NotUnpacked::NotFetched {
                address: self.address.clone(),
                why,
            })?;
        self.fits(&bytes)?;
        let whole = scratch.path().join("fetched");
        fs::write(&whole, &bytes).map_err(unwritten)?;
        fs::rename(&whole, &kept).map_err(unwritten)?;
        Ok(bytes)
    }

    /// Checks that `bytes` are the archive's, by their number and then by their digest.
    fn fits(&self, bytes: &[u8]) -> Result<(), NotUnpacked> {
        if u64::try_from(bytes.len()) != Ok(self.size) {
            return Err(NotUnpacked::AnotherSize {
                address: self.address.clone(),
                pinned: self.size,
            });
        }
        let found = digest(bytes);
        if found != self.digest {
            return Err(NotUnpacked::AnotherDigest {
                address: self.address.clone(),
                pinned: self.digest.clone(),
                found,
            });
        }
        Ok(())
    }
}

/// Returns the SHA-256 of `bytes`, as 64 lower-case hexadecimal digits.
pub(crate) fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
