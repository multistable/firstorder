// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tests (ORIGIN.md). How the render takes the pictures of a
// board where the browser gives them, refuses one once, or refuses one at every asking, and what it
// does of any other failure. A stand-in answers for the page, and no browser starts.
import { expect, test } from "vitest";

import { Refused } from "../../src/browser/camera.ts";
import { pictured } from "../../src/render/picture.ts";
import { camera, REFUSAL, refusals } from "../helpers/camera.ts";

/** What the render asks for of a board 2000 px high: its whole picture, then its two slices. */
const WHOLE = { path: "/render/12a-trace.png", fullPage: true };
const FIRST = {
  path: "/render/slices/12a-trace-1.png",
  fullPage: true,
  clip: { x: 0, y: 0, width: 1600, height: 1600 },
};
const SECOND = {
  path: "/render/slices/12a-trace-2.png",
  fullPage: true,
  clip: { x: 0, y: 1600, width: 1600, height: 400 },
};

/**
 * Takes the pictures of a board from a stand-in for its page, which answers each ask in turn by the
 * failure given, or by a picture where none is given or none is left. Returns what was thrown, what
 * was asked for, and what was said on the standard error.
 */
async function taking(
  ...answers: (Error | undefined)[]
): Promise<[unknown, readonly unknown[], readonly unknown[]]> {
  const { page, asks, said } = camera(...answers);
  try {
    await pictured(page, new URL("file:///render/"), "12a-trace", 2000);
    return [undefined, asks, said];
  } catch (error) {
    return [error, asks, said];
  }
}

/**
 * Pictures that the browser gives are each asked for once.
 *
 * Scenario: the pictures of a board are taken from a page that gives each at once.
 *
 * Expected behavior:
 * - nothing fails, and the page was asked for the whole picture, then for each slice, once;
 * - nothing is said on the standard error.
 */
test("a picture that the browser gives is asked for once", async () => {
  expect(await taking()).toEqual([undefined, [WHOLE, FIRST, SECOND], []]);
});

/**
 * A picture that the browser refuses is asked for once more, and then the next one is taken.
 *
 * Scenario: the pictures of a board are taken from a page that refuses the whole picture once and
 * then gives it, and does the same with the first slice.
 *
 * Expected behavior:
 * - nothing fails, and the page was asked twice for each of the two, and once for the last slice;
 * - each of the two is said once on the standard error, with the board's name.
 */
test("a picture that the browser refuses once is taken again", async () => {
  const seen = await taking(new Error(REFUSAL), undefined, new Error(REFUSAL));

  const line =
    "the browser refused a picture of the board `12a-trace`, and gave it at asking 2 of 5";
  expect(seen).toEqual([undefined, [WHOLE, WHOLE, FIRST, FIRST, SECOND], [line, line]]);
});

/**
 * A picture that the browser refuses at every asking is told as its refusal, and names the board.
 *
 * Scenario: the pictures of a board are taken from a page that refuses the whole picture five times,
 * and would then give it.
 *
 * Expected behavior:
 * - it fails by a class of its own, whose sentence says how often the browser refused, for which
 *   board, that this is no finding, what to do, and what the browser said;
 * - the page was asked five times for that picture, and for nothing after it.
 */
test("a picture that the browser refuses at every asking is told as its refusal, with the board", async () => {
  const [thrown, asks] = await taking(...refusals(5));

  expect(thrown).toBeInstanceOf(Refused);
  expect(thrown).toHaveProperty(
    "message",
    `the browser refused a picture of the board \`12a-trace\` 5 times, which is no finding about the board: run the render again (${REFUSAL})`,
  );
  expect(asks).toEqual([WHOLE, WHOLE, WHOLE, WHOLE, WHOLE]);
});

/**
 * A slice that the browser refuses at every asking is told as the whole picture is, and no slice after it is taken.
 *
 * Scenario: the pictures of a board are taken from a page that gives the whole picture, and refuses
 * the first slice five times.
 *
 * Expected behavior:
 * - it fails by the same class, in the same sentence, with the board's name;
 * - the page was asked once for the whole picture, five times for the first slice, and for nothing after it.
 */
test("a slice that the browser refuses at every asking is told as its refusal, with the board", async () => {
  const [thrown, asks] = await taking(undefined, ...refusals(5));

  expect(thrown).toBeInstanceOf(Refused);
  expect(thrown).toHaveProperty(
    "message",
    `the browser refused a picture of the board \`12a-trace\` 5 times, which is no finding about the board: run the render again (${REFUSAL})`,
  );
  expect(asks).toEqual([WHOLE, FIRST, FIRST, FIRST, FIRST, FIRST]);
});

/**
 * Any failure but the browser's refusal of a picture is told as it is, and nothing is asked again.
 *
 * Scenario: the pictures of a board are taken from a page that is closed, from one that has crashed,
 * from one that runs out of time, and from one whose size the browser does not say.
 *
 * Expected behavior:
 * - each fails by the very failure that the page gave, and was asked once.
 */
test.each([
  "Target page, context or browser has been closed",
  "Target crashed",
  "Timeout 30000ms exceeded.",
  "Protocol error (Page.getLayoutMetrics): Internal error",
])("a failure that is not the browser's refusal is not asked again: %s", async (says) => {
  const failure = new Error(`page.screenshot: ${says}`);

  const [thrown, asks] = await taking(failure);

  expect(thrown).toBe(failure);
  expect(asks).toEqual([WHOLE]);
});

/**
 * A page that closes after it refused a picture is told as closed, and not as a refusal.
 *
 * Scenario: the pictures of a board are taken from a page that refuses the whole picture once, and
 * is closed when it is asked again.
 *
 * Expected behavior:
 * - it fails by the page's second failure, and the page was asked twice;
 * - no line says that the picture was given.
 */
test("a page that closes after a refusal is told as closed", async () => {
  const closed = new Error("page.screenshot: Target page, context or browser has been closed");

  const [thrown, asks, said] = await taking(new Error(REFUSAL), closed);

  expect(thrown).toBe(closed);
  expect(asks).toEqual([WHOLE, WHOLE]);
  expect(said).toEqual([]);
});
