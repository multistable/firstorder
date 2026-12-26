# SPDX-License-Identifier: Apache-2.0
"""A wheel's zip, held to the one layout that a wheel's writer writes.

A zip says what it holds twice: in a header before each entry, and in the
directory at its end. One installer reads the directory and another the
headers, one counts the directory's rows and another reads them to its end, so
a zip that says two things is two wheels. Here the two agree, the directory is
its entries' rows and nothing more, each entry's packed bytes are the whole
entry, and no byte of the file is outside what they name.
"""

import io
import struct
import zipfile
import zlib

# The record that closes a zip, the header that stands before each entry, and
# a row of the directory.
END = struct.Struct("<4s4H2LH")
LOCAL = struct.Struct("<4s5H3L2H")
ROW = struct.Struct("<4s6H3L5H2L")
END_OPENS = b"PK\x05\x06"
LOCAL_OPENS = b"PK\x03\x04"
# The one flag that an entry may carry: that its name is UTF-8.
UTF_8 = 0x800
METHODS = (zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED)
# The system that a wheel's entry is made on, by which a reader takes its mode,
# and the version of the zip's form that its writer writes and its reader needs.
UNIX = 3
FORM = 20

Row = tuple[tuple[int, ...], bytes]
"""A row of a zip's directory: its fields after the four bytes that open it,
and the name that follows them."""


def end_problems(raw: bytes, held: int) -> list[str]:
    """What is wrong with the end of the zip `raw`, whose directory is read
    as `held` entries: its last bytes are the closing record, which says no
    comment and that the zip is whole in this one file; the directory ends
    where that record starts and stands where the record says; and the record
    counts the entries that the directory holds, in this part and in all."""
    opens, disk, first, here, count, size, start, comment = END.unpack(raw[-END.size :])
    if opens != END_OPENS or comment:
        return ["bytes follow the record that closes its zip, or the zip carries a comment"]
    if disk or first:
        return ["the record that closes its zip says that the zip is one part of several"]
    if start + size + END.size != len(raw):
        return ["its directory is not where the zip's closing record says: bytes stand before it"]
    if here != held or count != held:
        return [
            (
                f"the record that closes its zip counts its entries as {here} in this part and "
                f"{count} in all, and its directory holds {held}"
            )
        ]
    return []


def row_problem(row: Row, name: str) -> str | None:
    """What is wrong with the row `row` of a directory, which is read as the
    entry `name`, or None. It carries the entry's name and neither an extra
    field nor a comment. The name is the bytes that it is read as, which a
    name with a NUL, or one that is not UTF-8, is not. And it says what a
    wheel's writer says of every entry: made on Unix in version 2.0 of the
    zip's form, for a reader of that version, in the zip's one part, with no
    attribute but its mode."""
    (made, needed, *_, extra_size, comment_size, disk, inner, outer, _offset), named = row
    if extra_size or comment_size:
        return (
            f"the row of `{name}` in its directory carries an extra field or a comment, "
            "and a wheel's carries its entry's name alone"
        )
    if named != name.encode():
        return (
            f"its directory names `{name}` by bytes that are not read back as that name, "
            f"{named!r}: a name is UTF-8, and holds no NUL"
        )
    if made != (UNIX << 8 | FORM) or needed != FORM or disk or inner or outer & 0xFFFF:
        return (
            f"its directory says that `{name}` was made at {made & 0xFF} on the system "
            f"{made >> 8}, for a reader at {needed}, in the part {disk}, with the attributes "
            f"{inner:#x} and {outer & 0xFFFF:#x}; and a wheel's entry is made at {FORM} on the "
            f"system {UNIX}, which is Unix, for a reader at {FORM}, in the part 0, with the "
            "attributes 0x0"
        )
    return None


def directory_problems(raw: bytes, entries: list[zipfile.ZipInfo]) -> tuple[list[Row], list[str]]:
    """The rows of the directory of the zip `raw`, one for each of `entries`
    in their order; or, with none, what keeps the directory from being those
    rows and nothing more: a row is not one (`row_problem`), or the rows do
    not end where the directory does. A row that the file ends in is read as
    if nothing but zeros followed."""
    size, start = END.unpack(raw[-END.size :])[5:7]
    rows: list[Row] = []
    at = start
    for entry in entries:
        fields = ROW.unpack(raw[at : at + ROW.size].ljust(ROW.size, b"\0"))[1:]
        row = (fields, raw[at + ROW.size : at + ROW.size + fields[9]])
        problem = row_problem(row, entry.filename)
        if problem is not None:
            return [], [problem]
        rows.append(row)
        at += ROW.size + len(row[1])
    if at != start + size:
        return [], [f"{start + size - at} bytes of its directory follow the rows of its entries"]
    return rows, []


def header_problem(raw: bytes, at: int, row: Row) -> str | None:
    """What is wrong with the header that stands at `at` in the zip `raw`,
    before the entry of the directory's row `row`, or None: it says the entry
    as the row does, field for field and its name byte for byte; the entry is
    stored or deflated, and flagged for nothing but its name; and no extra
    field follows the name."""
    fields, named = row
    name = named.decode()
    opens, *said, name_size, extra_size = LOCAL.unpack_from(raw, at)
    _, flags, method, *_ = said
    own_name = raw[at + LOCAL.size : at + LOCAL.size + name_size]
    if opens != LOCAL_OPENS or tuple(said) != fields[1:9] or own_name != named:
        return f"`{name}` is said one way by its own header and another by the directory"
    if method not in METHODS or flags & ~UTF_8:
        return (
            f"`{name}` is packed by method {method} with the flags {flags:#x}, "
            "and a wheel's entry is stored or deflated, and flagged for nothing but its name"
        )
    if extra_size:
        return (
            f"`{name}` carries an extra field of {extra_size} bytes ahead of its own, "
            "and a wheel's entry carries none"
        )
    return None


def whole(method: int, packed: bytes, size: int) -> bool:
    """Whether the bytes `packed` of an entry of `size` bytes are all of it
    and nothing more, so that a reader that stops where they end and one that
    stops where the entry does read the same: a stored entry's are as many as
    the entry is, and a deflated entry's are one stream, which ends with them
    and unpacks to as many. No more is unpacked than one byte past what the
    entry is said to hold, which is enough to refuse it by: a few packed
    bytes can say a great many. `zlib.error` is raised by bytes that do not
    unpack."""
    if method == zipfile.ZIP_STORED:
        return len(packed) == size
    unpacker = zlib.decompressobj(-zlib.MAX_WBITS)
    unpacked = unpacker.decompress(packed, size + 1)
    return unpacker.eof and not unpacker.unused_data and len(unpacked) == size


def entry_problems(raw: bytes, rows: list[Row]) -> list[str]:
    """What keeps the entries of the zip `raw`, which its directory names in
    `rows`, from standing one after another from the file's first byte up to
    the directory, each behind a header that says it as its row does
    (`header_problem`), and each all of its packed bytes (`whole`)."""
    start = END.unpack(raw[-END.size :])[6]
    at = 0
    for row in sorted(rows, key=lambda row: row[0][-1]):
        fields, named = row
        name, packed, offset = named.decode(), fields[7], fields[-1]
        if offset != at:
            return [f"{offset - at} bytes stand before `{name}` that its directory does not name"]
        problem = header_problem(raw, at, row)
        if problem is not None:
            return [problem]
        at += LOCAL.size + len(named) + packed
        if at > start:
            return [
                (
                    f"`{name}` is said to hold {packed} bytes, "
                    "and fewer stand between its header and the directory"
                )
            ]
        if not whole(fields[3], raw[at - packed : at], fields[8]):
            return [
                (
                    f"the packed bytes of `{name}` are not the whole entry and nothing more: a "
                    "deflated entry's are one stream that ends with them, and a stored entry's are "
                    "as many as the entry is"
                )
            ]
    if at != start:
        return [f"{start - at} bytes stand before its directory that the directory does not name"]
    return []


def layout_problems(raw: bytes, entries: list[zipfile.ZipInfo]) -> list[str]:
    """What keeps the zip `raw`, whose directory is read as `entries`, from
    the one layout: the entries one after another from the file's first byte
    (`entry_problems`); then the directory, which is its entries' rows
    (`directory_problems`); then the closing record, which counts them, with
    no comment and nothing after it (`end_problems`). The first thing wrong
    is the one named."""
    problems = end_problems(raw, len(entries))
    if problems:
        return problems
    rows, problems = directory_problems(raw, entries)
    return problems or entry_problems(raw, rows)


def read_zip(raw: bytes) -> tuple[list[zipfile.ZipInfo], dict[str, bytes], list[str]]:
    """The entries of the zip `raw` as its directory names them, and the bytes
    of each by its name; or, with neither, what keeps it from being read: it is
    no zip, or one that asks for a later reader than this one, or one that
    flags a name as UTF-8 which is not; it is not laid out as
    `layout_problems` holds; or an entry's bytes do not unpack, or are not
    those that the directory sums."""
    try:
        with zipfile.ZipFile(io.BytesIO(raw)) as zip_file:
            entries = zip_file.infolist()
            problems = layout_problems(raw, entries)
            if problems:
                return [], {}, problems
            return entries, {entry.filename: zip_file.read(entry) for entry in entries}, []
    except (zipfile.BadZipFile, zlib.error, NotImplementedError, UnicodeDecodeError) as wrong:
        return [], {}, [f"it is no zip that is read here: {wrong}"]
