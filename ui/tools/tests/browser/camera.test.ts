// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tests (ORIGIN.md). How often a refused picture is asked for
// again, after which pauses, and what is said of it. And the words by which a refusal is told, held to
// those that the installed driver's own code writes, so that a new version of the driver that words a
// refusal otherwise fails here, and does not end the further askings in silence. How a last refusal
// names a board or a page, and what is done of any other failure, the tests of the render's pictures
// and of the check's hold.
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

import { expect, test } from "vitest";

import { Refused, type Subject, take } from "../../src/browser/camera.ts";
import { camera, PICTURE, refusals } from "../helpers/camera.ts";

/** What the picture is of. */
const BOARD: Subject = { kind: "board", name: "12a-trace", program: "render" };

/**
 * A picture that the browser refuses is asked for up to four times more, each after a pause that is
 * twice the one before, and is said once where it is given.
 *
 * Scenario: a picture of a board is asked of a page that gives it at the first asking, and at each of
 * the four after it, having refused it until then.
 *
 * Expected behavior:
 * - the picture is the browser's, whichever asking gives it;
 * - before each further asking there is one pause, of 250, 500, 1000 and 2000 ms, and none after it is given;
 * - one line on the standard error names the board and the asking that gave it, and none is said of a
 *   picture that is given at the first.
 */
test.each([
  [0, ["asked"], []],
  [
    1,
    ["asked", 250, "asked"],
    ["the browser refused a picture of the board `12a-trace`, and gave it at asking 2 of 5"],
  ],
  [
    2,
    ["asked", 250, "asked", 500, "asked"],
    ["the browser refused a picture of the board `12a-trace`, and gave it at asking 3 of 5"],
  ],
  [
    3,
    ["asked", 250, "asked", 500, "asked", 1000, "asked"],
    ["the browser refused a picture of the board `12a-trace`, and gave it at asking 4 of 5"],
  ],
  [
    4,
    ["asked", 250, "asked", 500, "asked", 1000, "asked", 2000, "asked"],
    ["the browser refused a picture of the board `12a-trace`, and gave it at asking 5 of 5"],
  ],
])("a picture that is refused %i times is taken at the next asking", async (times, does, says) => {
  const { page, order, said } = camera(...refusals(times));

  await expect(take(page, BOARD, {})).resolves.toBe(PICTURE);
  expect(order).toEqual(does);
  expect(said).toEqual(says);
});

/**
 * A picture that the browser refuses at five askings is asked for no more, and is no picture.
 *
 * Scenario: a picture of a board is asked of a page that refuses it five times, and would then give it.
 *
 * Expected behavior:
 * - it fails as the browser's refusal;
 * - the page was asked five times, with the four pauses between, and none after the last;
 * - no line says that the picture was given.
 */
test("a picture that is refused at five askings is a refusal", async () => {
  const { page, order, said } = camera(...refusals(5));

  await expect(take(page, BOARD, {})).rejects.toBeInstanceOf(Refused);
  expect(order).toEqual(["asked", 250, "asked", 500, "asked", 1000, "asked", 2000, "asked"]);
  expect(said).toEqual([]);
});

/** The driver's code, as it is installed. */
const DRIVER = readFileSync(
  createRequire(import.meta.url).resolve("playwright-core/lib/coreBundle"),
  "utf8",
);

/** What to do where a refusal in the driver's words is not asked again. */
const LOOK =
  "In `lib/coreBundle.js` of playwright-core, read `setMessage` of `ProtocolError`, and `takeScreenshot` under `chromium/crPage.ts`; then mend `REFUSED` in `ui/tools/src/browser/camera.ts`, or how this test reads the two";

/**
 * Returns what the driver's code says of a refused picture: the sentence of its `ProtocolError`, with
 * the command that its page of Chromium takes a picture by.
 */
function refusalBy(driver: string): string {
  const sentence =
    /ProtocolError = class extends Error \{.*?setMessage\(message\) \{\s*rewriteErrorMessage\(this, `([^`]*)`\)/su.exec(
      driver,
    )?.[1];
  const [, chromium = ""] = driver.split("/src/server/chromium/crPage.ts\n");
  const command = /async takeScreenshot\(.*?\.send\("([^"]*)", \{ format/su.exec(chromium)?.[1];
  if (sentence === undefined || command === undefined) {
    return "the two are not where this test reads them";
  }
  return sentence
    .replace("${this.method}", command)
    .replace("${message}", "Unable to capture screenshot");
}

/** Says whether a picture that is refused once, in the words of the driver's code given, is asked for again; and what to do where it is not. */
async function judged(driver: string): Promise<string> {
  const refusal = refusalBy(driver);
  const { page } = camera(new Error(`page.screenshot: ${refusal}`));
  try {
    await take(page, BOARD, {});
    return "asked again";
  } catch {
    return `not asked again: ${refusal}. ${LOOK}`;
  }
}

/**
 * A refusal in the words that the installed driver writes is asked again.
 *
 * Scenario: the sentence of a refused command, and the command that takes a picture, are read from
 * the installed driver's code, and a page refuses a picture once in those words.
 *
 * Expected behavior:
 * - the picture is asked for again.
 */
test("the words that tell a refusal are the installed driver's own", async () => {
  expect(await judged(DRIVER)).toBe("asked again");
});

/**
 * A driver that words a refusal otherwise is found.
 *
 * Scenario: the installed driver's code is read with one change planted in it: another sentence for a
 * refused command, another command that takes a picture, or the sentence in another place.
 *
 * Expected behavior:
 * - the change is in the code that is read;
 * - the picture is not asked for again, and what is said holds the driver's new words, or that they
 *   are not found, then what to read and what to mend.
 */
test.each([
  [
    "Protocol error (${this.method})",
    "Protocol failure (${this.method})",
    "Protocol failure (Page.captureScreenshot): Unable to capture screenshot",
  ],
  [
    '.send("Page.captureScreenshot"',
    '.send("Page.takePicture"',
    "Protocol error (Page.takePicture): Unable to capture screenshot",
  ],
  ["setMessage(message)", "setText(message)", "the two are not where this test reads them"],
])("a driver that words a refusal otherwise is found: %s", async (words, others, says) => {
  const changed = DRIVER.replace(words, () => others);

  expect(changed).not.toBe(DRIVER);
  expect(await judged(changed)).toBe(`not asked again: ${says}. ${LOOK}`);
});
