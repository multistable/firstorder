// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tests (ORIGIN.md). The program that writes the canvas
// `additions`, run in a small repository of the test's own: what it says and how it exits when it is
// given a word that it does not take, and when a file of the canvas is stale. That the committed
// canvas is what it writes, `canvas.test.ts` holds.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { expect, test } from "vitest";

import { holding, run, taking } from "./helpers/repository.ts";

const CANVAS = "ui/design-system/canvases/additions";
/** A board that no source draws, which the program removes where it writes. */
const LEFT = `${CANVAS}/99-left-over.dc.html`;
/** The program, by its path from `ui/tools/`. */
const PROGRAM = "draw.ts";
const USAGE = "give nothing, which writes the canvas, or `--check`";

/** Returns the root of a small repository: the program and its code, a kit, its additions, the sheet, and a canvas of one board that no source draws. */
function repository(): string {
  const root = holding({
    "ui/design-system/components/kit.css": ".k-a { gap: 0; }\n",
    "ui/design-system/components/additions.css": ".k-tile { gap: 0; }\n",
    "ui/design-system/canvas/kit/firstorder.css": ".k-a { gap: 0; }\n",
    [LEFT]: "left over",
  });
  taking(root, PROGRAM);
  return root;
}

/**
 * A word that the program does not take is refused, and nothing is written or removed.
 *
 * Scenario: in a small repository whose canvas holds one board that no source draws, the program
 * runs with a word that it does not take, `--chekc`, then with `--check` and a word after it.
 *
 * Expected behavior:
 * - each run exits 1, says what the program takes, and prints nothing;
 * - the board is still there, and no other file of the canvas is.
 */
test("a word that the drawing program does not take is refused, and nothing is written", () => {
  const root = repository();

  const ran = [["--chekc"], ["--check", "x"]].map((words) => run(root, PROGRAM, ...words));

  expect(ran.map(([status, lines, said]) => [status, lines, said.includes(USAGE)])).toEqual([
    [1, [], true],
    [1, [], true],
  ]);
  expect(readFileSync(join(root, LEFT), "utf8")).toBe("left over");
  expect(existsSync(join(root, CANVAS, "canvas.json"))).toBe(false);
});

/**
 * A stale file of the canvas is a finding, whose mend is the command that runs from the
 * repository's root.
 *
 * Scenario: in a small repository whose canvas holds one board that no source draws, and none of
 * the files that the sources write, the check runs.
 *
 * Expected behavior:
 * - it exits 1, with a finding `stale` at the first line of `canvas.json`, of the sheet's copy and
 *   of the board that no source draws, among the others;
 * - each finding's help names `pnpm --dir ui run draw`, and the last line counts them;
 * - nothing is written or removed.
 */
test("a stale file of the canvas is a finding, whose mend runs from the repository's root", () => {
  const root = repository();

  const [status, lines] = run(root, PROGRAM, "--check");

  const found = lines.slice(0, -1);
  expect([status, lines.at(-1)]).toEqual([1, `draw: ${found.length} stale`]);
  expect(found.map((line) => line.split("::")[1])).toEqual(
    expect.arrayContaining(
      [`${CANVAS}/canvas.json`, `${CANVAS}/ds/firstorder/firstorder.css`, LEFT].map(
        (path) => `error file=${path},line=1,endLine=1,title=stale`,
      ),
    ),
  );
  expect(found.filter((line) => !line.includes("help: run `pnpm --dir ui run draw`"))).toEqual([]);
  expect(readFileSync(join(root, LEFT), "utf8")).toBe("left over");
  expect(existsSync(join(root, CANVAS, "canvas.json"))).toBe(false);
});
