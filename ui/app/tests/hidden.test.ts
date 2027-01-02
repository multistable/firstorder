// SPDX-License-Identifier: Apache-2.0
// The characters that hide text, as the app knows them: that they are those of the server's list, and how a text is
// counted, drawn without them, and drawn with each of them named.
import { readFileSync } from "node:fs";

import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { HIDDEN, hiddenIn, namedIn, shownOf } from "../src/shell/hidden.tsx";

/** Returns the ranges of the constant `HIDDEN` of the server's crate, as its source writes them: in their order, each by the code of its first character and that of its last. One that is written otherwise is given as it stands, so that it equals none of the app's. */
function servers(): string[][] {
  const source = new URL("../../../crates/mechanisms/hidden-text/src/lib.rs", import.meta.url);
  const [, list = ""] =
    /pub const HIDDEN[^=]*= &\[(.*?)\];/su.exec(readFileSync(source, "utf8")) ?? [];
  return list
    .split(",")
    .map((range) => range.trim())
    .filter((range) => range !== "")
    .map(
      (range) =>
        /^'\\u\{([0-9a-f]+)\}'\.\.='\\u\{([0-9a-f]+)\}'$/u.exec(range)?.slice(1) ?? [range],
    );
}

/**
 * The app has the server's list of the characters that hide text, and neither changes alone.
 *
 * Scenario: the constant `HIDDEN` of the server's crate is read from its source, and that of the app beside it.
 *
 * Expected behavior:
 * - both have the same ranges, one by one and in one order, that of the zero-width space among them.
 */
test("the app's hidden characters are the server's, range by range", () => {
  const ranges = servers();

  expect(ranges).toContainEqual(["200b", "200c"]);
  expect(HIDDEN).toEqual(ranges);
});

/**
 * Each character that hides is counted once and named by its code, and all else that a text holds stays.
 *
 * Scenario: two texts hold five of them: two in one run, one that takes two units of JavaScript's, and one at either
 * end of the second. Beside them stands a family's emoji, whose joiner and whose variation selector hide nothing.
 *
 * Expected behavior:
 * - five are counted over the two;
 * - without them the texts are as they show, the emoji whole;
 * - with their names, each run of them is one part in the quiet ink, in its place, and a code has four digits or more.
 */
test("a hidden character is counted, left out, or named in its place", () => {
  const first = "Pay\u200B\u2060 the 👨\u200D👩\u200D👧\uFE0F\u{E0041} bill";
  const second = "\uFEFFtwice\u061C";

  expect(hiddenIn([first, second])).toBe(5);
  expect([first, second].map((text) => shownOf(text))).toEqual([
    "Pay the 👨\u200D👩\u200D👧\uFE0F bill",
    "twice",
  ]);
  expect([first, second].map((text) => renderToStaticMarkup(namedIn(text)))).toEqual([
    'Pay<span class="k-mono-s note">U+200B U+2060</span> the 👨\u200D👩\u200D👧\uFE0F<span class="k-mono-s note">U+E0041</span> bill',
    '<span class="k-mono-s note">U+FEFF</span>twice<span class="k-mono-s note">U+061C</span>',
  ]);
});
