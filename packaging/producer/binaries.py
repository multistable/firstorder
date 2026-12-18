# SPDX-License-Identifier: Apache-2.0
"""What a platform's binary is, held to its wheel's tags.

That is its processor, the oldest macOS it states, and whether it loads a C library.
"""

import re
import struct

from producer.release import Platform

# How a 64-bit Mach-O file opens, and the kind of an ELF's segment that names the program
# interpreter.
MACH_O_64 = 0xFEEDFACF
PT_INTERP = 3

# The processor each Rust target names first, as a Mach-O's `cputype` and an
# ELF's `e_machine` give it.
MACH_O_CPUS = {0x01000007: "x86_64", 0x0100000C: "aarch64"}
ELF_MACHINES = {0x3E: "x86_64", 0xB7: "aarch64"}


def macos_binary(binary: bytes) -> tuple[str, tuple[int, int]]:
    """A 64-bit Mach-O binary's processor, and the oldest macOS it runs on, as
    major and minor: `minos` of its `LC_BUILD_VERSION`, or `version` of the
    older `LC_VERSION_MIN_MACOSX`, which the linker writes below 10.14. A
    `ValueError` says what is wrong with a file that is no such binary, and
    `struct.error` is raised by one that ends before its header does."""
    if binary[:4] != struct.pack("<I", MACH_O_64):
        raise ValueError("the program is not a 64-bit Mach-O file")
    _, cputype, _, _, commands = struct.unpack_from("<IIiII", binary)
    offset = 32
    for _ in range(commands):
        command, size = struct.unpack_from("<II", binary, offset)
        # LC_BUILD_VERSION holds the platform first, LC_VERSION_MIN_MACOSX not.
        at = {0x32: 12, 0x24: 8}.get(command)
        if at is not None:
            version = struct.unpack_from("<I", binary, offset + at)[0]
            return MACH_O_CPUS.get(cputype, hex(cputype)), (version >> 16, (version >> 8) & 0xFF)
        offset += size
    raise ValueError("the program states the oldest macOS it runs on in no load command read here")


def linux_binary(binary: bytes) -> tuple[str, bool]:
    """A 64-bit little-endian ELF binary's processor, and whether it asks for
    no program interpreter, so that it loads no C library of the machine. A
    `ValueError` says what is wrong with a file that is no such binary, and
    `struct.error` is raised by one that ends before its header does."""
    if binary[:6] != b"\x7fELF\x02\x01":
        raise ValueError("the program is not a 64-bit little-endian ELF file")
    machine = struct.unpack_from("<H", binary, 0x12)[0]
    table = struct.unpack_from("<Q", binary, 0x20)[0]
    size, count = struct.unpack_from("<HH", binary, 0x36)
    kinds = [struct.unpack_from("<I", binary, table + index * size)[0] for index in range(count)]
    return ELF_MACHINES.get(machine, hex(machine)), PT_INTERP not in kinds


# The processor a wheel tag's architecture names, as the binary's header
# gives it.
TAG_ARCHES = {"x86_64": "x86_64", "aarch64": "aarch64", "arm64": "aarch64"}

# The oldest macOS a Rust target's binary states by default, for the
# stand-in headers of the producer's cases; a real binary is read for its own.
RUST_MACOS = {"x86_64-apple-darwin": (10, 12), "aarch64-apple-darwin": (11, 0)}
MACH_O_CPU = {"x86_64": 0x01000007, "aarch64": 0x0100000C}
ELF_MACHINE = {"x86_64": 0x3E, "aarch64": 0xB7}


def stand_in_binary(
    target: str, macos: tuple[int, int] | None = None, *, interpreter: bool = False
) -> bytes:
    """A binary's header as the build of `target` writes it, and nothing
    else: a Mach-O with `LC_BUILD_VERSION` stating `macos` (Rust's default
    for the target when None), or a static ELF (with `PT_INTERP` when
    `interpreter`)."""
    cpu = target.split("-", maxsplit=1)[0]
    if target.endswith("-apple-darwin"):
        major, minor = macos or RUST_MACOS[target]
        command = struct.pack("<IIIIII", 0x32, 24, 1, (major << 16) | (minor << 8), 0, 0)
        return (
            struct.pack("<IIiIIIII", 0xFEEDFACF, MACH_O_CPU[cpu], 0, 2, 1, len(command), 0, 0)
            + command
        )
    kinds = [1, 3] if interpreter else [1]
    header = (
        b"\x7fELF\x02\x01"
        + bytes(10)
        + struct.pack(
            "<HHIQQQIHHHHHH", 2, ELF_MACHINE[cpu], 1, 0, 64, 0, 0, 64, 56, len(kinds), 0, 0, 0
        )
    )
    return header + b"".join(struct.pack("<II", kind, 0) + bytes(48) for kind in kinds)


# A wheel's platform tag of macOS, and one of Linux, with the processor it names.
MACOS_TAG = re.compile(r"macosx_(?P<major>\d+)_(?P<minor>\d+)_(?P<arch>.+)")
LINUX_TAG = re.compile(r"(?:many|musl)linux(?:_\d+_\d+|\d+)_(?P<arch>.+)")


def unmet(platform: Platform, binary: bytes) -> str | None:
    """What keeps the program `binary` from a machine that its target and its
    wheel's tags promise it to, or None where nothing does: it is no binary
    of the target's system, or ends before its header does; it is for another
    processor; it loads a C library; or a tag is one that it does not meet
    (`tag_unmet`)."""
    target = platform["target"]
    wanted = target.split("-", maxsplit=1)[0]
    oldest, static = None, True
    try:
        if target.endswith("-apple-darwin"):
            cpu, oldest = macos_binary(binary)
        else:
            cpu, static = linux_binary(binary)
    except ValueError as wrong:
        return str(wrong)
    except struct.error:
        return "the program is cut short: its header names more than the file holds"
    if cpu != wanted:
        return f"the program is for `{cpu}`, and `{target}` is for `{wanted}`"
    if not static:
        return "the program loads a C library, and its tags promise that it runs with any"
    unmet_tags = (tag_unmet(tag, target, cpu, oldest) for tag in platform["wheel"])
    return next((said for said in unmet_tags if said), None)


def tag_unmet(tag: str, target: str, cpu: str, oldest: tuple[int, int] | None) -> str | None:
    """What keeps a binary of `target`, for the processor `cpu`, from a
    machine that the wheel tag `tag` promises it to, or None: the tag is of
    another system, or of another processor, or promises an older macOS than
    `oldest`, the oldest that a macOS binary states."""
    found = (LINUX_TAG if oldest is None else MACOS_TAG).fullmatch(tag)
    if found is None:
        system = "Linux" if oldest is None else "macOS"
        return f"the tag `{tag}` is not one of {system}, which `{target}` is built for"
    if TAG_ARCHES.get(found["arch"]) != cpu:
        return f"the tag `{tag}` is for `{found['arch']}`, and the program is for `{cpu}`"
    if oldest is not None and oldest > (int(found["major"]), int(found["minor"])):
        return (
            f"the program needs macOS {oldest[0]}.{oldest[1]}, "
            f"and the tag `{tag}` promises {found['major']}.{found['minor']}"
        )
    return None
