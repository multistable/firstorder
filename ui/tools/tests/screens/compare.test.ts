// SPDX-License-Identifier: Apache-2.0
// How a page is held to its signed board, from what the browser says of both: the words in their
// order, the parts, where each stands and its colours; and the departures, which stand in a list or
// are refused. How the present sheet is held to the signed boards: what is said of one that it moves,
// and which sheet each drawing reads. What the browser says of a page only a browser shows, and the
// check itself proves that by its plants.
import { fileURLToPath } from "node:url";

import { expect, test } from "vitest";

import { differences, sheetMoves } from "../../src/screens/compare.ts";
import type { Part, Seen } from "../../src/screens/look.ts";
import { asPage, asPresent, asSigned } from "../../src/screens/signed.ts";
import { ROOT } from "../helpers/repository.ts";

/** Returns a part of a page, with what is given of it. */
function part(element: string, given: Partial<Part> = {}): Part {
  return {
    element,
    classes: [],
    attributes: {},
    opens: "",
    box: [0, 0, 1000, 1000],
    inner: [0, 0, 1000, 1000],
    colours: { color: "rgb(1, 1, 1)" },
    ...given,
  };
}

/** Returns what the browser says of a page that holds the parts, and the words, all in its first part. */
function seen(parts: readonly Part[], words = "", theme = "light"): Seen {
  const texts = words.split(" ").filter((text) => text !== "");
  return { theme, parts, words: texts.map((text) => ({ text, part: 0 })), styles: [] };
}

/** Returns the findings of a page beside a board, each as `title: what it says`. */
function found(board: Seen, page: Seen): string[] {
  return differences(board, page).map(({ title, says }) => `${title}: ${says}`);
}

/**
 * Words are held one by one in the board's order, whatever else moves.
 *
 * Scenario: a board says "one two three four" in a paragraph; and a page says the same, changes a
 * word, lacks one, adds one, or says the first of them last.
 *
 * Expected behavior:
 * - the same words are not found;
 * - each other page has one finding, that says which words, and the part that holds them;
 * - the word that moved is said to be out of its order, beside where the page says it.
 */
test("a word changed, lost, added or out of its order is said", () => {
  const says = [
    "one two three four",
    "one two 3 four",
    "one two four",
    "one two and three four",
    "two three four one",
  ].map((words) => found(seen([part("p")], "one two three four"), seen([part("p")], words)));

  expect(says).toEqual([
    [],
    ['screen-word: the board says "three", and the page "3", in <p>'],
    ['screen-word: the page lacks "three", which the board has in <p>'],
    ['screen-word: the page says "and" where the board does not, in <p>'],
    [
      'screen-word: out of its order: "one", which the board has in <p>',
      'screen-word: the page says "one" where the board does not, in <p>',
    ],
  ]);
});

/**
 * Parts are held by their markup, and one that differs shifts no other.
 *
 * Scenario: a board draws a heading, a mark and a button; and a page lacks the mark, or draws it
 * twice, or gives the button another class.
 *
 * Expected behavior:
 * - the missing mark and the second one are each one finding;
 * - a part whose markup differs is said as the board has it and as the page has it.
 */
test("a part of the kit that is missing or added is said by its markup", () => {
  const mark = part("svg", { classes: ["k-mark"] });
  const button = part("button", { classes: ["k-button"], opens: "Send" });
  const quiet = part("button", { classes: ["k-button", "k-button--quiet"], opens: "Send" });
  const board = seen([part("h1"), mark, button]);

  expect(found(board, seen([part("h1"), button]))).toEqual([
    'screen-part: the page lacks <svg class="k-mark">',
  ]);
  expect(found(board, seen([part("h1"), mark, mark, button]))).toEqual([
    'screen-part: the board does not have <svg class="k-mark">',
  ]);
  expect(found(board, seen([part("h1"), mark, quiet]))).toEqual([
    'screen-part: the page lacks <button class="k-button"> "Send"',
    'screen-part: the board does not have <button class="k-button k-button--quiet"> "Send"',
  ]);
});

/**
 * A part is held to its place to a hundredth of a px, and to each of its colours.
 *
 * Scenario: a page draws the board's paragraph one px to the right and half a px taller; then in a
 * colour one step off, in light and in dark, beside the board signed in light. The same page in dark
 * is set beside a board signed in dark.
 *
 * Expected behavior:
 * - the place is said in px, by each side that moved;
 * - the colour is said with both values where the board and the page have one theme, light or dark,
 *   and is not held where they have two.
 */
test("a part that moved, or that is a colour one step off, is said", () => {
  const board = seen([part("p")]);
  const moved = part("p", { box: [100, 0, 1000, 1050] });
  const tinted = part("p", { colours: { color: "rgb(1, 1, 2)" } });

  expect(found(board, seen([moved]))).toEqual([
    "screen-place: 1 px to the right, 0.5 px taller: <p>",
  ]);
  const step = "screen-colour: `color` is rgb(1, 1, 2), and the board's rgb(1, 1, 1): <p>";
  expect(found(board, seen([tinted]))).toEqual([step]);
  expect(found(board, seen([tinted], "", "dark"))).toEqual([]);
  expect(found(seen([part("p")], "", "dark"), seen([tinted], "", "dark"))).toEqual([step]);
});

/**
 * A departure is held as the list gives it, and one that the list does not name is refused.
 *
 * Scenario: a board draws a link that unfolds; and a page draws the button that the list asks for,
 * whose own box is another, then that button with its words two px lower, then the board's link as it
 * stands. Last, a board draws a plain link, and a page a button in its place.
 *
 * Expected behavior:
 * - the button of the list is not found, whatever its own box, as long as its words stand alike;
 * - each of the others is refused.
 */
test("a departure that the list names passes, and no other", () => {
  const link = part("a", {
    classes: ["k-link"],
    attributes: { href: "#brief", "aria-expanded": "false" },
  });
  const button = part("button", {
    classes: ["k-link"],
    attributes: { type: "button", "aria-expanded": "false" },
    box: [0, -100, 1000, 1230],
  });
  const plain = part("a", { classes: ["k-link"], attributes: { href: "/" } });
  const press = part("button", { classes: ["k-link"] });

  expect(found(seen([link]), seen([button]))).toEqual([]);
  expect(found(seen([link]), seen([{ ...button, inner: [0, 200, 1000, 1000] }]))).toEqual([
    'screen-place: 2 px lower: <button class="k-link" aria-expanded="false" type="button">',
  ]);
  expect(found(seen([link]), seen([link]))).toEqual([
    'screen-part: the page lacks <button class="k-link" aria-expanded="false" type="button">',
    'screen-part: the board does not have <a class="k-link" aria-expanded="false" href>',
  ]);
  expect(found(seen([plain]), seen([press]))).toEqual([
    'screen-part: the page lacks <a class="k-link" href>',
    'screen-part: the board does not have <button class="k-link">',
  ]);
});

/**
 * A signed board that the present sheet draws otherwise than it was signed is one finding a theme,
 * and one that it draws alike is none.
 *
 * Scenario: what is found of a board's second drawing is nothing, one difference of its picture, and
 * a part that moved with two differences after it, the last in dark.
 *
 * Expected behavior:
 * - nothing found is no finding;
 * - each of the others is one finding, by the title of the sheet, that says the theme, the first
 *   difference with its own title, and how many more there are.
 */
test("a signed board that the present sheet moves is a finding, and another is not", () => {
  const picture = { title: "screen-picture", says: "6 pixels differ" } as const;
  const place = { title: "screen-place", says: "1 px lower: <p>" } as const;
  const opens = "the design system's present sheet draws it otherwise than it was signed, in";

  const all = [
    sheetMoves("light", []),
    sheetMoves("light", [picture]),
    sheetMoves("dark", [place, picture, picture]),
  ];

  expect(all).toEqual([
    [],
    [{ title: "screen-sheet", says: `${opens} light: screen-picture, 6 pixels differ` }],
    [
      {
        title: "screen-sheet",
        says: `${opens} dark: screen-place, 1 px lower: <p>, and 2 more`,
      },
    ],
  ]);
});

/**
 * Each drawing of a signed board reads the sheet that it is said to read, so that the present sheet
 * is what a board is held to.
 *
 * Scenario: one signed board is opened as it was signed, with its own markup and the present sheet,
 * and as a page in light and in dark; and each is asked which file answers the sheet's address.
 *
 * Expected behavior:
 * - as it was signed, it reads the sheet that stands beside it in its canvas;
 * - each other drawing reads the design system's generated sheet.
 */
test("a signed board is drawn with the canvas's sheet, and held to the generated one", () => {
  const file = "piece-26-brief-1440-light.dc.html";
  const sheet = new URL("https://firstorder.invalid/ds/firstorder/firstorder.css");
  const generated = fileURLToPath(new URL("ui/design-system/canvas/kit/firstorder.css", ROOT));
  const beside = "ui/design-system/canvases/screens/ds/firstorder/firstorder.css";

  const read = [
    asSigned(ROOT, file),
    asPresent(ROOT, file),
    asPage(ROOT, file, "light"),
    asPage(ROOT, file, "dark"),
  ].map(({ answers }) => answers?.(sheet));

  expect(read).toEqual([fileURLToPath(new URL(beside, ROOT)), generated, generated, generated]);
});
