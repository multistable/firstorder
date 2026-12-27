// SPDX-License-Identifier: Apache-2.0
//! What a build of Postgres is made for, and which of them this program takes its build for.

use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::path::Path;

/// The operating system that a build is made for, and, on Linux, the C library that its programs load.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    /// macOS.
    MacOs,
    /// Linux whose programs load glibc.
    LinuxGnu,
    /// Linux whose programs load musl.
    LinuxMusl,
}

/// The processor that a build is made for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Processor {
    /// Arm's, of 64 bits.
    Aarch64,
    /// Intel's and AMD's, of 64 bits.
    X86_64,
}

/// What a build is made for. Each value has a build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Platform {
    /// Its operating system, with its C library.
    pub system: System,
    /// Its processor.
    pub processor: Processor,
}

impl Platform {
    /// Returns the platform to take a build for: the operating system and the processor that this program was compiled for, and, on Linux, the C library whose loader stands on the machine that runs it.
    ///
    /// # Errors
    ///
    /// [`NoBuild`] where no build is made for such a machine.
    pub fn here() -> Result<Self, NoBuild> {
        Self::read(std::env::consts::OS, std::env::consts::ARCH, |loader| {
            Path::new(loader).exists()
        })
    }

    /// Returns what a machine is, from the names that Rust gives its operating system and its processor, and from whether a file stands at a path on it, which `stands` answers. On Linux the C library is the one whose loader stands on the machine, glibc's before musl's, and never the one that this program was compiled for, since a program that is linked to its C library whole runs beside either.
    ///
    /// # Errors
    ///
    /// [`NoBuild`] where no build is made for such a machine.
    pub fn read(
        system: &str,
        processor: &str,
        stands: impl Fn(&str) -> bool,
    ) -> Result<Self, NoBuild> {
        let none = || NoBuild::Machine {
            system: system.to_owned(),
            processor: processor.to_owned(),
        };
        let processor = match processor {
            "aarch64" => Processor::Aarch64,
            "x86_64" => Processor::X86_64,
            _ => return Err(none()),
        };
        let system = match system {
            "macos" => System::MacOs,
            "linux" => {
                let (gnu, musl) = loaders(processor);
                // Where both stand, the machine most often runs glibc and holds musl's loader to
                // build for it, and glibc's programs do not start under musl's loader. Not tried:
                // a musl system with a layer for glibc's programs, which keeps a loader at
                // glibc's path, and whose build may then not start. Such a machine's way out is
                // the address of a database of its own, which is the caller's to offer.
                if stands(gnu) {
                    System::LinuxGnu
                } else if stands(musl) {
                    System::LinuxMusl
                } else {
                    return Err(NoBuild::Loader { gnu, musl });
                }
            }
            _ => return Err(none()),
        };
        Ok(Self { system, processor })
    }
}

/// Returns where glibc's loader and musl's stand on Linux on `processor`: the paths that each library's programs hold.
const fn loaders(processor: Processor) -> (&'static str, &'static str) {
    match processor {
        Processor::Aarch64 => ("/lib/ld-linux-aarch64.so.1", "/lib/ld-musl-aarch64.so.1"),
        Processor::X86_64 => ("/lib64/ld-linux-x86-64.so.2", "/lib/ld-musl-x86_64.so.1"),
    }
}

/// Why no build is made for a machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoBuild {
    /// Its operating system or its processor has none.
    Machine {
        /// The operating system, as Rust names it.
        system: String,
        /// The processor, as Rust names it.
        processor: String,
    },
    /// It is Linux, and neither C library's loader stands on it, so no build's program would start.
    Loader {
        /// Where glibc's would stand.
        gnu: &'static str,
        /// Where musl's would stand.
        musl: &'static str,
    },
}

impl Display for NoBuild {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Machine { system, processor } => write!(
                formatter,
                "No build of Postgres is made for this machine, `{system}` on `{processor}`."
            ),
            Self::Loader { gnu, musl } => write!(
                formatter,
                "No build of Postgres runs on this machine: neither glibc's loader stands at `{gnu}`, nor musl's at `{musl}`."
            ),
        }
    }
}

impl Error for NoBuild {}
