// SPDX-License-Identifier: Apache-2.0
//! What a build is made for, read from a machine that the test describes.

use firstorder_postgres_server::{NoBuild, Platform, Processor, System};

/// On macOS the processor alone tells the build.
///
/// Scenario: a machine of the operating system `macos`, on each processor that has a build, on which no file is looked for.
///
/// Expected behavior:
/// - it is macOS on that processor.
#[test]
fn on_macos_the_processor_tells_the_build() {
    for (name, processor) in [
        ("aarch64", Processor::Aarch64),
        ("x86_64", Processor::X86_64),
    ] {
        let read = Platform::read("macos", name, |loader| panic!("{loader} was looked for"));
        let system = System::MacOs;
        assert_eq!(read, Ok(Platform { system, processor }));
    }
}

/// On Linux the C library whose loader stands on the machine tells the build, and never the one that the asking program was compiled for.
///
/// Scenario: a machine of the operating system `linux`, on each processor that has a build, with the loader of glibc, of musl, and of both, each at the path that its library's programs hold.
///
/// Expected behavior:
/// - with glibc's alone it is glibc's Linux, and with musl's alone musl's;
/// - with both it is glibc's.
#[test]
fn on_linux_the_loader_that_stands_tells_the_build() {
    let arm = ("/lib/ld-linux-aarch64.so.1", "/lib/ld-musl-aarch64.so.1");
    let intel = ("/lib64/ld-linux-x86-64.so.2", "/lib/ld-musl-x86_64.so.1");
    for (name, processor, (gnu, musl)) in [
        ("aarch64", Processor::Aarch64, arm),
        ("x86_64", Processor::X86_64, intel),
    ] {
        for (standing, system) in [
            (vec![gnu], System::LinuxGnu),
            (vec![musl], System::LinuxMusl),
            (vec![musl, gnu], System::LinuxGnu),
        ] {
            let read = Platform::read("linux", name, |loader| standing.contains(&loader));
            assert_eq!(read, Ok(Platform { system, processor }), "{standing:?}");
        }
    }
}

/// A Linux on which neither C library's loader stands has no build, since no build's program would start.
///
/// Scenario: a machine of the operating system `linux` on `x86_64`, on which no file stands.
///
/// Expected behavior:
/// - there is no build, and the refusal names the two paths at which a loader was looked for.
#[test]
fn a_linux_with_neither_loader_has_no_build() {
    let none = Platform::read("linux", "x86_64", |_| false).unwrap_err();
    assert_eq!(
        none.to_string(),
        "No build of Postgres runs on this machine: neither glibc's loader stands at `/lib64/ld-linux-x86-64.so.2`, nor musl's at `/lib/ld-musl-x86_64.so.1`."
    );
}

/// A machine whose operating system or processor has no build is refused by name, and given no other's build.
///
/// Scenario: Windows on a processor that has builds, and Linux on one that has none, each a machine on which any file stands.
///
/// Expected behavior:
/// - there is no build for either, and the refusal names the operating system and the processor.
#[test]
fn a_machine_that_no_build_is_made_for_is_refused_by_name() {
    for (system, processor) in [("windows", "x86_64"), ("linux", "riscv64")] {
        let none = Platform::read(system, processor, |_| true).unwrap_err();
        let machine = NoBuild::Machine {
            system: system.to_owned(),
            processor: processor.to_owned(),
        };
        assert_eq!(none, machine);
        assert_eq!(
            none.to_string(),
            format!("No build of Postgres is made for this machine, `{system}` on `{processor}`.")
        );
    }
}
