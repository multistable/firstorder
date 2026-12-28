// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tests (ORIGIN.md). The render as a program, in a small
// repository with no browser: what it takes, and what it says where the browser is not installed;
// how a measured height is held against the file's; and what mends a finding. What it finds of a
// board only a browser shows, and the command itself proves that by its plants.
import { existsSync } from "node:fs";
import { join } from "node:path";

import { beforeAll, expect, test } from "vitest";

import { heightFor, moved } from "../../src/draw/heights.ts";
import { mendOf } from "../../src/render/inspect.ts";
import { FIRST_START, holding, run, taking } from "../helpers/repository.ts";

/** The program, by its path from `ui/tools/`. */
const PROGRAM = "render.ts";
const USAGE = "give nothing, which writes the heights, or `--check`";
const ABSENT =
  "`target/tools/bin/chrome-headless-shell` does not exist: run `cargo xtask doctor --install`";

/** Returns the root of a small repository that holds the program and its code, and no browser. */
function browserless(): string {
  const root = holding({});
  taking(root, PROGRAM);
  return root;
}

// The program is started once before a test is timed, so that no test pays for the first start.
beforeAll(() => {
  run(browserless(), PROGRAM, "--check");
}, FIRST_START);

/**
 * A word that the program does not take is refused, and nothing is written.
 *
 * Scenario: in a small repository, the render runs with a word that it does not take, `--chekc`;
 * and, in another, with `--check` and a word after it.
 *
 * Expected behavior:
 * - each run exits 1, says what the program takes, prints nothing, and writes nothing.
 */
test.each([[["--chekc"]], [["--check", "x"]]])(
  "a word that the render does not take is refused, and nothing is written",
  (words) => {
    const root = browserless();

    const [status, lines, said] = run(root, PROGRAM, ...words);

    expect([words, status, lines, said.includes(USAGE)]).toEqual([words, 1, [], true]);
    expect(existsSync(join(root, "target"))).toBe(false);
  },
);

/**
 * Where the browser is not installed, the render says how it is, and stops.
 *
 * Scenario: the render's check runs in a small repository that holds no browser.
 *
 * Expected behavior:
 * - it exits 1, names the browser's path and the command that installs it, and writes nothing.
 */
test("a browser that is not installed is told, with the command that installs it", () => {
  const root = browserless();

  const [status, lines, said] = run(root, PROGRAM, "--check");

  expect([status, lines, said.includes(ABSENT)]).toEqual([1, [], true]);
  expect(existsSync(join(root, "target"))).toBe(false);
});

/**
 * A height is stale where the file and the browser differ, and both numbers are said.
 *
 * Scenario: the file's heights are held against the measured ones: one board alike, one of another
 * height, one that the file lacks, and one that no longer exists.
 *
 * Expected behavior:
 * - the board alike is not said, and each of the others is, with what the file and the browser say.
 */
test("a stale height is said with both numbers", () => {
  const held = { "a.dc.html": 1500, "b.dc.html": 1500, "d.dc.html": 1500 };
  const seen = { "a.dc.html": 1500, "b.dc.html": 1510, "c.dc.html": 1520 };

  expect(moved(held, seen)).toEqual([
    "b.dc.html: the file says 1500 px, and the browser 1510 px",
    "c.dc.html: the file says no height, and the browser 1520 px",
    "d.dc.html: the file says 1500 px, and the browser no height",
  ]);
});

/**
 * A board that only grew is mended by its height, and any other fault in its source.
 *
 * Scenario: the mend is asked of a board that is cut off at the foot, of a part cut off at its own
 * foot, whose words are nearly the same, and of a part past the board's right edge.
 *
 * Expected behavior:
 * - the first is told to run `render`, then `draw`;
 * - each of the others is told to mend the board's source, or the kit, and to run `draw`.
 */
test("a board that only grew is told to run the render and the drawing program", () => {
  const source =
    "mend the board's source in `ui/tools/src/draw/`, or the kit, and run `pnpm --dir ui run draw`";

  const mends = [
    "cut off at the foot: the board needs 1510 px and is drawn 1500 px high",
    'cut off at its foot by 9 px: div "a part"',
    'past the right edge by 9 px: div "a part"',
  ].map((says) => mendOf(says));

  expect(mends).toEqual([
    "run `pnpm --dir ui run render`, then `pnpm --dir ui run draw`, and commit what they write",
    source,
    source,
  ]);
});

/**
 * A board is drawn at the first ten of px above what its content needs, never at what it needs.
 *
 * Scenario: the height is worked out for content that needs 1491, 1499 and 1500 px.
 *
 * Expected behavior:
 * - the first two are drawn 1500 px high, and the third 1510.
 */
test("a board is drawn at the next ten px above its content", () => {
  expect([1491, 1499, 1500].map((needed) => heightFor(needed))).toEqual([1500, 1500, 1510]);
});
