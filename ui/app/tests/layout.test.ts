// SPDX-License-Identifier: Apache-2.0
// The layout that the app's pages share, the kit's and the app's own, held to what the signed boards
// styled for themselves.
import { readdirSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";

import { expect, test } from "vitest";

/** The app's layout, which imports the kit's. */
const LAYOUT = new URL("../src/shell/layout.css", import.meta.url);

/** What the app's document adds to it, which the check that holds a page to its boards does not draw. */
const WINDOW = new URL("../src/shell/window.css", import.meta.url);

/** The canvas of the signed screens. */
const CANVAS = new URL("../../design-system/canvases/screens/", import.meta.url);

/**
 * The rules that the boards do not write: the first is theirs for every run of facts, and here for every
 * one but that which holds the focus, whose ring it would cut; those after it draw the departures' markup,
 * which no board has; those after them are of what is off, acts in one line, an act of a menu and a field,
 * which no board draws; and the last breaks a word that is longer than its line, which no board has.
 */
const DEPARTURES = [
  "[data-facts]:not(:has(:focus-visible)) { overflow: hidden }",
  ":where(button.k-link) { font: inherit }",
  ":where(button.k-link) { letter-spacing: inherit }",
  'header.line .k-tabs a.k-tab[aria-current="page"] { color: var(--tab-on-ink) }',
  'header.line .k-tabs a.k-tab[aria-current="page"] { background: var(--tab-on-fill) }',
  'header.line .k-tabs a.k-tab[aria-current="page"] { text-decoration-line: none }',
  ".row:has(> .k-off) { align-items: flex-start }",
  ".k-off > .row { flex-wrap: nowrap }",
  ".k-off > .row + .k-off-why { align-self: stretch }",
  ".k-off > .row + .k-off-why { contain: inline-size }",
  '.k-chooser-option[aria-disabled="true"] { padding-block: var(--space-8) }',
  ".k-input:disabled { color: var(--ink-muted) }",
  ".k-input:disabled { background: transparent }",
  ".k-input:disabled { border: var(--line-regular) dashed var(--frame) }",
  ".k-input:disabled { cursor: not-allowed }",
  ".sheet { overflow-wrap: break-word }",
];

/** What the boards style that the layout leaves out, by its selector. */
const LEFT_OUT = [
  // the design system's sheet has it, for the bar, a tab, a link, a list of asks, a run of facts and a heading
  ".k-board",
  ".k-measure > span",
  ".k-problem-head",
  ".k-problem-title",
  ".k-row > span",
  '.k-tab[aria-current="page"]',
  ".line",
  "[data-facts]",
  "[data-facts] > span",
  "[data-facts] > span > span",
  "[data-facts] > span > span > span:last-child",
  "[data-facts] [data-sep]",
  '[data-size="phone"] .line',
  '[data-size="phone"] header.line > .row',
  '[data-size="phone"] header.line > .row > .k-tab',
  "a",
  "a.k-tab",
  "h1",
  "h2",
  "h3",
  "header.line .k-input",
  "header.line > .row",
  "span.k-inline.k-out",
  "span.k-out",
  "ul",
  // no signed board draws it
  ".k-row-end > span.k-out",
  ".postit",
  '[data-mark="inline"] .k-mark',
  "form.col",
  "li.col > p",
  "li.col > span",
];

/** An import of a stylesheet by its name. */
const IMPORT = /@import "([^"]+)";/gu;

/** Returns the text of a stylesheet, with that of each sheet that it imports in the import's place. */
function whole(file: string | URL): string {
  return readFileSync(file, "utf8").replaceAll(IMPORT, (_import, name: string) =>
    whole(createRequire(import.meta.url).resolve(name)),
  );
}

/** Returns each declaration of a stylesheet with each selector that it stands under, in one form. */
function declared(css: string): string[] {
  const plain = css
    .replaceAll(/\/\*[\s\S]*?\*\//gu, "")
    .replaceAll("'", '"')
    .replaceAll(/\s+/gu, " ");
  return [...plain.matchAll(/([^{}]+)\{([^{}]*)\}/gu)].flatMap(([, selectors = "", body = ""]) =>
    selectors.split(/,(?![^(]*\))/u).flatMap((selector) =>
      body
        .split(";")
        .map((one) => one.trim())
        .filter((one) => one !== "")
        .map((one) => `${selector.trim()} { ${one} }`),
    ),
  );
}

/** Returns the selector of a declaration that `declared` gives. */
function under(declaration: string): string {
  return declaration.slice(0, declaration.indexOf(" {"));
}

/** Returns what the signed boards style for themselves, each declaration once. */
function styledByBoards(): string[] {
  const boards = readdirSync(CANVAS)
    .filter((file) => file.endsWith(".dc.html"))
    .flatMap((file) =>
      [
        ...readFileSync(new URL(file, CANVAS), "utf8").matchAll(/<style>([\s\S]*?)<\/style>/gu),
      ].flatMap(([, css = ""]) => declared(css)),
    );
  return [...new Set(boards)];
}

/**
 * The layout says what the signed boards styled for themselves, and leaves out nothing unsaid.
 *
 * Scenario: each declaration of the app's layout and of the kit's, which it imports, and each of the
 * boards' own styles, is read with its selector.
 *
 * Expected behavior:
 * - what the layout says beside the boards is the cut of a run of facts, narrowed, what draws the
 *   departures, how acts and a field that are off look, and that a long word breaks, and nothing else;
 * - of each selector that both have, the layout says every declaration of the boards';
 * - the selectors of the boards that the layout has not are the ones that this file lists, each group
 *   with its reason.
 */
test("the layout says what the signed boards styled for themselves", () => {
  const layout = declared(whole(LAYOUT));
  const boards = styledByBoards();
  const lacks = boards.filter((one) => !layout.includes(one));
  const selectors = new Set(layout.map((one) => under(one)));

  expect({
    beside: layout.filter((one) => !boards.includes(one)),
    lacking: lacks.filter((one) => selectors.has(under(one))),
    leftOut: [...new Set(lacks.map((one) => under(one)))].toSorted(),
  }).toEqual({ beside: DEPARTURES, lacking: [], leftOut: LEFT_OUT.toSorted() });
});

/**
 * The app's own layout says what stands round the kit's parts, and nothing of what the kit lays out.
 *
 * Scenario: the app's layout is read without the kit's, which it imports. The kit's test holds that each
 * class of a part has a rule, wherever in a selector, so it says nothing of a rule of `.row` that stands
 * here in the place of the kit's.
 *
 * Expected behavior:
 * - its rules are those of the document's body, of a page's body and of the grid, and no other.
 */
test("the app's own layout holds the page's body and its grid alone", () => {
  const own = declared(readFileSync(LAYOUT, "utf8").replaceAll(IMPORT, ""));

  expect(new Set(own.map((one) => under(one)))).toEqual(
    new Set(["body", ".sheet", '[data-size="phone"] .sheet', ".grid", '[data-size="phone"] .grid']),
  );
});

/**
 * The app's document adds one rule to a page, since what it adds is held to no board.
 *
 * Scenario: the sheet that the app's start imports, and the check's does not, is read.
 *
 * Expected behavior:
 * - it says the height of a page's ground, and nothing else.
 */
test("the app's document adds the height of a page's ground alone", () => {
  expect(declared(readFileSync(WINDOW, "utf8"))).toEqual([".k-board { min-height: 100dvh }"]);
});
