# SPDX-License-Identifier: Apache-2.0
"""A file written with its mode, and a zip written with one fixed time for every entry."""

import zipfile
from pathlib import Path

from producer.release import EPOCH

# A file of a zip: its name there, its bytes, and its mode as Unix gives it, with the
# kind of file where the zip is to state one (0o100755 is a regular file's).
Entry = tuple[str, bytes, int]


def write_bytes(path: Path, data: bytes, mode: int = 0o644) -> None:
    """Writes `data` to `path`, with the folders that it needs and with `mode`."""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)
    path.chmod(mode)


def write_zip(
    path: Path,
    files: list[Entry],
    *,
    packed: int = zipfile.ZIP_DEFLATED,
    comment: bytes = b"",
    before: bytes = b"",
) -> Path:
    """A zip of `files`, each with its mode as it is given and a fixed time,
    as the producer's cases write one. Each entry is packed by the method
    `packed`; the zip carries `comment`; and `before` stands in the file ahead
    of the first entry, with every place in the zip counted from the file's
    first byte."""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(before)
    with zipfile.ZipFile(path, "a", compression=packed) as zip_file:
        zip_file.comment = comment
        for entry, data, mode in files:
            item = zipfile.ZipInfo(entry, date_time=EPOCH)
            item.external_attr = mode << 16
            item.compress_type = packed
            zip_file.writestr(item, data)
    return path
