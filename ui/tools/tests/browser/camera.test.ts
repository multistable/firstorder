// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tests (ORIGIN.md). The words by which a refused picture is
// told, held to those that the installed driver's own code writes, so that a new version of the driver
// that words a refusal otherwise fails here, and does not end the second ask in silence. What is done
// of a refusal, the tests of the render's pictures and of the check's hold.
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

import { expect, test } from "vitest";

import { take } from "../../src/browser/camera.ts";
import { camera } from "../helpers/camera.ts";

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
    await take(page, { kind: "board", name: "12a-trace", program: "render" }, {});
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
