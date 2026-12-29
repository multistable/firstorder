// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tests (ORIGIN.md). How a command is written on a board: in a
// block of mono text, and as an ask's command to copy.
import { expect, test } from "vitest";

import { askNow } from "../../src/draw/first/ask.ts";
import { code } from "../../src/draw/second.ts";

/**
 * A command's flags are held with their values, and its words escaped once, in a block and on an ask.
 *
 * Scenario: one command is drawn in a block of mono text and as an ask's command to copy. It has a
 * word and a flag's value that hold `&` and `<`, a piece's key, a flag of one hyphen with its value,
 * and two flags with no value: one before another flag, and one at the end.
 *
 * Expected behavior:
 * - the block holds each flag in one span, with its value where it has one, the key in a span of its
 *   own, and each `&` and `<` escaped once;
 * - the ask's command is written as the block's line is.
 */
test("a command's flags are held with their values, and its words escaped once", () => {
  const command = "firstorder piece list R&D<2 OR-142 -n 5 --json --team R&D<2 --wait";
  const held = [
    'firstorder piece list R&amp;D&lt;2 <span class="k-mono">OR-142</span>',
    '<span class="k-code-flag">-n 5</span>',
    '<span class="k-code-flag">--json</span>',
    '<span class="k-code-flag">--team R&amp;D&lt;2</span>',
    '<span class="k-code-flag">--wait</span>',
  ].join(" ");
  const ask = askNow({ thing: null, wants: "a limit", wait: "5 min", answers: [], command }, false);

  expect(code([command])).toBe(`<pre class="k-code k-mono-s">${held}</pre>`);
  expect(ask).toContain(`<code class="k-mono-s">${held}</code>`);
});
