# SPDX-License-Identifier: Apache-2.0
"""The cases of a wheel's zip, held to the one layout that every reader takes alike."""

import tempfile
import zipfile
from pathlib import Path

from producer.binaries import stand_in_binary
from producer.files import write_bytes, write_zip
from producer.outcomes import Cases, only
from producer.planted import ill_laid, laid_out, places, recorded, stand_in_notices
from producer.release import Release
from producer.wheels import wheel_problems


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
        planted = [
            *ill_laid(good),
            ("whose entries are packed by LZMA", lzma.read_bytes(), "is packed by method 14"),
            (
                "whose entries are packed by bzip2",
                bzip2.read_bytes(),
                "is packed by method 12 with the flags 0x0",
            ),
            ("whose zip carries a comment", said.read_bytes(), "or the zip carries a comment"),
            (
                "that bytes stand before, with every place in it counted from them",
                moved.read_bytes(),
                f"4 bytes stand before `{places(release)[0]}` that its directory does not name",
            ),
        ]
        for index, (what, raw, words) in enumerate(planted):
            path = Path(folder) / str(index) / name
            write_bytes(path, raw)
            found = wheel_problems(path, release, platform, notices)
            results.append((f"a wheel {what} is refused", only(found, words)))
    return results
