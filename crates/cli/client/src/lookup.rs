// SPDX-License-Identifier: Apache-2.0
//! How the name of a server's host is looked up: by the library of HTTP's own resolver, with a lookup that failed told as a name that was not found.
//!
//! The library tells it so only where a lookup ends well and gives no address. One that fails it hands on as the system's own error, whose kind says nothing of a lookup, so that past this place no caller can tell it from a connection that broke, which the server may have heard. Here it is still known to be a lookup, and that no call was sent.

use ureq::config::Config;
use ureq::http::Uri;
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::NextTimeout;

/// The library's own resolver, with why a lookup gave no address told as [`told`] says.
#[derive(Debug, Default)]
pub(crate) struct Lookup(DefaultResolver);

impl Resolver for Lookup {
    fn resolve(
        &self,
        uri: &Uri,
        config: &Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        self.0.resolve(uri, config, timeout).map_err(told)
    }
}

/// Returns why a lookup gave no address, where the library says `failed`: that the name was not found, for each error of the system's, whatever its kind and its words; and what the library said for anything else, as an address that does not read, and a lookup that ran out of its time, after which another try may find the name.
fn told(failed: ureq::Error) -> ureq::Error {
    if let ureq::Error::Io(_) = failed {
        ureq::Error::HostNotFound
    } else {
        failed
    }
}

#[cfg(test)]
mod tests;
