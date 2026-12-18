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


def write_zip(path: Path, files: list[Entry]) -> Path:
    """A zip of `files`, each with its mode as it is given and a fixed time."""
    path.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_DEFLATED) as zip_file:
        for entry, data, mode in files:
            item = zipfile.ZipInfo(entry, date_time=EPOCH)
            item.external_attr = mode << 16
            item.compress_type = zipfile.ZIP_DEFLATED
            zip_file.writestr(item, data)
    return path
