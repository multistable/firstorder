// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tests (ORIGIN.md). The additions to the kit: a size's
// phone value under the phone's scope (DS-SHAPE-004), an addition that reads design tokens alone
// (DS-SHAPE-001), and a part of the additions that a board draws with no post-it naming it
// (DS-BOARD-004).
import { parse } from "postcss";
import { expect, test } from "vitest";

import { rawValues } from "../src/additions.ts";
import { ADDITION, namesOf } from "../src/boards.ts";
import { ADDITIONS_FILE, KIT_FILE } from "../src/files.ts";
import { PHONE, tokensCss } from "../src/sheet.ts";
import { board, faultsOf } from "./helpers/board.ts";
import { committed, committedTable } from "./helpers/repository.ts";
import { family, small, tableOf } from "./helpers/small.ts";

const ADDITIONS = committed(ADDITIONS_FILE);
const COMMITTED = committedTable();

/** Returns the block of a sheet under the phone's scope, or nothing. */
function phoneBlock(sheet: string): string | undefined {
  const at = sheet.indexOf(`${PHONE} {`);
  return at < 0 ? undefined : sheet.slice(at, sheet.indexOf("}", at) + 1);
}

/** Returns each line that sets a phone value of the table given, as the sheet writes it. */
function phoneLines(table: typeof COMMITTED): string[] {
  return table.plain.flatMap(({ designTokens }) =>
    designTokens.flatMap((one) =>
      one.phone === undefined ? [] : [`--${one.name}: ${one.phone};`],
    ),
  );
}

/**
 * Returns each selector of a sheet whose every class `k-` is the kit's, and that names one at least.
 * Two are passed over, since each says how an element is drawn where it stands: a rule that opens
 * with an element's name, as `a.k-tab` does, and a part of the kit inside the frame's bar
 * (`header.line`), which the kit does not draw.
 */
function kitsAlone(sheet: string, kitParts: ReadonlySet<string>): string[] {
  const found: string[] = [];
  parse(sheet).walkRules(({ selector: whole, selectors }) => {
    const judged = /^[.[]/u.test(whole) ? selectors : [];
    found.push(
      ...judged.filter((selector) => {
        const parts = [...namesOf(`${selector} {}`).classes].filter((name) =>
          name.startsWith("k-"),
        );
        return (
          parts.length > 0 &&
          parts.every((name) => kitParts.has(name)) &&
          !selector.includes("header.line")
        );
      }),
    );
  });
  return found;
}

/**
 * A size's phone value is written under the phone's scope, and the rest of its sizes keep their one
 * value.
 *
 * Scenario: a small table gives `target-min` a phone value and `space-4` none; then the committed
 * table's sheet is written.
 *
 * Expected behavior:
 * - the small sheet's phone block sets `--target-min: 44px` alone;
 * - a table with no phone value writes no phone block;
 * - the committed sheet's phone block holds each phone value of the table, and the target and the
 *   field's text are 44 px and 16 px.
 */
test("a size's phone value is written under the phone's scope", () => {
  const sized = small({
    spacing: {
      tokens: [
        { name: "space-4", value: "4px", usage: "Raw. A value." },
        { name: "target-min", value: "24px", phone: "44px", usage: "Raw. A target." },
      ],
    },
  });
  const held = phoneLines(COMMITTED);
  const block = phoneBlock(tokensCss(COMMITTED));

  expect(phoneBlock(tokensCss(tableOf(sized)))).toBe(`${PHONE} {\n  --target-min: 44px;\n}`);
  expect(phoneBlock(tokensCss(tableOf(small({ spacing: family(["space-4", "4px"]) }))))).toBe(
    undefined,
  );
  expect(block).toBeDefined();
  expect(held.filter((line) => !String(block).includes(line))).toEqual([]);
  expect(held).toEqual(
    expect.arrayContaining(["--target-min: 44px;", "--field-text: 16px;", "--field-height: 48px;"]),
  );
});

/**
 * An addition reads design tokens alone: no colour and no length of its own, and no size of type.
 *
 * Scenario: the committed additions are read; then a planted sheet writes a hex colour, a colour
 * by its name, a length in px, one in em inside a `calc()`, and a font size, beside a part that
 * reads tokens, counts and ratios alone.
 *
 * Expected behavior:
 * - the committed additions hold no raw value;
 * - each planted fault is found at its line, and the part of tokens alone is not.
 */
test("an addition reads design tokens alone", () => {
  const planted = [
    ".k-a { color: #c0ffee; }",
    ".k-b { border: var(--line-hair) solid red; }",
    ".k-c { gap: 6px; }",
    ".k-d { width: calc(var(--space-8) + 1.5em); }",
    ".k-e { font-size: 13px; }",
    ".k-f { flex: 1 1 0; width: 100%; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: var(--space-8); }",
  ].join("\n");

  expect(rawValues(ADDITIONS)).toEqual([]);
  expect(rawValues(planted).map(({ line, says }) => [line, says])).toEqual([
    [1, "`color: #c0ffee` writes `#c0ffee`"],
    [2, "`border: var(--line-hair) solid red` writes `red`"],
    [3, "`gap: 6px` writes `6px`"],
    [4, "`width: calc(var(--space-8) + 1.5em)` writes `1.5em`"],
    [5, "`font-size: 13px` writes `13px`"],
    [5, "`font-size` is a type style's, not an addition's"],
  ]);
});

/**
 * A part of the additions that a board draws is refused until a post-it headed "Addition to the
 * system" names it; a part of the kit needs none.
 *
 * Scenario: a board draws the addition `k-tile`, the kit's `k-chip`, and the kit's `k-input` and
 * `k-off-why`, which `additions.css` names only inside its own `k-force`, with no post-it; then the
 * same board with a post-it that names `k-tile`. A planted sheet has a rule on `k-tile` with a comma
 * inside its brackets, and a rule of two selectors: the kit's `k-input` inside `k-force`, and the
 * kit's `k-chip` alone, with a comma inside its brackets too.
 *
 * Expected behavior:
 * - the first is refused once, at the line that names `k-tile`, as an addition no post-it names;
 *   a part of the kit that the additions name is no addition, and `additions.css` names no kit
 *   part but inside a part of its own;
 * - the second has no fault;
 * - of the planted sheet, the chip's selector is found, whole, and no other.
 */
test("a part of the additions that no post-it names is refused", () => {
  const drawn =
    '<div class="k-tile"><span class="k-chip">working</span><input class="k-input"><span class="k-off-why">why</span></div>';
  const named = `<div class="postit"><b>${ADDITION}</b>k-tile: a piece's tile</div>`;
  const kitParts = namesOf(committed(KIT_FILE)).classes;
  const planted = [
    ".k-tile:is(.k-tile--quiet, .k-tile--out) { gap: 0; }",
    ".k-force .k-input, .k-chip:is(.k-input, .k-off-why) { gap: 0; }",
  ].join("\n");

  expect(kitsAlone(ADDITIONS, kitParts)).toEqual([]);
  expect(kitsAlone(planted, kitParts)).toEqual([".k-chip:is(.k-input, .k-off-why)"]);
  expect(faultsOf(board("", drawn))).toEqual([
    ["board-addition", 10, "the part `k-tile` is an addition, and no post-it names it"],
  ]);
  expect(faultsOf(board("", `${drawn}\n${named}`))).toEqual([]);
});
