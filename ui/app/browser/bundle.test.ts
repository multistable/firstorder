// SPDX-License-Identifier: Apache-2.0
// The built app in the pinned browser, given the files of `ui/bundle/files/` alone: nothing listens,
// and a request for anything else is refused and told. `pnpm --dir ui run screens` builds the app,
// then runs this: it is no part of `test`, which starts no browser.
import { built, confined, open, ORIGIN, started } from "firstorder-ui-tools/browser";
import { expect, test } from "vitest";

import { ADDRESSES } from "../src/shell/addresses.ts";

const ROOT = new URL("../../../", import.meta.url);
/** What the app is built into. */
const FILES = new URL("ui/bundle/files/", ROOT);

/**
 * The built app starts at each of its addresses, and asks for nothing but its own files.
 *
 * Scenario: the bundle is opened in the browser at an address of each page of the table, and at one
 * that the table does not hold. A page that is not built yet draws nothing, so an element that names a
 * theme, as every page's own does, is put in each document.
 *
 * Expected behavior:
 * - no address throws, and none asks for what the bundle does not hold;
 * - the design system's sheet is in force: the element is painted in its ground, where a browser alone
 *   paints none.
 */
test("the built app opens at every address, from its own files alone", async () => {
  const browser = await started(ROOT);
  const wrong: string[] = [];
  const context = await confined(browser, {
    viewport: { width: 1440, height: 900 },
    answers: built(FILES, "index.html"),
    tell: (address) => {
      wrong.push(`asks for ${address}`);
    },
  });
  context.on("weberror", (thrown) => {
    wrong.push(thrown.error().message);
  });
  const paths = [...ADDRESSES.map(([pattern]) => pattern.replace(/:\w+/u, "one")), "/nowhere"];

  const grounds: string[] = [];
  for (const path of paths) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one address at a time, so that what is wrong is told in its order
    const page = await open(context, `${ORIGIN}${path}`);
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    const ground = await page.evaluate(() => {
      const themed = document.createElement("div");
      themed.dataset["theme"] = "light";
      document.body.append(themed);
      return getComputedStyle(themed).backgroundColor;
    });
    grounds.push(ground);
  }
  await browser.close();

  expect(wrong).toEqual([]);
  expect(grounds).toHaveLength(ADDRESSES.length + 1);
  expect(grounds).not.toContain("rgba(0, 0, 0, 0)");
});
