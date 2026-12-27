# SPDX-License-Identifier: Apache-2.0
"""The cases of a program held to its target and to its wheel's tags."""

import struct
import tempfile
from pathlib import Path

from producer.binaries import (
    ELF_BASE,
    ELF_SIZE,
    MACH_O_SIZE,
    RUST_MACOS,
    elf,
    elf_segment,
    mach_o,
    mach_o_main,
    mach_o_segment,
    mach_o_version,
    stand_in_binary,
    unmet,
)
from producer.cases.outcomes import Cases, only
from producer.cases.planted import (
    laid_out,
    of_system,
    other_processor,
    recorded,
    stand_in_notices,
)
from producer.files import write_zip
from producer.release import Platform, Release
from producer.wheels import wheel_problems

# The kind of an ELF's segment that holds a note and is not loaded, and the
# older load command by which a Mach-O states that it is for iOS, at a version.
NOTE = 4
FOR_IOS = struct.pack("<IIII", 0x25, 16, 11 << 16, 0)
# A load command of a kind that the reader passes over, and of the smallest
# size that one has: its own two fields, and nothing more.
SMALLEST = struct.pack("<II", 0x7F, 8)

Unfit = list[tuple[str, bytes, str]]
"""Each file that is no program of its platform: what it is, its bytes, and
what it is refused for."""


def unfit_for_linux(target: str) -> Unfit:
    """Each file that a Linux wheel of `target` may not hold as its program."""
    cpu = target.split("-", maxsplit=1)[0]
    whole = [elf_segment(ELF_SIZE)]
    return [
        (
            "a Mach-O program",
            stand_in_binary("aarch64-apple-darwin"),
            "is not a 64-bit little-endian ELF file",
        ),
        ("an empty file as its program", b"", "is not a 64-bit little-endian ELF file"),
        (
            "a program that loads a C library",
            stand_in_binary(target, interpreter=True),
            "loads a C library",
        ),
        (
            "a program for the other processor",
            stand_in_binary(other_processor(target)),
            f"`{target}` is for `{cpu}`",
        ),
        ("an ELF object file", elf(cpu, whole, kind=1), "is no program: its `e_type` is 1"),
        (
            "an ELF program of another system",
            elf(cpu, whole, system=9),
            "of another system than Linux: its `EI_OSABI` is 9",
        ),
        (
            "an ELF program cut off after its header",
            elf(cpu, [elf_segment(4096)]),
            "a segment that it loads ends past the file's end",
        ),
        (
            "an ELF program cut off before its table of sections",
            elf(cpu, whole, sections=4096),
            "its table of sections ends past the file's end",
        ),
        (
            "an ELF program cut off before its table of segments",
            stand_in_binary(target)[:64],
            "its table of segments ends past the file's end",
        ),
        (
            "an ELF program of seven bytes",
            stand_in_binary(target)[:7],
            "its header names more than the file holds",
        ),
        (
            "an ELF program that starts at no place",
            elf(cpu, whole, start=0),
            "its `e_entry` lies in no loaded segment that is run",
        ),
        (
            "an ELF program that starts in a segment that is not run",
            elf(cpu, [elf_segment(ELF_SIZE, flags=4)]),
            "its `e_entry` lies in no loaded segment that is run",
        ),
        (
            "an ELF program that loads no segment",
            elf(cpu, [elf_segment(ELF_SIZE, NOTE)], start=ELF_BASE),
            "its `e_entry` lies in no loaded segment that is run",
        ),
    ]


def unfit_for_macos(target: str) -> Unfit:
    """Each file that a macOS wheel of `target` may not hold as its program."""
    cpu = target.split("-", maxsplit=1)[0]
    whole, oldest, main = (
        mach_o_segment(MACH_O_SIZE),
        mach_o_version(RUST_MACOS[target]),
        mach_o_main(),
    )
    less = mach_o_segment(MACH_O_SIZE - len(main))
    return [
        ("an ELF program", stand_in_binary(f"{cpu}-unknown-linux-musl"), "is not a 64-bit Mach-O"),
        (
            "a macOS program for the other processor",
            stand_in_binary(other_processor(target)),
            f"and `{target}` is for",
        ),
        (
            "a macOS program that needs a newer macOS than its wheel's tag promises",
            stand_in_binary(target, (99, 0)),
            "the program needs macOS 99.0, and the tag",
        ),
        (
            "a macOS program that needs a later minor of macOS than its wheel's tag promises",
            stand_in_binary(target, (RUST_MACOS[target][0], RUST_MACOS[target][1] + 5)),
            f"the program needs macOS {RUST_MACOS[target][0]}.{RUST_MACOS[target][1] + 5}, and",
        ),
        (
            "a Mach-O object file",
            mach_o(cpu, [whole, oldest, main], kind=1),
            "is no program: its file type is 1",
        ),
        (
            "a Mach-O program built for another system of Apple's",
            mach_o(cpu, [whole, mach_o_version(RUST_MACOS[target], system=2), main]),
            "another system of Apple's than macOS: its platform is 2",
        ),
        (
            "a Mach-O program that states another system of Apple's by the older command",
            mach_o(cpu, [mach_o_segment(MACH_O_SIZE + len(FOR_IOS)), oldest, FOR_IOS, main]),
            "it holds the load command 0x25",
        ),
        (
            "a Mach-O program that states no oldest macOS",
            mach_o(cpu, [less, main]),
            "in no load command",
        ),
        (
            "a Mach-O program cut off after its load commands",
            mach_o(cpu, [mach_o_segment(4096), oldest, main]),
            "a segment that it loads ends past the file's end",
        ),
        (
            "a Mach-O program cut off in its load commands",
            stand_in_binary(target)[:36],
            "its header names more than the file holds",
        ),
        (
            "a Mach-O program that says 4294967295 load commands, the first of no size",
            mach_o(cpu, [struct.pack("<II", 1, 0)], count=0xFFFFFFFF),
            "holds a load command whose stated size is 0, and",
        ),
        *(
            (
                (
                    f"a Mach-O program whose first load command states a size of {size}, less "
                    "than its own two fields take"
                ),
                mach_o(cpu, [struct.pack("<II", 1, size), whole, oldest, main]),
                f"holds a load command whose stated size is {size}, and",
            )
            for size in (1, 7)
        ),
        (
            "a Mach-O program that names no place to start at",
            mach_o(cpu, [less, oldest]),
            "no `LC_MAIN` names a place in a segment that is run",
        ),
        (
            "a Mach-O program that starts past its segment",
            mach_o(cpu, [whole, oldest, mach_o_main(MACH_O_SIZE)]),
            "no `LC_MAIN` names a place in a segment that is run",
        ),
        (
            "a Mach-O program that starts in a segment that is not run",
            mach_o(cpu, [mach_o_segment(MACH_O_SIZE, 1), oldest, main]),
            "no `LC_MAIN` names a place in a segment that is run",
        ),
    ]


def program_cases(release: Release) -> Cases:
    """The cases of a wheel that is whole but for its program, which is no
    program of the platform that the wheel is named for."""
    notices = stand_in_notices(release)
    planted = [
        (platform, what, program, words)
        for platform, unfit in (
            (of_system(release, "-linux-"), unfit_for_linux),
            (of_system(release, "-apple-"), unfit_for_macos),
        )
        for what, program, words in unfit(platform["target"])
    ]
    results: Cases = []
    with tempfile.TemporaryDirectory() as folder:
        for index, (platform, what, program, words) in enumerate(planted):
            entries = recorded(release, laid_out(release, platform, program, notices))
            path = write_zip(Path(folder) / str(index) / release.wheel_name(platform), entries)
            found = wheel_problems(path, release, platform, notices)
            results.append((f"a wheel that holds {what} is refused", only(found, words)))
    return results


def binary_cases(release: Release) -> Cases:
    """The cases of a binary held to its wheel's tags."""
    mac, linux = of_system(release, "-apple-"), of_system(release, "-linux-")
    on_mac, on_linux = stand_in_binary(mac["target"]), stand_in_binary(linux["target"])
    arch = linux["target"].split("-", maxsplit=1)[0]
    lie = "x86_64" if arch == "aarch64" else "aarch64"
    lying: Platform = {**linux, "wheel": [tag.replace(arch, lie) for tag in linux["wheel"]]}
    refused: list[tuple[str, Platform, bytes, str]] = [
        (
            "a wheel tagged for another processor than its binary's",
            lying,
            on_linux,
            f"is for `{lie}`, and the program is for `{arch}`",
        ),
        (
            "a macOS target's wheel tagged for Linux",
            {**mac, "wheel": linux["wheel"]},
            on_mac,
            "is not one of macOS",
        ),
        (
            "a Linux target's wheel tagged for macOS",
            {**linux, "wheel": mac["wheel"]},
            on_linux,
            "is not one of Linux",
        ),
    ]
    results: Cases = [
        (
            "every platform of `release.toml` meets a stand-in binary of its target",
            all(unmet(p, stand_in_binary(p["target"])) is None for p in release.platforms),
        ),
        (
            "a macOS program that runs on an older macOS than its wheel's tag promises is held",
            unmet(mac, stand_in_binary(mac["target"], (10, 12))) is None,
        ),
        (
            (
                "a macOS program with a load command of 8 bytes, its own two fields and nothing "
                "more, is held"
            ),
            unmet(
                mac,
                mach_o(
                    mac["target"].split("-", maxsplit=1)[0],
                    [
                        mach_o_segment(MACH_O_SIZE + len(SMALLEST)),
                        SMALLEST,
                        mach_o_version(RUST_MACOS[mac["target"]]),
                        mach_o_main(),
                    ],
                ),
            )
            is None,
        ),
    ]
    results.extend(
        (f"{what} is refused", words in (unmet(platform, binary) or ""))
        for what, platform, binary, words in refused
    )
    return results
