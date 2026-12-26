# SPDX-License-Identifier: Apache-2.0
"""What the producer's cases plant in a zip's own bytes: each way of saying a
wheel that one reader takes and the next does not."""

import struct
import zlib

from producer.zips import END, LOCAL, LOCAL_OPENS, ROW


def restated(raw: bytes, at: int, new: bytes) -> bytes:
    """The zip `raw` with `new` at the place `at` of the header before its
    first entry, and at the same field of the directory's first row, which
    holds two more bytes ahead of it."""
    directory = END.unpack(raw[-END.size :])[6] + at + 2
    said = raw[:at] + new + raw[at + len(new) :]
    return said[:directory] + new + said[directory + len(new) :]


def row_restated(raw: bytes, at: int, new: bytes) -> bytes:
    """The zip `raw` with `new` at the place `at` of its directory's first row."""
    place = END.unpack(raw[-END.size :])[6] + at
    return raw[:place] + new + raw[place + len(new) :]


def restated_end(raw: bytes, at: int, number: int) -> bytes:
    """The zip `raw` with `number` at the place `at` of its closing record,
    in a field of two bytes."""
    end = len(raw) - END.size + at
    return raw[:end] + number.to_bytes(2, "little") + raw[end + 2 :]


def hiding(raw: bytes, name: bytes, data: bytes) -> bytes:
    """The zip `raw` with one more entry ahead of its directory, stored, which
    its own header names and the directory does not."""
    opens, disk, first, here, count, size, start, comment = END.unpack(raw[-END.size :])
    header = LOCAL.pack(
        LOCAL_OPENS, 20, 0, 0, 0, 0x21, zlib.crc32(data), len(data), len(data), len(name), 0
    )
    hidden = header + name + data
    end = END.pack(opens, disk, first, here, count, size, start + len(hidden), comment)
    return raw[:start] + hidden + raw[start : -END.size] + end


def rebuilt(  # noqa: PLR0913 -- a keyword for each part of the zip that a case plants a fault in
    raw: bytes,
    *,
    own_name: bytes | None = None,
    name: bytes | None = None,
    own_extra: bytes = b"",
    extra: bytes = b"",
    comment: bytes = b"",
    more: bytes = b"",
) -> bytes:
    """The zip `raw`, written again with its first entry said otherwise: under
    `own_name` in the header before it and with `own_extra` after that name;
    under `name` in its row of the directory, with `extra` and `comment` after
    it; and with `more` after its packed bytes, as some of them. Every place
    and size that the zip states moves with the bytes."""
    opens, disk, first, here, count, _, start, said = END.unpack(raw[-END.size :])
    header = list(LOCAL.unpack_from(raw))
    head = LOCAL.size + sum(header[-2:])
    held = head + header[7]
    first_name = raw[LOCAL.size : LOCAL.size + header[-2]]
    own_name = first_name if own_name is None else own_name
    header[7] += len(more)
    header[-2:] = len(own_name), len(own_extra)
    entry = LOCAL.pack(*header) + own_name + own_extra + raw[head:held] + more
    rows, at = [], start
    for index in range(count):
        row = list(ROW.unpack_from(raw, at))
        tail = raw[at + ROW.size : at + ROW.size + sum(row[10:13])]
        at += ROW.size + len(tail)
        if index == 0:
            tail = (first_name if name is None else name) + extra + comment
            row[8] += len(more)
            row[10:13] = len(tail) - len(extra) - len(comment), len(extra), len(comment)
        else:
            row[-1] += len(entry) - held
        rows.append(ROW.pack(*row) + tail)
    directory = b"".join(rows)
    end = END.pack(opens, disk, first, here, count, len(directory), start + len(entry) - held, said)
    return entry + raw[held:start] + directory + end


def with_larger_record(raw: bytes) -> bytes:
    """The zip `raw` with, between its directory and its closing record, the
    record and the locator by which a zip too large for the closing record
    says where its directory is: here the same place, of the same size."""
    opens, disk, first, here, count, size, start, said = END.unpack(raw[-END.size :])
    record = struct.pack("<4sQ2H2L4Q", b"PK\x06\x06", 44, 45, 45, 0, 0, count, count, size, start)
    locator = struct.pack("<4sLQL", b"PK\x06\x07", 0, start + size, 1)
    more = len(record) + len(locator)
    end = END.pack(opens, disk, first, here, count, size + more, start, said)
    return raw[: -END.size] + record + locator + end


def ill_named(good: bytes) -> list[tuple[str, bytes, str]]:
    """Each zip made from the good wheel `good` whose first entry is named, or
    carries, what one reader takes and the next does not: what it is, its
    bytes, and what it is refused for."""
    name = good[LOCAL.size : LOCAL.size + LOCAL.unpack_from(good)[-2]]
    told = "is said one way by its own header and another by the directory"
    unread = "by bytes that are not read back as that name"
    more = f"the row of `{name.decode()}` in its directory carries an extra field or a comment"
    field = b"\xfe\xca\x00\x00"
    return [
        (
            "whose first entry's name holds a NUL and more bytes after it",
            rebuilt(good, own_name=name + b"\0more", name=name + b"\0more"),
            unread,
        ),
        (
            "whose first entry's name holds a byte that is not UTF-8",
            rebuilt(good, own_name=name + b"\xe9", name=name + b"\xe9"),
            unread,
        ),
        (
            "whose first entry is named otherwise by its own header than by the directory",
            rebuilt(good, own_name=b"x" + name[1:]),
            told,
        ),
        (
            "whose first entry carries an extra field ahead of its bytes",
            rebuilt(good, own_extra=field),
            "carries an extra field of 4 bytes ahead of its own",
        ),
        (
            "whose first entry's name is flagged as UTF-8, and is not",
            restated(rebuilt(good, own_name=name + b"\xe9", name=name + b"\xe9"), 6, b"\0\x08"),
            "it is no zip that is read here: 'utf-8' codec can't decode byte 0xe9",
        ),
        ("whose directory carries an extra field", rebuilt(good, extra=field), more),
        ("whose directory carries a comment on an entry", rebuilt(good, comment=b"more"), more),
        (
            "whose directory is followed by the record of a zip too large for its closing record",
            with_larger_record(good),
            "76 bytes of its directory follow the rows of its entries",
        ),
    ]


def ill_said(good: bytes) -> list[tuple[str, bytes, str]]:
    """Each zip made from the good wheel `good` whose first entry is said, by
    its own header or by its row of the directory, as no wheel's writer says
    one: what it is, its bytes, and what it is refused for."""
    told = "is said one way by its own header and another by the directory"
    return [
        (
            "whose first entry is said to be made on another system than Unix",
            row_restated(good, 5, b"\0"),
            (
                "was made at 20 on the system 0, for a reader at 20, in the part 0, with the "
                "attributes 0x0 and 0x0;"
            ),
        ),
        (
            "whose first entry is said to be made in a later version of the zip's form",
            row_restated(good, 4, b"\x2d"),
            "was made at 45 on the system 3, for a reader at 20, in",
        ),
        (
            "whose first entry asks for a later reader than a wheel's entry does",
            restated(good, 4, b"\x2d\0"),
            "for a reader at 45, in the part 0",
        ),
        (
            "whose first entry is said to stand in another part of the zip",
            row_restated(good, 34, b"\x01\0"),
            "in the part 1, with the attributes 0x0 and 0x0;",
        ),
        (
            "whose first entry is said to be text",
            row_restated(good, 36, b"\x01\0"),
            "with the attributes 0x1 and 0x0;",
        ),
        (
            "whose first entry is said to be a folder, as another system than Unix says it",
            row_restated(good, 38, b"\x10\0"),
            "with the attributes 0x0 and 0x10;",
        ),
        (
            "whose first entry stands behind bytes that do not open as its header",
            good[:3] + b"\x05" + good[4:],
            told,
        ),
        (
            "whose first entry is of another time by its own header than by the directory",
            good[:10] + b"\x01" + good[11:],
            told,
        ),
        (
            "whose first entry asks for another reader by its own header than by the directory",
            good[:4] + b"\x0a" + good[5:],
            told,
        ),
    ]


def ill_laid(good: bytes) -> list[tuple[str, bytes, str]]:
    """Each zip made from the good wheel `good` that one reader takes for
    another wheel than the next reader does: what it is, its bytes, and what
    it is refused for."""
    name_size, extra_size = LOCAL.unpack_from(good)[-2:]
    packed = LOCAL.size + name_size + extra_size
    several = "the zip is one part of several"
    counted = "the record that closes its zip counts its entries as"
    return [
        *ill_named(good),
        *ill_said(good),
        (
            "whose closing record counts one entry in this part",
            restated_end(good, 8, 1),
            f"{counted} 1 in this part and",
        ),
        (
            "whose closing record counts 99 entries in all",
            restated_end(good, 10, 99),
            "in this part and 99 in all",
        ),
        ("that bytes follow", good + b"\0", "bytes follow the record that closes its zip"),
        (
            "whose closing record says a comment that the zip does not hold",
            good[:-2] + b"\x05\x00",
            "or the zip carries a comment",
        ),
        ("whose closing record says that it is a later part", restated_end(good, 4, 1), several),
        (
            "whose closing record says that its directory is in a later part",
            restated_end(good, 6, 1),
            several,
        ),
        (
            "whose first entry's packed bytes are a stream that does not end",
            good[:packed] + bytes([good[packed] ^ 1]) + good[packed + 1 :],
            "are not the whole entry and nothing more",
        ),
        (
            "whose first entry's packed bytes go on after their stream ends",
            rebuilt(good, more=b"\0\0"),
            "are not the whole entry and nothing more",
        ),
        (
            "whose first entry unpacks to more bytes than it says it holds",
            restated(good, 22, (LOCAL.unpack_from(good)[8] - 1).to_bytes(4, "little")),
            "are not the whole entry and nothing more",
        ),
        (
            "whose first entry does not unpack",
            good[:packed] + bytes(4) + good[packed + 4 :],
            "it is no zip that is read here: Error -3 while decompressing data",
        ),
        ("that bytes stand before", b"\0\0\0\0" + good, "bytes stand before it"),
        (
            "with an entry that its own header names and the directory does not",
            hiding(good, b"hidden", b"more"),
            "bytes stand before its directory that the directory does not name",
        ),
        (
            "whose first entry is stored by its own header, and deflated by the directory",
            good[:8] + b"\0\0" + good[10:],
            "is said one way by its own header and another by the directory",
        ),
        (
            "whose first entry is said to be packed by LZMA",
            restated(good, 8, b"\x0e\0"),
            "is packed by method 14 with the flags 0x0",
        ),
        (
            "whose first entry is flagged as encrypted",
            restated(good, 6, b"\x01\x00"),
            "with the flags 0x1",
        ),
        (
            "whose first entry is said to hold more bytes than the zip does",
            restated(good, 18, (0x7FFFFFFF).to_bytes(4, "little")),
            "is said to hold 2147483647 bytes, and fewer stand between",
        ),
        (
            "that asks for a later reader than any is",
            restated(good, 4, b"\xff\0"),
            "it is no zip that is read here: zip file version 25.5",
        ),
        (
            "whose first entry is of other bytes than its sum",
            restated(good, 14, b"\0\0\0\0"),
            "it is no zip that is read here",
        ),
        ("that is no zip", b"no zip", "it is no zip that is read here"),
    ]
