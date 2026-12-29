// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tests (ORIGIN.md). How the render judges its own checks: a
// plant is caught only by a finding that opens with its check's words and names it, and a cut that
// the kit declares must raise none. No browser starts here: the render starts one, and runs the
// plants each time.
import { expect, test } from "vitest";

import { measured } from "../../src/draw/heights.ts";
import { copies, type Copy, missed, PLANTED_BOARD } from "../../src/render/planted.ts";
import { CANVAS } from "../../src/files.ts";
import { committed, ROOT } from "../helpers/repository.ts";

/** A copy of a board with one plant and one declared cut. */
const COPY = {
  file: "copy.dc.html",
  text: "",
  faults: [["cut off at its foot", "a planted part"]],
  passes: ["a declared cut"],
  asks: [],
} as const;
const UNCAUGHT = 'a plant is not caught: "cut off at its foot", of "a planted part"';

/** Returns each "a planted …", or "a-planted-…" of an address, that a finding of a copy must name and that the copy does not hold. */
function unplanted({ text, faults }: Copy): string[] {
  return faults
    .flatMap(([, names]) => /a[ -]planted.+/u.exec(names) ?? [])
    .filter((name) => !text.includes(name));
}

/**
 * A plant is caught by its own check's finding alone.
 *
 * Scenario: one plant is judged by what a page found: its check's finding that names it; nothing;
 * another check's finding that names it; and its check's finding of another part.
 *
 * Expected behavior:
 * - with its own finding nothing is missed;
 * - with each of the others the plant is said not to be caught.
 */
test("a plant is caught by its own check's finding alone", () => {
  const judged = [
    ['cut off at its foot by 9 px: span "a planted part"'],
    [],
    ['cut off sideways: span "a planted part"'],
    ['cut off at its foot by 9 px: span "another part"'],
  ].map((found) => missed(COPY, found));

  expect(judged).toEqual([[], [UNCAUGHT], [UNCAUGHT], [UNCAUGHT]]);
});

/**
 * A cut that the kit declares, and that the page reports, is a fault of the render.
 *
 * Scenario: the page finds the plant, and reports the declared cut too.
 *
 * Expected behavior:
 * - the cut is said not to be let pass, with what the page said of it.
 */
test("a declared cut that is reported is a fault", () => {
  const cut = 'cut off at its foot by 9 px: span "a declared cut"';

  const said = missed(COPY, ['cut off at its foot by 9 px: span "a planted part"', cut]);

  expect(said).toEqual([`a cut that the kit declares is not let pass: ${cut}`]);
});

/**
 * The committed board takes every plant, and a board with no frame to plant in takes none.
 *
 * Scenario: the board that the plants are put in is copied as the repository holds it, then without
 * its phone's frames.
 *
 * Expected behavior:
 * - there are four copies, with 31 plants, one, three and one, and each "a planted …" that a finding
 *   of one must name stands in it;
 * - the second is the board, drawn 900 px high;
 * - the third is waited for until it has asked by a fetch, a web socket and a window;
 * - the last must be found to need 8100 px, where its layer ends, drawn at the board's own height;
 * - with no phone's frame there is no copy.
 */
test("the committed board takes every plant", () => {
  const board = committed(`${CANVAS}/${PLANTED_BOARD}`);

  const made = copies(board);

  expect(made?.map(({ faults }) => faults.length)).toEqual([31, 1, 3, 1]);
  expect(made?.map((copy) => unplanted(copy))).toEqual([[], [], [], []]);
  expect(made?.[1]?.text).toBe(board.replace(/(?<=width:1600px;height:)\d+/u, "900"));
  expect(made?.map(({ asks }) => asks)).toEqual([
    [],
    [],
    [
      "http://127.0.0.1:2/a-planted-fetch",
      "ws://127.0.0.1:2/a-planted-socket",
      "http://127.0.0.1:2/a-planted-window",
    ],
    [],
  ]);
  expect(made?.[3]?.faults).toEqual([
    [
      "cut off at the foot: the board needs 8100 px",
      `is drawn ${String(measured(ROOT)[PLANTED_BOARD])} px high`,
    ],
  ]);
  expect(copies(board.replaceAll('data-size="phone"', ""))).toBeUndefined();
});
