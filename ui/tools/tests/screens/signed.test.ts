// SPDX-License-Identifier: Apache-2.0
// The canvas of signed screens as the repository holds it: each file the one that was signed off,
// its boards judged by the sheet beside them, with no post-it asked of them, and which of them a state
// of a page is held to.
import { readdirSync, readFileSync } from "node:fs";
import { basename } from "node:path";

import { expect, test } from "vitest";

import { boardFaults, SHEET, signedFaults, type System } from "../../src/boards.ts";
import { boards, DESIGN, signedWith } from "../../src/files.ts";
import { boardsOf, CANVAS } from "../../src/screens/signed.ts";
import { board, SYSTEM } from "../helpers/board.ts";
import { holding, recorded, ROOT, rooted, sha256 } from "../helpers/repository.ts";

/** Returns what a signed board is judged by, and the design system's own where its canvas has no record. */
function judge(root: URL, path: string): System {
  return signedWith(root, path, SYSTEM) ?? SYSTEM;
}

/** The committed signed screens. */
const COMMITTED = boards(ROOT)
  .filter(({ path }) => path.startsWith(`${CANVAS}/`))
  .map(({ path, text }) => ({ text, name: basename(path) }));

/** What each of them is judged by, which is one for them all: the sheet beside them is read once. It is nothing where their canvas has no record. */
const BESIDE = signedWith(ROOT, `${CANVAS}/sign-off.md`, SYSTEM);

/** Returns each fault of a committed signed screen, with its line, or nothing where there is no sheet to judge it by. */
function faultsBeside(text: string): string[] | undefined {
  return BESIDE && signedFaults(text, BESIDE).map(({ line, says }) => `${line}: ${says}`);
}

/**
 * Every file of the signed screens is the one that was signed off, and each has its line in the
 * record.
 *
 * Scenario: the record's table is read, each file with its digest; then the boards of the folder, and
 * the digest of each file as it stands.
 *
 * Expected behavior:
 * - the record lists every board of the folder and the sheet, 61 boards in all, and no other;
 * - each file's digest is the record's.
 */
test("a signed screen is kept byte for byte", () => {
  const held = recorded(`${CANVAS}/sign-off.md`).map(({ file, digest }) => [file, digest] as const);
  const drawn = readdirSync(new URL(`${CANVAS}/`, ROOT)).filter((name) =>
    name.endsWith(".dc.html"),
  );

  const digests = held.map(([file]) => [
    file,
    sha256(readFileSync(new URL(`${CANVAS}/${file}`, ROOT))),
  ]);

  expect(drawn).toHaveLength(61);
  expect(held.map(([file]) => file).toSorted()).toEqual([...drawn, SHEET].toSorted());
  expect(digests).toEqual(held);
});

/**
 * A board of signed screens needs no post-it, and is refused for all else: the record beside the
 * boards is what tells the two canvases apart.
 *
 * Scenario: one board draws a part of the additions and a class of its own, with no post-it, and a
 * part that only the sheet beside it defines, a part that no sheet defines and a raw colour. It is
 * judged in a canvas that carries the record `sign-off.md`, then in one that carries none.
 *
 * Expected behavior:
 * - with the record, the unknown part and the raw colour alone are refused;
 * - with none, there is no sheet beside the board to judge it by, and against the design system's
 *   the two additions and the part of the older sheet are refused too.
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
});

/**
 * Every committed signed screen is drawn on the sheet that was signed off with it. Each is a test of
 * its own, so that no number of boards outgrows the time that one test has.
 *
 * Scenario: the check `boards` reads each signed board against the sheet beside it and the type
 * scale.
 *
 * Expected behavior:
 * - there is a sheet that it was signed off with, and by that sheet the board has no fault.
 */
test.each(COMMITTED)("the signed screen $name is drawn on its sheet", ({ text }) => {
  expect(faultsBeside(text)).toEqual([]);
});

/**
 * A state is held in dark to the board that was signed in dark, at each width that one was signed at in
 * light too, and one that was signed in dark alone is told, not passed over in silence.
 *
 * Scenario: a canvas holds five boards of three states: one signed at both widths, in dark at a desk
 * alone; one signed at a desk alone, in light; and one signed in dark alone, on a phone.
 *
 * Expected behavior:
 * - the first gives its light board and its dark one at a desk, and its light one alone on a phone;
 * - the second gives its one board;
 * - the third gives none to hold a page to, and names the board that no page is held to.
 */
test("a state is held in dark to the board that was signed in dark", () => {
  const files = [
    "in-1440-light",
    "in-1440-dark",
    "in-390-light",
    "desk-1440-light",
    "night-390-dark",
  ].map((name) => [`${CANVAS}/${name}.dc.html`, ""] as const);
  const root = rooted(holding(Object.fromEntries(files)));

  expect(["in", "desk", "night"].map((state) => boardsOf(root, state))).toEqual([
    {
      held: [
        { light: "in-1440-light.dc.html", dark: "in-1440-dark.dc.html" },
        { light: "in-390-light.dc.html" },
      ],
      passed: [],
    },
    { held: [{ light: "desk-1440-light.dc.html" }], passed: [] },
    { held: [], passed: ["night-390-dark.dc.html"] },
  ]);
});
