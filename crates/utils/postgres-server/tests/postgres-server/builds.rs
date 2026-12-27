// SPDX-License-Identifier: Apache-2.0
//! The builds that are pinned, read against the maker's own listing of its release.

use firstorder_postgres_server::{Archive, Platform, Processor, System};

/// The major version of Postgres that a person's machine runs is the one that this repository's tests of the stores run on, as the image that `tools/xtask/tools.toml` pins says it.
///
/// Scenario: the version of the image `postgres` in that file, and the name of the archive for each of the six platforms.
///
/// Expected behavior:
/// - the first number of the version is the first number of each name.
///
/// The numbers after it are not compared, so that the image takes a security release before the maker has packed it.
#[test]
fn the_builds_and_the_tests_server_are_of_one_major_version() {
    let pins = include_str!("../../../../../tools/xtask/tools.toml");
    let (_, image) = pins
        .split_once("name = \"postgres\"\nversion = \"")
        .unwrap();
    let (major, _) = image.split_once('.').unwrap();

    for system in [System::MacOs, System::LinuxGnu, System::LinuxMusl] {
        for processor in [Processor::Aarch64, Processor::X86_64] {
            let archive = Archive::of(Platform { system, processor });
            let (first, _) = archive.name().split_once('.').unwrap();
            assert_eq!(first, format!("postgresql-{major}"));
        }
    }
}

/// Each platform's archive is the one that the maker's release 17.11.0 lists for it.
///
/// Scenario: the archive of each of the six platforms is asked for, and none is fetched.
///
/// Expected behavior:
/// - its name, its size and its SHA-256 are those that the release lists;
/// - its address is that file of the release, over HTTPS.
#[test]
fn each_platform_has_the_archive_that_the_release_lists() {
    let listed = [
        (
            (System::MacOs, Processor::Aarch64),
            "postgresql-17.11.0-aarch64-apple-darwin",
            12_718_705,
            "fd4b62794b160e26973a768a1eef3248aef9d2ff23ebd6d884a4299485e28e57",
        ),
        (
            (System::MacOs, Processor::X86_64),
            "postgresql-17.11.0-x86_64-apple-darwin",
            13_061_570,
            "e43a81b15e1cfe7f9d8fd79c6d4d0366e9001a5f690e322224dca704656602f7",
        ),
        (
            (System::LinuxGnu, Processor::Aarch64),
            "postgresql-17.11.0-aarch64-unknown-linux-gnu",
            11_575_925,
            "abffda09209280ec1502b73720dc4d254fb7fff9a072e324926c600a5b16c221",
        ),
        (
            (System::LinuxGnu, Processor::X86_64),
            "postgresql-17.11.0-x86_64-unknown-linux-gnu",
            11_765_174,
            "b7a1ba6bae6499d8296e3e81b0171eecfd1766ca9aaa0057e41ad3e844e5e2e0",
        ),
        (
            (System::LinuxMusl, Processor::Aarch64),
            "postgresql-17.11.0-aarch64-unknown-linux-musl",
            27_076_466,
            "fa8b09239c2b2adfbf9edc45a1b6386140cb8dfdf222cc53a41647872f4dcdc3",
        ),
        (
            (System::LinuxMusl, Processor::X86_64),
            "postgresql-17.11.0-x86_64-unknown-linux-musl",
            27_302_603,
            "81d183c8cd03cd79eb1d1d14ff3d7234e460a20598898ec650672827236dd69a",
        ),
    ];
    for ((system, processor), name, size, digest) in listed {
        let archive = Archive::of(Platform { system, processor });
        let read = (archive.name(), archive.size(), archive.digest());
        assert_eq!(read, (name, size, digest));
        assert_eq!(
            archive.address(),
            format!(
                "https://github.com/theseus-rs/postgresql-binaries/releases/download/17.11.0/{name}.tar.gz"
            )
        );
    }
}
