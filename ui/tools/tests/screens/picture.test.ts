// SPDX-License-Identifier: Apache-2.0
// How the check takes the picture of a drawn page where the browser gives it, refuses it once, or
// refuses it at every asking, and what it does of any other failure. A stand-in answers for the page,
// and no browser starts.
import { expect, test } from "vitest";

import { Refused } from "../../src/browser/camera.ts";
import { pictured } from "../../src/screens/picture.ts";
import { camera, PICTURE, REFUSAL, refusals } from "../helpers/camera.ts";

/** The address that the page was opened at. */
const ADDRESS = "https://firstorder.invalid/states.html#piece/question";

/** What the check asks for: the whole page, with nothing in it that moves. */
const WHOLE = { fullPage: true, animations: "disabled", caret: "hide" };

/** What a page answers where it is closed. */
const CLOSED = "page.screenshot: Target page, context or browser has been closed";

/**
 * Takes the picture of a page from a stand-in that answers each ask in turn as given. Returns the
 * picture, or what was thrown, what was asked for, and what was said on the standard error.
 */
async function taking(
  ...answers: (Error | undefined)[]
): Promise<[unknown, readonly unknown[], readonly unknown[]]> {
  const { page, asks, said } = camera(...answers);
  try {
    return [await pictured(page, ADDRESS), asks, said];
  } catch (error) {
    return [error, asks, said];
  }
}

/**
 * A picture that the browser gives is asked for once.
 *
 * Scenario: the picture of a page is taken where the browser gives it at once.
 *
 * Expected behavior:
 * - the picture is the browser's, and the page was asked once, for the whole of it;
 * - nothing is said on the standard error.
 */
test("a page's picture that the browser gives is asked for once", async () => {
  expect(await taking()).toEqual([PICTURE, [WHOLE], []]);
});

/**
 * A picture that the browser refuses once is asked for again, by the same ask.
 *
 * Scenario: the picture of a page is taken where the browser refuses it once and then gives it.
 *
 * Expected behavior:
 * - the picture is the browser's, and the page was asked twice for the same;
 * - one line on the standard error names the page by its address.
 */
test("a page's picture that the browser refuses once is taken again", async () => {
  const line = `the browser refused a picture of the page \`${ADDRESS}\`, and gave it at asking 2 of 5`;

  expect(await taking(new Error(REFUSAL))).toEqual([PICTURE, [WHOLE, WHOLE], [line]]);
});

/**
 * A picture that the browser refuses at every asking is told as its refusal, and names the page.
 *
 * Scenario: the picture of a page is taken where the browser refuses it five times, and would then
 * give it.
 *
 * Expected behavior:
 * - it fails by a class of its own, whose sentence says how often the browser refused, for which
 *   page, that this is no finding, what to do, and what the browser said;
 * - the page was asked five times.
 */
test("a page's picture that the browser refuses at every asking is told as its refusal, with the page", async () => {
  const [thrown, asks] = await taking(...refusals(5));

  expect(thrown).toBeInstanceOf(Refused);
  expect(thrown).toHaveProperty(
    "message",
    `the browser refused a picture of the page \`${ADDRESS}\` 5 times, which is no finding about the page: run the check again (${REFUSAL})`,
  );
  expect(asks).toEqual([WHOLE, WHOLE, WHOLE, WHOLE, WHOLE]);
});

/**
 * A failure that is not the browser's refusal of a picture is told as it is, on either ask.
 *
 * Scenario: the picture of a page is taken where the page is closed, and where the browser refuses it
 * once and the page is closed when it is asked again.
 *
 * Expected behavior:
 * - each fails by the very failure that the page gave last;
 * - the first page was asked once, and the second twice.
 */
test("a page that is closed is told as closed, before a refusal and after one", async () => {
  const closed = new Error(CLOSED);

  const [atOnce, asked] = await taking(closed);
  const [after, again] = await taking(new Error(REFUSAL), closed);

  expect(atOnce).toBe(closed);
  expect(after).toBe(closed);
  expect([asked, again]).toEqual([[WHOLE], [WHOLE, WHOLE]]);
});
