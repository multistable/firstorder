// SPDX-License-Identifier: Apache-2.0
//! The six builds of Postgres that the program takes, each pinned by its name, its size and its SHA-256, as the maker's release lists them.

use crate::archive::Archive;
use crate::fetch::Over;
use crate::platform::{Platform, Processor, System};

/// The maker's release, whose first two numbers are Postgres's own version.
const RELEASE: &str = "17.11.0";

/// Where the maker's releases stand, each under its own name.
const RELEASES: &str = "https://github.com/theseus-rs/postgresql-binaries/releases/download";

/// Returns Postgres's own version of the builds, as `17.11`.
pub(crate) fn version() -> &'static str {
    RELEASE
        .rsplit_once('.')
        .map_or(RELEASE, |(version, _)| version)
}

/// Returns the major version of the builds, as `17`: the one whose servers read a data folder that another of them wrote.
pub(crate) fn major() -> &'static str {
    RELEASE.split_once('.').map_or(RELEASE, |(major, _)| major)
}

/// Returns the archive of the build for `platform`.
pub(crate) fn pinned(platform: Platform) -> Archive {
    let (target, size, digest) = match (platform.system, platform.processor) {
        (System::MacOs, Processor::Aarch64) => (
            "aarch64-apple-darwin",
            12_718_705,
            "fd4b62794b160e26973a768a1eef3248aef9d2ff23ebd6d884a4299485e28e57",
        ),
        (System::MacOs, Processor::X86_64) => (
            "x86_64-apple-darwin",
            13_061_570,
            "e43a81b15e1cfe7f9d8fd79c6d4d0366e9001a5f690e322224dca704656602f7",
        ),
        (System::LinuxGnu, Processor::Aarch64) => (
            "aarch64-unknown-linux-gnu",
            11_575_925,
            "abffda09209280ec1502b73720dc4d254fb7fff9a072e324926c600a5b16c221",
        ),
        (System::LinuxGnu, Processor::X86_64) => (
            "x86_64-unknown-linux-gnu",
            11_765_174,
            "b7a1ba6bae6499d8296e3e81b0171eecfd1766ca9aaa0057e41ad3e844e5e2e0",
        ),
        (System::LinuxMusl, Processor::Aarch64) => (
            "aarch64-unknown-linux-musl",
            27_076_466,
            "fa8b09239c2b2adfbf9edc45a1b6386140cb8dfdf222cc53a41647872f4dcdc3",
        ),
        (System::LinuxMusl, Processor::X86_64) => (
            "x86_64-unknown-linux-musl",
            27_302_603,
            "81d183c8cd03cd79eb1d1d14ff3d7234e460a20598898ec650672827236dd69a",
        ),
    };
    let name = format!("postgresql-{RELEASE}-{target}");
    Archive {
        address: format!("{RELEASES}/{RELEASE}/{name}.tar.gz"),
        name,
        size,
        digest: digest.to_owned(),
        over: Over::Https,
    }
}
