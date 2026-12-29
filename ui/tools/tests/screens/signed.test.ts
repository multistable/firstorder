// SPDX-License-Identifier: Apache-2.0
// The canvas of signed screens as the repository holds it: each file the one that was signed off,
// and its boards judged by the sheet beside them, with no post-it asked of them.
import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { basename } from "node:path";

import { expect, test } from "vitest";

import { boardFaults, SHEET, signedFaults, type System } from "../../src/boards.ts";
import { boards, DESIGN, signedWith } from "../../src/files.ts";
import { CANVAS } from "../../src/screens/signed.ts";
import { board, SYSTEM } from "../helpers/board.ts";
import { holding, ROOT, rooted } from "../helpers/repository.ts";

/** Returns what a signed board is judged by, and the design system's own where its canvas has no record. */
function judge(root: URL, path: string): System {
  return signedWith(root, path, SYSTEM) ?? SYSTEM;
}

/**
 * Every file of the signed screens is the one that was signed off, and each has its line in the
 * record.
 *
 * Scenario: the record's table is read, each file with its digest; then the boards of the folder, and
 * the digest of each file as it stands.
 *
 * Expected behavior:
 * - the record lists every board of the folder and the sheet, seventeen boards in all, and no other;
 * - each file's digest is the record's.
 */
test("a signed screen is kept byte for byte", () => {
  const record = readFileSync(new URL(`${CANVAS}/sign-off.md`, ROOT), "utf8");
  const held = [...record.matchAll(/^\| `([^`]+)` .* `([0-9a-f]{64})` \|$/gmu)].map(
    ([, file = "", digest = ""]) => [file, digest] as const,
  );
  const drawn = readdirSync(new URL(`${CANVAS}/`, ROOT)).filter((name) =>
    name.endsWith(".dc.html"),
  );

  const digests = held.map(([file]) => [
    file,
    createHash("sha256")
      .update(readFileSync(new URL(`${CANVAS}/${file}`, ROOT)))
      .digest("hex"),
  ]);

  expect(drawn).toHaveLength(17);
  expect(held.map(([file]) => file).toSorted()).toEqual([...drawn, SHEET].toSorted());
  expect(digests).toEqual(held);
});

/**
 * A board of signed screens needs no post-it, and is refused for all else: the record beside the
 * boards is what tells the two canvases apart.
 *
 * Scenario: one board draws a part of the additions and a class of its own, with no post-it, and a
 * part that only the sheet beside it defines, a part that no sheet defines and a raw colour. It is
 * judged in a canvas that carries the record `sign-off.md`, then in one that carries none. Last, the
 * committed signed screens are judged.
 *
 * Expected behavior:
 * - with the record, the unknown part and the raw colour alone are refused;
 * - with none, there is no sheet beside the board to judge it by, and against the design system's
 *   the two additions and the part of the older sheet are refused too;
 * - the committed signed screens have no fault.
 */
test("a signed screen needs no post-it, and is refused for all else", () => {
  const source = board(
    ".own { color: #c0ffee; }",
    '<p class="own k-tile k-older k-nowhere">a part</p>',
  );
  const files = { [`${DESIGN}/canvases/small/${SHEET}`]: ".k-tile, .k-older { gap: 0; }" };
  const path = `${DESIGN}/canvases/small/a.dc.html`;
  const record = { [`${DESIGN}/canvases/small/sign-off.md`]: "signed" };

  const signed = judge(rooted(holding({ ...files, ...record })), path);
  const unsigned = judge(rooted(holding(files)), path);
  const committed = boards(ROOT)
    .filter((one) => one.path.startsWith(`${CANVAS}/`))
    .flatMap((one) =>
      signedFaults(one.text, judge(ROOT, one.path)).map(
        ({ says }) => `${basename(one.path)}: ${says}`,
      ),
    );

  expect(signedFaults(source, signed).map(({ title }) => title)).toEqual([
    "board-colour",
    "board-part",
  ]);
  expect(unsigned).toBe(SYSTEM);
  expect(boardFaults(source, unsigned).map(({ title }) => title)).toEqual([
    "board-colour",
    "board-addition",
    "board-addition",
    "board-part",
    "board-part",
  ]);
  expect(committed).toEqual([]);
});
