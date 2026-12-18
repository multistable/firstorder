# SPDX-License-Identifier: Apache-2.0
"""A wheel's zip, held to the one layout that every reader takes alike.

A zip says what it holds twice: in a header before each entry, and in the
directory at its end. One installer reads the directory and another the
headers, so a zip that says two things is two wheels. Here the two agree, and
no byte of the file is outside what they name.
"""

import io
import struct
import zipfile
import zlib

# The record that closes a zip, and the header that stands before each entry.
END = struct.Struct("<4s4H2LH")
LOCAL = struct.Struct("<4s5H3L2H")
END_OPENS = b"PK\x05\x06"
LOCAL_OPENS = b"PK\x03\x04"
# The one flag that an entry may carry: that its name is UTF-8.
UTF_8 = 0x800
METHODS = (zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED)


def end_problems(raw: bytes) -> list[str]:
    """What is wrong with the end of the zip `raw`: its last bytes are the
    closing record, which says no comment and that the zip is whole in this
    one file, and the directory ends where that record starts and stands
    where the record says."""
    opens, disk, first, _, _, size, start, comment = END.unpack(raw[-END.size :])
    if opens != END_OPENS or comment:
        return ["bytes follow the record that closes its zip, or the zip carries a comment"]
    if disk or first:
        return ["the record that closes its zip says that the zip is one part of several"]
    if start + size + END.size != len(raw):
        return ["its directory is not where the zip's closing record says: bytes stand before it"]
    return []


def layout_problems(raw: bytes, entries: list[zipfile.ZipInfo]) -> list[str]:
    """What keeps the zip `raw`, whose directory names `entries`, from the one
    layout: the entries one after another from the file's first byte, each
    stored or deflated, and said alike by its own header and by the directory;
    then the directory; then the closing record, with no comment and nothing
    after it (`end_problems`). The first thing wrong is the one named."""
    problems = end_problems(raw)
    if problems:
        return problems
    start = END.unpack(raw[-END.size :])[6]
    at = 0
    for entry in sorted(entries, key=lambda entry: entry.header_offset):
        name = entry.filename
        if entry.header_offset != at:
            gap = entry.header_offset - at
            return [f"{gap} bytes stand before `{name}` that its directory does not name"]
        opens, _, flags, method, _, _, crc, packed, size, name_size, extra_size = LOCAL.unpack_from(
            raw, at
        )
        said = (flags, method, crc, packed, size)
        if opens != LOCAL_OPENS or said != (
            entry.flag_bits,
            entry.compress_type,
            entry.CRC,
            entry.compress_size,
            entry.file_size,
        ):
            return [f"`{name}` is said one way by its own header and another by the directory"]
        if method not in METHODS or flags & ~UTF_8:
            return [
                f"`{name}` is packed by method {method} with the flags {flags:#x}, "
                "and a wheel's entry is stored or deflated, and flagged for nothing but its name"
            ]
        at += LOCAL.size + name_size + extra_size + packed
    if at != start:
        return [f"{start - at} bytes stand before its directory that the directory does not name"]
    return []


def read_zip(raw: bytes) -> tuple[list[zipfile.ZipInfo], dict[str, bytes], list[str]]:
    """The entries of the zip `raw` as its directory names them, and the bytes
    of each by its name; or, with neither, what keeps it from being read: it is
    no zip, it is not laid out as `layout_problems` holds, or an entry's bytes
    do not unpack, or are not those that the directory sums."""
    try:
        with zipfile.ZipFile(io.BytesIO(raw)) as zip_file:
            entries = zip_file.infolist()
            problems = layout_problems(raw, entries)
            if problems:
                return [], {}, problems
            return entries, {entry.filename: zip_file.read(entry) for entry in entries}, []
    except (zipfile.BadZipFile, zlib.error) as wrong:
        return [], {}, [f"it is no zip that is read here: {wrong}"]
