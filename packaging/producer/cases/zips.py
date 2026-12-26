# SPDX-License-Identifier: Apache-2.0
"""The cases of a wheel's zip, held to the one layout that a wheel's writer writes."""

import tempfile
import tracemalloc
import zipfile
from pathlib import Path

from producer.binaries import stand_in_binary
from producer.cases.outcomes import Cases, only
from producer.cases.planted import laid_out, recorded, stand_in_notices
from producer.cases.planted_zips import ill_laid, restated
from producer.files import write_bytes, write_zip
from producer.release import Release
from producer.wheels import places, wheel_problems
from producer.zips import read_zip

# What an entry of the case below unpacks to, and the most that may be held
# while it is refused.
UNPACKED = 16 << 20
HELD = 1 << 20


def zip_cases(release: Release) -> Cases:
    """The cases of a wheel that holds what the list gives, in a zip that one
    reader takes for another wheel than the next reader does."""
    platform = release.platforms[0]
    notices = stand_in_notices(release)
    program = stand_in_binary(platform["target"])
    entries = recorded(release, laid_out(release, platform, program, notices))
    name = release.wheel_name(platform)
    results: Cases = []
    with tempfile.TemporaryDirectory() as folder:
        good = write_zip(Path(folder) / "good" / name, entries).read_bytes()
        lzma = write_zip(Path(folder) / "lzma" / name, entries, packed=zipfile.ZIP_LZMA)
        bzip2 = write_zip(Path(folder) / "bzip2" / name, entries, packed=zipfile.ZIP_BZIP2)
        said = write_zip(Path(folder) / "said" / name, entries, comment=b"more")
        moved = write_zip(Path(folder) / "moved" / name, entries, before=b"\0\0\0\0")
        stored = write_zip(Path(folder) / "stored" / name, entries, packed=zipfile.ZIP_STORED)
        results.append(
            (
                (
                    "a wheel whose entries are stored, each as many bytes as it is, holds what the "
                    "list gives"
                ),
                wheel_problems(stored, release, platform, notices, program) == [],
            )
        )
        planted = [
            *ill_laid(good),
            ("whose entries are packed by LZMA", lzma.read_bytes(), "for a reader at 63, in"),
            ("whose entries are packed by bzip2", bzip2.read_bytes(), "for a reader at 46, in"),
            ("whose zip carries a comment", said.read_bytes(), "or the zip carries a comment"),
            (
                "whose first entry is stored, and said to be a byte more than is stored",
                restated(stored.read_bytes(), 22, (len(program) + 1).to_bytes(4, "little")),
                "are not the whole entry and nothing more",
            ),
            (
                "that bytes stand before, with every place in it counted from them",
                moved.read_bytes(),
                (
                    f"4 bytes stand before `{places(release).program}` that its directory does "
                    "not name"
                ),
            ),
        ]
        for index, (what, raw, words) in enumerate(planted):
            path = Path(folder) / str(index) / name
            write_bytes(path, raw)
            found = wheel_problems(path, release, platform, notices)
            results.append((f"a wheel {what} is refused", only(found, words)))
        large = write_zip(Path(folder) / "large.zip", [("large", bytes(UNPACKED), 0o644)])
        said = restated(large.read_bytes(), 22, (10).to_bytes(4, "little"))
    tracemalloc.start()
    _, _, found = read_zip(said)
    _, most = tracemalloc.get_traced_memory()
    tracemalloc.stop()
    results.append(
        (
            (
                "a zip whose entry says 10 bytes and unpacks to 16 MiB is refused with less than "
                "1 MiB held: it is not unpacked past what the entry says"
            ),
            only(found, "are not the whole entry and nothing more") and most < HELD,
        )
    )
    return results
