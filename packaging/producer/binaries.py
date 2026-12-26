# SPDX-License-Identifier: Apache-2.0
"""What a platform's binary says of itself, held to its target and its wheel's tags.

A binary is read, never run: its header and what the header points at say the
system and the processor that it is for, that it is a program and where it
starts, that the file holds every part that is loaded, the oldest macOS that it
states, and whether it asks for a C library. Nothing read here says that it runs.
"""

import re
import struct
from collections.abc import Iterator

from producer.release import Platform

# How a 64-bit Mach-O file opens, the file type of a program, and the load
# commands read here: a segment, the place to start at, and the two that state
# the oldest system, of which the newer one names the system as well.
MACH_O_64 = 0xFEEDFACF
MH_EXECUTE = 2
LC_SEGMENT_64 = 0x19
LC_MAIN = 0x80000028
LC_BUILD_VERSION = 0x32
LC_VERSION_MIN_MACOSX = 0x24
PLATFORM_MACOS = 1
# The bytes of a load command's own first two fields: its kind and its size.
COMMAND_HEAD = 8
# The older commands by which a binary states that it is for another system of Apple's.
LC_VERSION_MIN_OTHER = (0x25, 0x2F, 0x30)

# An ELF's types of a program, linked at a fixed address or at any; the systems
# that a Linux program names; and the kinds of segment read here.
ELF_PROGRAMS = (2, 3)
ELF_SYSTEMS = (0, 3)
PT_LOAD = 1
PT_INTERP = 3
# The bit by which a segment says that it is run, in an ELF and in a Mach-O.
PF_X = 1
VM_PROT_EXECUTE = 4

# The processor each Rust target names first, as a Mach-O's `cputype` and an
# ELF's `e_machine` give it.
MACH_O_CPUS = {0x01000007: "x86_64", 0x0100000C: "aarch64"}
ELF_MACHINES = {0x3E: "x86_64", 0xB7: "aarch64"}

CUT_SHORT = "the program is cut short: a segment that it loads ends past the file's end"


def load_commands(binary: bytes, count: int) -> Iterator[tuple[int, int]]:
    """Each of the `count` load commands that a Mach-O file's header says it
    holds: its kind, and its place in the file. A `ValueError` says that one
    is smaller than its own first two fields, so that the next would stand
    where it does. `struct.error` is raised where the file ends first."""
    offset = 32
    for _ in range(count):
        command, size = struct.unpack_from("<II", binary, offset)
        if size < COMMAND_HEAD:
            why = (
                f"the program holds a load command whose stated size is {size}, "
                f"and one is {COMMAND_HEAD} bytes or more: its own first two fields"
            )
            raise ValueError(why)
        yield command, offset
        offset += size


def macos_binary(binary: bytes) -> tuple[str, tuple[int, int]]:  # noqa: C901 -- a branch for each load command read
    """A 64-bit Mach-O program's processor, and the oldest macOS it runs on, as
    major and minor: `minos` of its `LC_BUILD_VERSION`, or `version` of the
    older `LC_VERSION_MIN_MACOSX`, which the linker writes below 10.14. A
    `ValueError` says what is wrong with a file that is no such program: it is
    no Mach-O file, or no program, or built for another system of Apple's; a
    load command of it is none (`load_commands`); a segment of it ends past
    the file's end; no `LC_MAIN` names a place to start at in a
    segment that is run; or it states no oldest macOS. `struct.error` is
    raised by one that ends before its load commands do, as one does that
    says more commands than it holds."""
    if binary[:4] != struct.pack("<I", MACH_O_64):
        why = "the program is not a 64-bit Mach-O file"
        raise ValueError(why)
    _, cputype, _, kind, commands = struct.unpack_from("<IIiII", binary)
    if kind != MH_EXECUTE:
        why = f"the program is a Mach-O file that is no program: its file type is {kind}"
        raise ValueError(why)
    oldest, start = None, None
    segments: list[tuple[int, int, int]] = []
    for command, offset in load_commands(binary, commands):
        if command == LC_SEGMENT_64:
            held_from, held, _, protection = struct.unpack_from("<QQii", binary, offset + 40)
            segments.append((held_from, held, protection))
        elif command == LC_MAIN:
            start = struct.unpack_from("<Q", binary, offset + 8)[0]
        elif command == LC_BUILD_VERSION:
            system, oldest = struct.unpack_from("<II", binary, offset + 8)
            if system != PLATFORM_MACOS:
                why = (
                    "the program is built for another system of Apple's than macOS: "
                    f"its platform is {system}"
                )
                raise ValueError(why)
        elif command == LC_VERSION_MIN_MACOSX:
            oldest = struct.unpack_from("<I", binary, offset + 8)[0]
        elif command in LC_VERSION_MIN_OTHER:
            why = (
                "the program is built for another system of Apple's than macOS: "
                f"it holds the load command {command:#x}"
            )
            raise ValueError(why)
    if any(held_from + held > len(binary) for held_from, held, _ in segments):
        raise ValueError(CUT_SHORT)
    if start is None or not any(
        protection & VM_PROT_EXECUTE and held_from <= start < held_from + held
        for held_from, held, protection in segments
    ):
        why = "the program starts nowhere: no `LC_MAIN` names a place in a segment that is run"
        raise ValueError(why)
    if oldest is None:
        why = "the program states the oldest macOS it runs on in no load command read here"
        raise ValueError(why)
    return MACH_O_CPUS.get(cputype, hex(cputype)), (oldest >> 16, (oldest >> 8) & 0xFF)


def linux_binary(binary: bytes) -> tuple[str, bool]:
    """A 64-bit little-endian ELF program's processor, and whether it asks for
    no program interpreter, so that it loads no C library of the machine. A
    `ValueError` says what is wrong with a file that is no such program: it is
    no such ELF file, or one of another system than Linux, or no program; a
    segment that it loads, or its table of sections or of segments, ends past
    the file's end;
    or its `e_entry` lies in no loaded segment that is run. `struct.error` is
    raised by one that ends before its header does."""
    if binary[:6] != b"\x7fELF\x02\x01":
        why = "the program is not a 64-bit little-endian ELF file"
        raise ValueError(why)
    system, kind, machine = struct.unpack_from("<B8xHH", binary, 7)
    if system not in ELF_SYSTEMS:
        why = f"the program is an ELF file of another system than Linux: its `EI_OSABI` is {system}"
        raise ValueError(why)
    if kind not in ELF_PROGRAMS:
        why = f"the program is an ELF file that is no program: its `e_type` is {kind}"
        raise ValueError(why)
    start, table, sections = struct.unpack_from("<QQQ", binary, 0x18)
    size, count, row, rows = struct.unpack_from("<HHHH", binary, 0x36)
    if sections + row * rows > len(binary):
        why = "the program is cut short: its table of sections ends past the file's end"
        raise ValueError(why)
    if table + size * count > len(binary):
        why = "the program is cut short: its table of segments ends past the file's end"
        raise ValueError(why)
    # A segment's kind, flags, place in the file, address, size in the file and size loaded.
    segments = [
        struct.unpack_from("<IIQQ8xQQ", binary, table + index * size) for index in range(count)
    ]
    loaded = [segment[1:] for segment in segments if segment[0] == PT_LOAD]
    if any(held_from + held > len(binary) for _, held_from, _, held, _ in loaded):
        raise ValueError(CUT_SHORT)
    if not any(
        flags & PF_X and address <= start < address + space
        for flags, _, address, _, space in loaded
    ):
        why = "the program starts nowhere: its `e_entry` lies in no loaded segment that is run"
        raise ValueError(why)
    interpreter = any(segment[0] == PT_INTERP for segment in segments)
    return ELF_MACHINES.get(machine, hex(machine)), not interpreter


# The processor a wheel tag's architecture names, as the binary's header
# gives it.
TAG_ARCHES = {"x86_64": "x86_64", "aarch64": "aarch64", "arm64": "aarch64"}

# The oldest macOS a Rust target's binary states by default, for the
# stand-ins of the producer's cases; a real binary is read for its own.
RUST_MACOS = {"x86_64-apple-darwin": (10, 12), "aarch64-apple-darwin": (11, 0)}
MACH_O_CPU = {"x86_64": 0x01000007, "aarch64": 0x0100000C}
ELF_MACHINE = {"x86_64": 0x3E, "aarch64": 0xB7}
# Where a stand-in ELF is loaded, and how far into itself a stand-in starts.
ELF_BASE = 0x400000
START = 64


def mach_o(
    cpu: str, commands: list[bytes], *, kind: int = MH_EXECUTE, count: int | None = None
) -> bytes:
    """A Mach-O file of `kind` for `cpu` that holds its header and the load
    commands `commands`, and nothing else. With `count`, its header says that
    it holds that many commands."""
    size = sum(len(command) for command in commands)
    said = len(commands) if count is None else count
    header = struct.pack("<IIiIIIII", MACH_O_64, MACH_O_CPU[cpu], 0, kind, said, size, 0, 0)
    return header + b"".join(commands)


def mach_o_segment(held: int, protection: int = VM_PROT_EXECUTE | 1) -> bytes:
    """The load command of a segment that is the file's first `held` bytes."""
    return struct.pack(
        "<II16sQQQQiiII",
        LC_SEGMENT_64,
        72,
        b"__TEXT",
        0,
        held,
        0,
        held,
        protection,
        protection,
        0,
        0,
    )


def mach_o_version(oldest: tuple[int, int], system: int = PLATFORM_MACOS) -> bytes:
    """The load command that states the system, and the oldest one that the program runs on."""
    return struct.pack(
        "<IIIIII", LC_BUILD_VERSION, 24, system, (oldest[0] << 16) | (oldest[1] << 8), 0, 0
    )


def mach_o_main(start: int = START) -> bytes:
    """The load command that names the place in the file where the program starts."""
    return struct.pack("<IIQQ", LC_MAIN, 24, start, 0)


def elf(  # noqa: PLR0913 -- a keyword for each field of the header that a case plants a fault in
    cpu: str,
    segments: list[bytes],
    *,
    kind: int = 2,
    system: int = 0,
    start: int = ELF_BASE + START,
    sections: int = 0,
) -> bytes:
    """An ELF file of `kind` for `cpu` and `system` that holds its header and
    the table of `segments`, and nothing else. With `sections`, its header
    names a table of one section at that place in the file."""
    header = struct.pack(
        "<HHIQQQIHHHHHH",
        *(kind, ELF_MACHINE[cpu], 1, start, 64, sections, 0, 64, 56, len(segments)),
        *(64, 1 if sections else 0, 0),
    )
    return b"\x7fELF\x02\x01\x01" + bytes([system]) + bytes(8) + header + b"".join(segments)


def elf_segment(held: int, kind: int = PT_LOAD, flags: int = PF_X | 4) -> bytes:
    """A row of an ELF's table: a segment of `kind` that is the file's first
    `held` bytes, loaded at `ELF_BASE`."""
    return struct.pack("<IIQQQQQQ", kind, flags, 0, ELF_BASE, ELF_BASE, held, held, 0x1000)


# What a stand-in holds: a Mach-O's header and three load commands, and an
# ELF's header and one row for each segment.
MACH_O_SIZE = 32 + 72 + 24 + 24
ELF_SIZE = 64 + 56


def stand_in_binary(
    target: str, macos: tuple[int, int] | None = None, *, interpreter: bool = False
) -> bytes:
    """A program's header as the build of `target` writes it, and nothing
    else: a Mach-O with one segment that is run, the place to start at, and
    `LC_BUILD_VERSION` stating `macos` (Rust's default for the target when
    None); or a static ELF of one loaded segment (with `PT_INTERP` when
    `interpreter`)."""
    cpu = target.split("-", maxsplit=1)[0]
    if target.endswith("-apple-darwin"):
        version = mach_o_version(macos or RUST_MACOS[target])
        return mach_o(cpu, [mach_o_segment(MACH_O_SIZE), version, mach_o_main()])
    if interpreter:
        return elf(cpu, [elf_segment(ELF_SIZE + 56), elf_segment(0, PT_INTERP)])
    return elf(cpu, [elf_segment(ELF_SIZE)])


# A wheel's platform tag of macOS, and one of Linux, with the processor it names.
MACOS_TAG = re.compile(r"macosx_(?P<major>\d+)_(?P<minor>\d+)_(?P<arch>.+)")
LINUX_TAG = re.compile(r"(?:many|musl)linux(?:_\d+_\d+|\d+)_(?P<arch>.+)")


def unmet(platform: Platform, binary: bytes) -> str | None:
    """What keeps the program `binary` from a machine that its target and its
    wheel's tags promise it to, as far as the file says, or None where nothing
    does: it is no program of the target's system (`macos_binary`,
    `linux_binary`), or ends before its header does; it is for another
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
    return next((said for said in unmet_tags if said is not None), None)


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
